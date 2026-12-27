use crate::i18n::I18n;
use crate::interactive::{
    AvResult, CameraState, InputResult, ManualResults, ScreenResult, Verdict,
};
use crate::phase4::{PortsResult, StressResult, StressStopReason, TempReading};

use super::config::ScoringConfig;
use super::{Indicator, ModuleAssessment, Status};

pub(super) fn assess_manual(
    id: &'static str,
    manual: &ManualResults,
    config: &ScoringConfig,
    i18n: &I18n,
) -> Option<ModuleAssessment> {
    let indicators = match id {
        "screen" => screen_indicator(manual.screen.as_ref()?, i18n),
        "input" => input_indicator(manual.input.as_ref()?, i18n),
        "av" => av_indicator(manual.av.as_ref()?, i18n),
        "stress" => stress_indicators(manual.stress.as_ref()?, config, i18n),
        "ports" => ports_indicator(manual.ports.as_ref()?, i18n),
        _ => return None,
    };
    Some(ModuleAssessment::from_indicators(id, indicators))
}

fn verdict_status(verdict: Verdict) -> Status {
    match verdict {
        Verdict::Pass => Status::Pass,
        Verdict::Fail => Status::Warning,
        Verdict::Incomplete => Status::Na,
    }
}

fn screen_indicator(result: &ScreenResult, i18n: &I18n) -> Vec<Indicator> {
    let (status, text) = if let Some(verdict) = result.manual_verdict {
        let status = verdict_status(verdict);
        let verdict_key = match status {
            Status::Pass => "manual.verdict.pass",
            Status::Warning => "manual.verdict.fail",
            _ => "manual.verdict.incomplete",
        };
        (
            status,
            i18n.format(
                "report.indicator.screen_manual",
                &[
                    ("checked", &result.colors_checked.to_string()),
                    ("verdict", &i18n.t(verdict_key)),
                ],
            ),
        )
    } else if result.error.is_some() || result.colors_checked == 0 {
        (Status::Na, i18n.t("report.indicator.screen_missing"))
    } else {
        let passed = result.colors_passed == result.colors_checked && result.mismatch_pixels == 0;
        let status = if passed {
            Status::Pass
        } else {
            Status::Warning
        };
        let key = if passed {
            "report.indicator.screen_pass"
        } else {
            "report.indicator.screen_warning"
        };
        (
            status,
            i18n.format(
                key,
                &[
                    ("passed", &result.colors_passed.to_string()),
                    ("checked", &result.colors_checked.to_string()),
                    ("mismatch", &result.mismatch_pixels.to_string()),
                ],
            ),
        )
    };
    vec![Indicator::new("screen", status, text)]
}

fn input_indicator(result: &InputResult, i18n: &I18n) -> Vec<Indicator> {
    let status = if result.tested == 0 {
        Status::Na
    } else if result.verdict == Verdict::Fail
        || !result.warnings.is_empty()
        || !result.missing.is_empty()
        || result.auto_error.is_some()
    {
        if result.tested == 0 {
            Status::Na
        } else {
            Status::Warning
        }
    } else if result.verdict == Verdict::Pass && result.tested == result.total {
        Status::Pass
    } else if result.verdict == Verdict::Fail {
        Status::Warning
    } else {
        Status::Na
    };
    let text = if result.tested == 0 {
        i18n.t("report.indicator.input_missing")
    } else {
        i18n.format(
            "report.indicator.input",
            &[
                ("tested", &result.tested.to_string()),
                ("total", &result.total.to_string()),
                ("warnings", &result.warnings.len().to_string()),
                ("missing", &result.missing.len().to_string()),
            ],
        )
    };
    vec![Indicator::new("keyboard", status, text)]
}

fn camera_key(camera: CameraState) -> &'static str {
    match camera {
        CameraState::NotTested => "report.camera.not_tested",
        CameraState::Available => "report.camera.available",
        CameraState::PrivacyBlocked => "report.camera.privacy",
        CameraState::Unavailable => "report.camera.unavailable",
        CameraState::Rejected => "report.camera.rejected",
        CameraState::Error => "report.camera.error",
    }
}

fn av_indicator(result: &AvResult, i18n: &I18n) -> Vec<Indicator> {
    let status = verdict_status(result.verdict);
    let yes = i18n.t("manual.verdict.pass");
    let no = i18n.t("manual.verdict.fail");
    let na = i18n.t("common.na");
    let option = |value: Option<bool>| match value {
        Some(true) => yes.clone(),
        Some(false) => no.clone(),
        None => na.clone(),
    };
    let speaker = option(result.speaker_ok);
    let mic = option(result.mic_ok);
    let text = i18n.format(
        "report.indicator.av",
        &[
            ("speaker", &speaker),
            ("mic", &mic),
            ("camera", &i18n.t(camera_key(result.camera))),
        ],
    );
    vec![Indicator::new("av", status, text)]
}

fn temp_text(temp: &TempReading, i18n: &I18n) -> String {
    match temp {
        TempReading::Value(value) => format!("{value:.1} °C"),
        TempReading::NeedsAdmin => i18n.t("stress.temp.needs_admin"),
        TempReading::Unsupported => i18n.t("stress.temp.unsupported"),
        TempReading::Error(message) => {
            i18n.format("report.indicator.temp_error", &[("message", message)])
        }
    }
}

fn stress_indicators(result: &StressResult, config: &ScoringConfig, i18n: &I18n) -> Vec<Indicator> {
    let mut indicators = Vec::new();
    if result.error.is_some() {
        return vec![Indicator::new(
            "stress_performance",
            Status::Na,
            i18n.t("report.indicator.stress_not_run"),
        )];
    }
    let performance_status = match (result.stop_reason, result.average_performance_percent) {
        (StressStopReason::OverTemperature, _) => Status::Critical,
        (StressStopReason::UserStopped, _) => Status::Na,
        (StressStopReason::Completed, Some(value)) => config.stress_performance.classify(value),
        (StressStopReason::Completed, None) => Status::Na,
    };
    let performance_text = match (result.stop_reason, result.average_performance_percent) {
        (StressStopReason::OverTemperature, _) => i18n.t("report.indicator.stress_overtemp"),
        (StressStopReason::UserStopped, _) => i18n.t("report.indicator.stress_stopped"),
        (StressStopReason::Completed, Some(value)) => i18n.format(
            "report.indicator.stress_performance",
            &[("value", &format!("{value:.1}"))],
        ),
        (StressStopReason::Completed, None) => i18n.t("report.indicator.stress_no_perf"),
    };
    indicators.push(Indicator::new(
        "stress_performance",
        performance_status,
        performance_text,
    ));

    let temp_status = match result.temp {
        TempReading::NeedsAdmin => Status::NeedsAdmin,
        TempReading::Unsupported | TempReading::Error(_) => Status::Na,
        TempReading::Value(_) if result.stop_reason == StressStopReason::OverTemperature => {
            Status::Critical
        }
        TempReading::Value(_) => Status::Info,
    };
    indicators.push(Indicator::new(
        "acpi_temperature",
        temp_status,
        i18n.format(
            "report.indicator.stress_temp",
            &[("value", &temp_text(&result.temp, i18n))],
        ),
    ));
    let ram_is_pattern_failure = result
        .ram_error
        .as_deref()
        .is_some_and(|message| message.to_ascii_lowercase().contains("mismatch"));
    let ram_status = if result.ram_ok {
        Status::Info
    } else if ram_is_pattern_failure {
        Status::Critical
    } else {
        Status::Na
    };
    let ram_text = if result.ram_ok {
        i18n.format(
            "report.indicator.stress_ram_ok",
            &[(
                "mb",
                &(result.ram_checked_bytes / (1024 * 1024)).to_string(),
            )],
        )
    } else {
        i18n.format(
            "report.indicator.stress_ram_missing",
            &[("message", result.ram_error.as_deref().unwrap_or("—"))],
        )
    };
    indicators.push(Indicator::new("quick_ram", ram_status, ram_text));
    indicators
}

fn ports_indicator(result: &PortsResult, i18n: &I18n) -> Vec<Indicator> {
    if result.error.is_some() {
        return vec![Indicator::new(
            "ports",
            Status::Na,
            i18n.t("report.indicator.ports_error"),
        )];
    }
    let status = if result.ac_online == Some(false)
        || result.usb_errors > 0
        || result.usb_nodes == 0
        || result.usb_root_hubs == 0
    {
        Status::Warning
    } else {
        Status::Pass
    };
    let text = i18n.format(
        "report.indicator.ports",
        &[
            ("nodes", &result.usb_nodes.to_string()),
            ("hubs", &result.usb_root_hubs.to_string()),
            ("errors", &result.usb_errors.to_string()),
        ],
    );
    vec![Indicator::new("ports", status, text)]
}
