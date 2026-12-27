use super::manual::format_manual;
use super::stress::format_stress;
use crate::i18n::{I18n, Language};
use crate::interactive::ManualResults;
use crate::phase4::{
    PHYSICAL_COUNT, PhysicalAnswer, PhysicalResult, StressResult, StressSample, StressStopReason,
    TempReading,
};

fn stress_result(temp: TempReading, stop: StressStopReason) -> StressResult {
    StressResult {
        error: None,
        requested_secs: 60,
        elapsed_secs: 60,
        stop_reason: stop,
        average_load_percent: Some(99.4),
        average_performance_percent: Some(97.0),
        average_frequency_mhz: Some(3600.0),
        max_temp_c: None,
        temp,
        ram_checked_bytes: 512 * 1024 * 1024,
        ram_ok: true,
        ram_error: None,
        on_battery: false,
        samples: 60,
        workers: 16,
    }
}

#[test]
fn stress_acpi_access_denied_is_needs_admin_never_pass() {
    let i18n = I18n::new(Language::Vi);
    let result = stress_result(TempReading::NeedsAdmin, StressStopReason::Completed);
    let display = format_stress(&result, &i18n);
    assert_eq!(display.status_kind, "needs_admin");
    assert_eq!(display.status_text, "Cần quyền Admin");
    assert!(display.detail.contains("Cần quyền Admin"));
    assert!(display.detail.contains("99.4%"));
    assert!(!display.status_text.eq("Đạt"));
}

#[test]
fn stress_overtemp_and_user_stop_are_not_pass() {
    let i18n = I18n::new(Language::Vi);
    let over = stress_result(TempReading::Value(95.0), StressStopReason::OverTemperature);
    assert_eq!(format_stress(&over, &i18n).status_kind, "warning");
    let stopped = stress_result(TempReading::Value(60.0), StressStopReason::UserStopped);
    assert_eq!(format_stress(&stopped, &i18n).status_text, "Đã dừng");
}

#[test]
fn physical_results_require_all_items_to_pass_and_list_failures() {
    let i18n = I18n::new(Language::Vi);
    let mut passed = PhysicalResult {
        answers: [PhysicalAnswer::Pass; PHYSICAL_COUNT],
    };
    assert_eq!(
        super::physical::format_physical(&passed, &i18n).status_kind,
        "ok"
    );

    passed.answers[0] = PhysicalAnswer::Fail;
    passed.answers[3] = PhysicalAnswer::Skip;
    let display = super::physical::format_physical(&passed, &i18n);
    assert_eq!(display.status_kind, "warning");
    assert!(display.detail.contains("Bản lề"));
    assert!(display.detail.contains("Quạt"));
    assert_eq!(display.status_text, "Có lỗi");
}

#[test]
fn physical_skips_are_incomplete_and_manual_results_track_phase_four() {
    let i18n = I18n::new(Language::Vi);
    let physical = PhysicalResult {
        answers: [PhysicalAnswer::Skip; PHYSICAL_COUNT],
    };
    assert_eq!(
        super::physical::format_physical(&physical, &i18n).status_kind,
        "na"
    );
    let mut manual = ManualResults {
        stress: Some(stress_result(
            TempReading::Unsupported,
            StressStopReason::Completed,
        )),
        physical: Some(physical),
        ..Default::default()
    };
    assert!(manual.has_result("stress"));
    assert!(manual.has_result("physical"));
    assert!(format_manual("stress", &manual, &i18n).is_some());
    assert!(format_manual("physical", &manual, &i18n).is_some());
    manual.stress = None;
    assert!(!manual.has_result("stress"));
}

#[test]
fn stress_score_window_is_exactly_the_last_sixty_one_second_samples() {
    let samples: Vec<StressSample> = (1..=120)
        .map(|second| StressSample {
            elapsed_secs: second,
            load_percent: Some(100.0),
            performance_percent: Some(second as f64),
            frequency_mhz: Some(3000.0),
            temp: None,
            max_temp_c: None,
            ram_checked_bytes: 0,
            ram_ok: true,
            ram_error: None,
            on_battery: false,
        })
        .collect();
    let window = crate::stress_test::last_sixty_samples(&samples);
    assert_eq!(window.len(), 60);
    assert_eq!(window.first().unwrap().elapsed_secs, 61);
    assert_eq!(window.last().unwrap().elapsed_secs, 120);
    let avg = window
        .iter()
        .filter_map(|sample| sample.performance_percent)
        .sum::<f64>()
        / window.len() as f64;
    assert!((avg - 90.5).abs() < 1e-9);
    assert_eq!(
        crate::stress_test::last_sixty_samples(&samples[..30]).len(),
        30
    );
}
