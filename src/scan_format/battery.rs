use crate::hardware::probe::Probe;
use crate::hardware::windows::battery::{BatteryInfo, BatteryReport};
use crate::i18n::I18n;

use super::{ScanDisplay, display, probe_problem, value_or_na};

pub(super) fn format_battery(probe: &Probe<BatteryReport>, i18n: &I18n) -> ScanDisplay {
    if let Some(problem) = probe_problem(probe, i18n) {
        return problem;
    }
    let Probe::Ok(report) = probe else {
        return display("error", i18n.t("scan.status.error"), i18n);
    };
    if report.batteries.is_empty() {
        return display("na", i18n.t("scan.battery.none"), i18n);
    }
    let mut lines = Vec::new();
    for battery in report.batteries.iter().take(2) {
        lines.extend(battery_lines(battery, i18n));
    }
    display("ok", lines.join("\n"), i18n)
}

fn battery_lines(battery: &BatteryInfo, i18n: &I18n) -> Vec<String> {
    let name = value_or_na(battery.device_name.clone(), i18n);
    let health = battery
        .health_percent_capped
        .map(|n| i18n.format("scan.battery.health", &[("n", &format!("{n:.0}"))]))
        .unwrap_or_else(|| i18n.t("scan.battery.health_na"));
    let cycles = battery
        .cycle_count
        .map(|n| i18n.format("scan.battery.cycles", &[("n", &n.to_string())]))
        .unwrap_or_else(|| i18n.t("scan.battery.cycles_na"));
    let line1 = i18n.format(
        "scan.battery.line1",
        &[("name", &name), ("health", &health), ("cycles", &cycles)],
    );
    let full = battery
        .full_charged_capacity_mwh
        .map(|n| n.to_string())
        .unwrap_or_else(|| i18n.t("common.na"));
    let design = battery
        .designed_capacity_mwh
        .map(|n| n.to_string())
        .unwrap_or_else(|| i18n.t("common.na"));
    let remaining = battery
        .remaining_capacity_mwh
        .map(|n| n.to_string())
        .unwrap_or_else(|| i18n.t("common.na"));
    let state = if battery.charging == Some(true) {
        i18n.t("scan.battery.state.charging")
    } else if battery.discharging == Some(true) {
        i18n.t("scan.battery.state.discharging")
    } else if battery.power_online == Some(true) {
        i18n.t("scan.battery.state.online")
    } else {
        i18n.t("scan.battery.state.offline")
    };
    let line2 = i18n.format(
        "scan.battery.line2",
        &[
            ("full", &full),
            ("design", &design),
            ("state", &state),
            ("remaining", &remaining),
        ],
    );
    let rate = battery
        .rate_w
        .map(|w| format!("{w:.1} W"))
        .unwrap_or_else(|| i18n.t("common.na"));
    let line3 = i18n.format("scan.battery.rate", &[("rate", &rate)]);
    vec![line1, line2, line3]
}
