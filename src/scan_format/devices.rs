use crate::hardware::probe::Probe;
use crate::hardware::windows::devices::{DeviceInfo, DevicesReport};
use crate::i18n::I18n;

use super::{ScanDisplay, display, probe_problem, value_or_na};

pub(super) fn format_devices(probe: &Probe<DevicesReport>, i18n: &I18n) -> ScanDisplay {
    if let Some(problem) = probe_problem(probe, i18n) {
        return problem;
    }
    let Probe::Ok(report) = probe else {
        return display("error", i18n.t("scan.status.error"), i18n);
    };
    let count_line = i18n.format(
        "scan.devices.count",
        &[
            ("total", &report.total_pnp_entities.to_string()),
            ("problems", &report.problems.len().to_string()),
            ("disabled", &report.disabled_code_22.len().to_string()),
        ],
    );
    let wifi = adapter_names(&report.wifi_adapters, &["virtual", "direct"], i18n);
    let bluetooth = adapter_names(
        &report.bluetooth_adapters,
        &["audio", "software", "protocol", "enumerator"],
        i18n,
    );
    let mut lines = vec![count_line];
    if !report.problems.is_empty() {
        let names = report
            .problems
            .iter()
            .take(2)
            .map(|device| {
                let name = value_or_na(device.name.clone(), i18n);
                let code = device
                    .config_manager_error_code
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| i18n.t("common.na"));
                format!("{name} ({code})")
            })
            .collect::<Vec<_>>()
            .join("; ");
        lines.push(i18n.format("scan.devices.problems", &[("names", &names)]));
    }
    lines.push(i18n.format("scan.devices.wifi", &[("names", &wifi)]));
    lines.push(i18n.format("scan.devices.bluetooth", &[("names", &bluetooth)]));
    display(
        if report.problems.is_empty() {
            "ok"
        } else {
            "warning"
        },
        lines.join("\n"),
        i18n,
    )
}

fn adapter_names(devices: &[DeviceInfo], excluded: &[&str], i18n: &I18n) -> String {
    let mut names: Vec<String> = devices
        .iter()
        .filter_map(|device| device.name.clone())
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            !excluded.iter().any(|word| lower.contains(word)) && lower.trim() != "wi-fi"
        })
        .collect();
    if names.is_empty() {
        names = devices
            .iter()
            .filter_map(|device| device.name.clone())
            .take(1)
            .collect();
    }
    names.dedup();
    if names.is_empty() {
        i18n.t("scan.devices.none")
    } else {
        names.into_iter().take(2).collect::<Vec<_>>().join(" / ")
    }
}
