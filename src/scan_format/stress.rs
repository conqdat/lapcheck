use crate::i18n::I18n;
use crate::phase4::{StressResult, StressStopReason, TempReading};

use super::ScanDisplay;

fn temperature(temp: &TempReading, i18n: &I18n) -> String {
    match temp {
        TempReading::Value(value) => format!("{value:.1} °C"),
        TempReading::NeedsAdmin => i18n.t("scan.stress.temp.needs_admin"),
        TempReading::Unsupported => i18n.t("scan.stress.temp.unsupported"),
        TempReading::Error(message) => {
            i18n.format("scan.stress.temp.error", &[("message", message)])
        }
    }
}

pub fn format_stress(result: &StressResult, i18n: &I18n) -> ScanDisplay {
    if let Some(error) = &result.error {
        return ScanDisplay {
            status_kind: "error",
            status_text: i18n.t("scan.status.error"),
            detail: i18n.format("scan.stress.error", &[("message", error)]),
        };
    }
    let temp_text = temperature(&result.temp, i18n);
    let ram = if result.ram_ok {
        i18n.format(
            "scan.stress.ram_ok",
            &[(
                "mb",
                &(result.ram_checked_bytes / (1024 * 1024)).to_string(),
            )],
        )
    } else {
        i18n.format(
            "scan.stress.ram_error",
            &[("message", result.ram_error.as_deref().unwrap_or("—"))],
        )
    };
    let avg_load = result
        .average_load_percent
        .map_or_else(|| i18n.t("common.na"), |v| format!("{v:.1}%"));
    let avg_perf = result
        .average_performance_percent
        .map_or_else(|| i18n.t("common.na"), |v| format!("{v:.1}%"));
    let avg_freq = result
        .average_frequency_mhz
        .map_or_else(|| i18n.t("common.na"), |v| format!("{v:.0} MHz"));
    let mut detail = i18n.format(
        "scan.stress.detail",
        &[
            ("workers", &result.workers.to_string()),
            ("elapsed", &result.elapsed_secs.to_string()),
            ("requested", &result.requested_secs.to_string()),
            ("load", &avg_load),
            ("performance", &avg_perf),
            ("frequency", &avg_freq),
            ("temp", &temp_text),
            ("ram", &ram),
        ],
    );
    if result.on_battery {
        detail.push('\n');
        detail.push_str(&i18n.t("scan.stress.on_battery"));
    }
    let (kind, text) = match result.stop_reason {
        StressStopReason::OverTemperature => ("warning", "scan.stress.status.overtemp"),
        StressStopReason::UserStopped => ("warning", "scan.stress.status.stopped"),
        StressStopReason::Completed if matches!(result.temp, TempReading::NeedsAdmin) => {
            ("needs_admin", "scan.stress.status.needs_admin")
        }
        StressStopReason::Completed => ("ok", "scan.stress.status.done"),
    };
    ScanDisplay {
        status_kind: kind,
        status_text: i18n.t(text),
        detail,
    }
}
