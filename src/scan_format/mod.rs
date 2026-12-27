mod battery;
mod devices;
mod manual;
pub mod physical;
mod ports;
mod storage;
mod stress;
mod system;

use crate::hardware::probe::Probe;
use crate::i18n::I18n;
use crate::scan::{AutoScanResult, TIMEOUT_ERROR};

use battery::format_battery;
use devices::format_devices;
pub use manual::format_manual;
use storage::format_storage;
use system::format_system;

pub struct ScanDisplay {
    pub status_kind: &'static str,
    pub status_text: String,
    pub detail: String,
}

fn status_key(kind: &str) -> &'static str {
    match kind {
        "ok" => "scan.status.ok",
        "warning" => "scan.status.warning",
        "critical" => "scan.status.critical",
        "locked" => "scan.status.locked",
        "needs_admin" => "scan.status.needs_admin",
        "na" => "scan.status.na",
        "unsupported" => "scan.status.unsupported",
        _ => "scan.status.error",
    }
}

fn display(kind: &'static str, detail: String, i18n: &I18n) -> ScanDisplay {
    ScanDisplay {
        status_kind: kind,
        status_text: i18n.t(status_key(kind)),
        detail,
    }
}

fn error_detail(message: &str, i18n: &I18n) -> String {
    if message == TIMEOUT_ERROR {
        i18n.t("scan.timeout")
    } else {
        i18n.format("scan.error.detail", &[("message", message)])
    }
}

pub fn format_result(
    id: &str,
    result: &Result<AutoScanResult, String>,
    i18n: &I18n,
) -> ScanDisplay {
    let outcome = match result {
        Ok(outcome) => outcome,
        Err(message) => return display("error", error_detail(message, i18n), i18n),
    };
    match (id, outcome) {
        ("system", AutoScanResult::System { info, enterprise }) => {
            format_system(info, enterprise, i18n)
        }
        ("battery", AutoScanResult::Battery(probe)) => format_battery(probe, i18n),
        ("storage", AutoScanResult::Storage(probe)) => format_storage(probe, i18n),
        ("devices", AutoScanResult::Devices(probe)) => format_devices(probe, i18n),
        _ => display("error", error_detail("result mismatch", i18n), i18n),
    }
}

fn probe_problem<T>(probe: &Probe<T>, i18n: &I18n) -> Option<ScanDisplay> {
    match probe {
        Probe::Ok(_) => None,
        Probe::NeedsAdmin => Some(display("needs_admin", i18n.t("scan.admin.detail"), i18n)),
        Probe::Unsupported(message) => {
            Some(display("unsupported", error_detail(message, i18n), i18n))
        }
        Probe::Error(message) => Some(display("error", error_detail(message, i18n), i18n)),
    }
}

fn value_or_na(value: Option<String>, i18n: &I18n) -> String {
    value
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| i18n.t("common.na"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::windows::battery::BatteryReport;
    use crate::hardware::windows::storage::StorageReport;
    use crate::i18n::Language;

    #[test]
    fn missing_battery_and_storage_are_na_never_pass() {
        let i18n = I18n::new(Language::Vi);
        let battery = battery::format_battery(
            &Probe::Ok(BatteryReport {
                batteries: Vec::new(),
                win32_battery_count: None,
            }),
            &i18n,
        );
        assert_eq!(battery.status_kind, "na");
        assert_eq!(battery.status_text, "Không có dữ liệu");
        assert_eq!(battery.detail, "Không có pin.");

        let storage = storage::format_storage(
            &Probe::Ok(StorageReport {
                enumeration_source: "test",
                disks: Vec::new(),
                speed: None,
            }),
            &i18n,
        );
        assert_eq!(storage.status_kind, "na");
        assert_eq!(storage.detail, "Không có ổ trong hỗ trợ đọc.");
    }

    #[test]
    fn timeout_is_error_not_pass() {
        let i18n = I18n::new(Language::Vi);
        let result: Result<AutoScanResult, String> = Err(TIMEOUT_ERROR.into());
        let display = format_result("battery", &result, &i18n);
        assert_eq!(display.status_kind, "error");
        assert_eq!(display.detail, i18n.t("scan.timeout"));
    }
}

#[cfg(test)]
#[path = "phase4_tests.rs"]
mod phase4_tests;
