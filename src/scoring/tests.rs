use super::config::ScoringConfig;
use super::engine::{Indicator, ModuleAssessment, Status, grade};
use super::evaluate::evaluate;
use super::fixtures::*;
use super::score_auto::assess_auto;
use crate::hardware::probe::Probe;
use crate::i18n::{I18n, Language};
use crate::interactive::ManualResults;
use crate::scan::AutoScanResult;

#[test]
fn embedded_config_parses_and_thresholds_are_boundary_inclusive() {
    let config = ScoringConfig::embedded();
    assert_eq!(config.battery.classify(80.0), Status::Pass);
    assert_eq!(config.battery.classify(79.999), Status::Warning);
    assert_eq!(config.battery.classify(60.0), Status::Warning);
    assert_eq!(config.battery.classify(59.999), Status::Critical);
    assert_eq!(config.storage_health.classify(80.0), Status::Pass);
    assert_eq!(config.storage_health.classify(79.999), Status::Warning);
    assert_eq!(config.storage_health.classify(50.0), Status::Warning);
    assert_eq!(config.storage_health.classify(49.999), Status::Critical);
    assert_eq!(config.stress_performance.classify(90.0), Status::Pass);
    assert_eq!(config.stress_performance.classify(89.999), Status::Warning);
    assert_eq!(config.stress_performance.classify(60.0), Status::Warning);
    assert_eq!(config.stress_performance.classify(59.999), Status::Critical);
    assert!(
        (config.weights.values().sum::<f64>() - 15.0).abs() < 1e-9,
        "weights: {:?}",
        config.weights
    );
    assert_eq!(config.weight("ports"), 1.5);
}

#[test]
fn battery_below_60_is_critical_and_missing_battery_is_na() {
    assert_eq!(battery_assessment(Some(59.9)).status, Status::Critical);
    assert_eq!(battery_assessment(Some(60.0)).status, Status::Warning);
    assert_eq!(battery_assessment(Some(80.0)).status, Status::Pass);
    let missing = battery_assessment(None);
    assert_eq!(missing.status, Status::Na);
    assert!(!missing.included);
    assert!(!missing.covered);
}

#[test]
fn storage_critical_warning_forces_critical_and_media_errors_warn() {
    assert_eq!(storage_assessment(100.0, 1, "0").status, Status::Critical);
    assert_eq!(storage_assessment(49.9, 0, "0").status, Status::Critical);
    assert_eq!(storage_assessment(50.0, 0, "0").status, Status::Warning);
    assert_eq!(storage_assessment(80.0, 0, "0").status, Status::Pass);
    let errors = storage_assessment(95.0, 0, "3");
    assert_eq!(errors.status, Status::Warning);
    assert!(
        errors
            .indicators
            .iter()
            .any(|i| i.kind == "media_errors" && i.status == Status::Warning)
    );
    assert_eq!(storage_assessment(95.0, 0, "0").status, Status::Pass);
}

#[test]
fn weighted_score_uses_pass_one_warning_half_and_ignores_unscored() {
    let config = ScoringConfig::embedded();
    let mut statuses = [Status::Pass; 9];
    statuses[1] = Status::Warning;
    let g = grade(&modules(statuses), &config);
    assert_eq!(g.scored_count, 9);
    assert_eq!(g.covered_count, 9);
    assert!(
        (g.raw_score.unwrap() - 9.333_333_333_333_334).abs() < 1e-9,
        "grade: {g:?}"
    );
    assert_eq!(g.score, Some(9.3));
    assert_eq!(g.worst, Some(Status::Warning));

    let mut info = [Status::Pass; 9];
    info[0] = Status::Info;
    let g = grade(&modules(info), &config);
    assert_eq!(g.scored_count, 8);
    assert_eq!(g.covered_count, 9);
    assert_eq!(g.score, Some(10.0));
}

#[test]
fn any_critical_caps_score_at_four_even_with_high_raw_score() {
    let config = ScoringConfig::embedded();
    let mut statuses = [Status::Pass; 9];
    statuses[6] = Status::Critical; // av, weight 1
    let g = grade(&modules(statuses), &config);
    assert!(
        (g.raw_score.unwrap() - 9.333_333_333_333_334).abs() < 1e-9,
        "grade: {g:?}"
    );
    assert_eq!(g.score, Some(4.0));
    assert_eq!(g.critical_count, 1);
    assert!(g.capped_by_critical);
    assert_eq!(g.worst, Some(Status::Critical));
}

#[test]
fn fewer_than_three_scored_modules_has_no_score_and_all_skipped_has_no_worst() {
    let config = ScoringConfig::embedded();
    let mut statuses = [Status::Skipped; 9];
    statuses[1] = Status::Pass;
    statuses[2] = Status::Pass;
    let g = grade(&modules(statuses), &config);
    assert_eq!(g.score, None);
    assert!(g.insufficient());
    assert_eq!(g.scored_count, 2);
    assert_eq!(g.covered_count, 2);
    assert_eq!(g.worst, Some(Status::Pass));

    let g = grade(&modules([Status::Skipped; 9]), &config);
    assert_eq!(g.score, None);
    assert_eq!(g.covered_count, 0);
    assert_eq!(g.scored_count, 0);
    assert_eq!(g.worst, None);

    // Info có độ phủ nhưng không được tính là một mục có điểm.
    let mut info = [Status::Skipped; 9];
    info[0] = Status::Info;
    info[1] = Status::Pass;
    info[2] = Status::Pass;
    let g = grade(&modules(info), &config);
    assert_eq!(g.score, None);
    assert_eq!(g.covered_count, 3);
    assert_eq!(g.scored_count, 2);
}

#[test]
fn needs_admin_is_never_pass_scored_or_covered() {
    let config = ScoringConfig::embedded();
    let admin = ModuleAssessment::from_indicators(
        "battery",
        vec![Indicator::new(
            "battery_health",
            Status::NeedsAdmin,
            "Cần quyền Admin",
        )],
    );
    assert_eq!(admin.status, Status::NeedsAdmin);
    assert!(!admin.included);
    assert!(!admin.covered);
    let mut statuses = [Status::Pass; 9];
    statuses[1] = Status::NeedsAdmin;
    let g = grade(&modules(statuses), &config);
    assert_eq!(g.scored_count, 8);
    assert_eq!(g.covered_count, 8);
    assert_eq!(g.score, Some(10.0));
    // Điểm 10 vì mục NeedsAdmin bị loại hoàn toàn, không phải được Pass.
    assert!(
        modules(statuses)
            .iter()
            .find(|m| m.id == "battery")
            .unwrap()
            .status
            == Status::NeedsAdmin
    );
}

#[test]
fn measured_and_needs_admin_together_scores_measurement_but_is_not_fully_covered() {
    let config = ScoringConfig::embedded();
    let partial = ModuleAssessment::from_indicators(
        "stress",
        vec![
            Indicator::new("stress_performance", Status::Pass, "95%"),
            Indicator::new("acpi_temperature", Status::NeedsAdmin, "Cần quyền Admin"),
        ],
    );
    assert_eq!(partial.status, Status::Pass);
    assert!(partial.included);
    assert!(!partial.covered);
    let mut statuses = [Status::Pass; 9];
    statuses[7] = Status::Pass;
    let mut all = modules(statuses);
    let index = all.iter().position(|m| m.id == "stress").unwrap();
    all[index] = partial;
    let g = grade(&all, &config);
    assert_eq!(g.covered_count, 8);
    assert_eq!(g.scored_count, 9);
    assert_eq!(g.score, Some(10.0));
}

#[test]
fn system_mdm_lock_is_critical_but_needs_admin_or_provider_only_is_not() {
    let config = ScoringConfig::embedded();
    let i18n = I18n::new(Language::Vi);
    let locked: Result<AutoScanResult, String> = Ok(AutoScanResult::System {
        info: Probe::Ok(system_info()),
        enterprise: Probe::Ok(enterprise(true, false)),
    });
    let a = assess_auto("system", &locked, &config, &i18n);
    assert_eq!(a.status, Status::Critical);
    assert!(a.included);
    let admin: Result<AutoScanResult, String> = Ok(AutoScanResult::System {
        info: Probe::Ok(system_info()),
        enterprise: Probe::Ok(enterprise(false, true)),
    });
    let a = assess_auto("system", &admin, &config, &i18n);
    assert_eq!(a.status, Status::NeedsAdmin);
    assert!(!a.included);
    assert!(!a.covered);
}

#[test]
fn evaluate_without_selection_marks_all_nine_unchecked_and_never_scores() {
    let i18n = I18n::new(Language::Vi);
    let bundle = evaluate(
        None,
        &ManualResults::default(),
        &ScoringConfig::embedded(),
        &i18n,
        "25/12/2026 15:00".into(),
        "25/12/2026 15:00".into(),
    );
    assert_eq!(bundle.modules.len(), 9);
    assert!(
        bundle
            .modules
            .iter()
            .all(|m| m.assessment.status == Status::Skipped)
    );
    assert_eq!(bundle.grade.covered_count, 0);
    assert_eq!(bundle.grade.score, None);
    assert!(bundle.has_critical() == false);
}

#[path = "report_tests.rs"]
mod report_tests;
