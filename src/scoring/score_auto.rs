use crate::hardware::probe::Probe;
use crate::hardware::windows::battery::BatteryReport;
use crate::hardware::windows::devices::DevicesReport;
use crate::hardware::windows::enterprise::EnterpriseInfo;
use crate::hardware::windows::storage::{StorageHealth, StorageReport};
use crate::hardware::windows::system::SystemInfo;
use crate::i18n::I18n;
use crate::scan::AutoScanResult;

use super::config::ScoringConfig;
use super::{Indicator, ModuleAssessment, Status};

pub(super) fn assess_auto(
    id: &'static str,
    result: &Result<AutoScanResult, String>,
    config: &ScoringConfig,
    i18n: &I18n,
) -> ModuleAssessment {
    let indicators = match result {
        Err(message) => vec![Indicator::new(
            "read_error",
            Status::Na,
            i18n.format("report.indicator.read_error", &[("message", message)]),
        )],
        Ok(AutoScanResult::System { info, enterprise }) if id == "system" => {
            system_indicators(info, enterprise, i18n)
        }
        Ok(AutoScanResult::Battery(probe)) if id == "battery" => {
            battery_indicators(probe, config, i18n)
        }
        Ok(AutoScanResult::Storage(probe)) if id == "storage" => {
            storage_indicators(probe, config, i18n)
        }
        Ok(AutoScanResult::Devices(probe)) if id == "devices" => devices_indicators(probe, i18n),
        _ => vec![Indicator::new(
            "read_error",
            Status::Na,
            i18n.t("report.indicator.result_mismatch"),
        )],
    };
    ModuleAssessment::from_indicators(id, indicators)
}

fn probe_issue_text(probe: &Probe<impl Sized>, i18n: &I18n) -> (&'static str, String) {
    match probe {
        Probe::NeedsAdmin => (
            Status::NeedsAdmin.kind(),
            i18n.t("report.indicator.needs_admin"),
        ),
        Probe::Unsupported(message) | Probe::Error(message) => (
            Status::Na.kind(),
            i18n.format("report.indicator.read_error", &[("message", message)]),
        ),
        Probe::Ok(_) => (Status::Na.kind(), i18n.t("report.indicator.unavailable")),
    }
}

fn issue_status(kind: &str) -> Status {
    if kind == Status::NeedsAdmin.kind() {
        Status::NeedsAdmin
    } else {
        Status::Na
    }
}

fn battery_indicators(
    probe: &Probe<BatteryReport>,
    config: &ScoringConfig,
    i18n: &I18n,
) -> Vec<Indicator> {
    match probe {
        Probe::Ok(report) if report.batteries.is_empty() => vec![Indicator::new(
            "battery_health",
            Status::Na,
            i18n.t("report.indicator.battery_none"),
        )],
        Probe::Ok(report) => {
            let mut indicators = Vec::new();
            for (index, battery) in report.batteries.iter().enumerate() {
                let number = (index + 1).to_string();
                if let Some(health) = battery.health_percent_capped {
                    let status = config.battery.classify(health);
                    let text = i18n.format(
                        "report.indicator.battery_health",
                        &[("index", &number), ("health", &format!("{health:.0}"))],
                    );
                    indicators.push(Indicator::new("battery_health", status, text));
                } else {
                    indicators.push(Indicator::new(
                        "battery_health",
                        Status::Na,
                        i18n.format("report.indicator.battery_missing", &[("index", &number)]),
                    ));
                }
            }
            indicators
        }
        other => {
            let (kind, text) = probe_issue_text(other, i18n);
            vec![Indicator::new("battery_health", issue_status(kind), text)]
        }
    }
}

fn storage_indicators(
    probe: &Probe<StorageReport>,
    config: &ScoringConfig,
    i18n: &I18n,
) -> Vec<Indicator> {
    let Probe::Ok(report) = probe else {
        let (kind, text) = probe_issue_text(probe, i18n);
        return vec![Indicator::new("storage_health", issue_status(kind), text)];
    };
    let disks: Vec<_> = report
        .disks
        .iter()
        .filter(|disk| disk.skipped_reason.is_none())
        .collect();
    if disks.is_empty() {
        return vec![Indicator::new(
            "storage_health",
            Status::Na,
            i18n.t("report.indicator.storage_none"),
        )];
    }
    let mut indicators = Vec::new();
    for (index, disk) in disks.iter().enumerate() {
        let name = disk.friendly_name.clone().unwrap_or_else(|| {
            i18n.format(
                "report.indicator.disk",
                &[("index", &(index + 1).to_string())],
            )
        });
        match &disk.health {
            Some(Probe::Ok(StorageHealth::Nvme(nvme))) => {
                let status = if nvme.critical_warning_byte != 0 {
                    Status::Critical
                } else {
                    config.storage_health.classify(nvme.health_percent)
                };
                let text = if nvme.critical_warning_byte != 0 {
                    i18n.format(
                        "report.indicator.storage_health_critical",
                        &[
                            ("name", &name),
                            ("health", &format!("{:.0}", nvme.health_percent)),
                        ],
                    )
                } else {
                    i18n.format(
                        "report.indicator.storage_health",
                        &[
                            ("name", &name),
                            ("health", &format!("{:.0}", nvme.health_percent)),
                        ],
                    )
                };
                indicators.push(Indicator::new("storage_health", status, text));
                match nvme.media_errors.trim().parse::<u64>() {
                    Ok(errors) => {
                        let status = if errors > config.media_errors_warn_above {
                            Status::Warning
                        } else {
                            Status::Pass
                        };
                        let text = i18n.format(
                            "report.indicator.media_errors",
                            &[("name", &name), ("errors", &errors.to_string())],
                        );
                        indicators.push(Indicator::new("media_errors", status, text));
                    }
                    Err(_) => indicators.push(Indicator::new(
                        "media_errors",
                        Status::Na,
                        i18n.format(
                            "report.indicator.media_unreadable",
                            &[("name", &name), ("value", nvme.media_errors.trim())],
                        ),
                    )),
                }
            }
            Some(Probe::Ok(StorageHealth::SataSmart(_))) => indicators.push(Indicator::new(
                "storage_health",
                Status::Na,
                i18n.format("report.indicator.sata_unscored", &[("name", &name)]),
            )),
            Some(Probe::NeedsAdmin) => indicators.push(Indicator::new(
                "storage_health",
                Status::NeedsAdmin,
                i18n.format("report.indicator.storage_admin", &[("name", &name)]),
            )),
            Some(Probe::Unsupported(message) | Probe::Error(message)) => {
                indicators.push(Indicator::new(
                    "storage_health",
                    Status::Na,
                    i18n.format(
                        "report.indicator.storage_unreadable",
                        &[("name", &name), ("message", message)],
                    ),
                ));
            }
            None => indicators.push(Indicator::new(
                "storage_health",
                Status::Na,
                i18n.format("report.indicator.storage_missing", &[("name", &name)]),
            )),
        }
    }
    indicators
}

fn devices_indicators(probe: &Probe<DevicesReport>, i18n: &I18n) -> Vec<Indicator> {
    match probe {
        Probe::Ok(report) => {
            let status = if report.problems.is_empty() {
                Status::Pass
            } else {
                Status::Warning
            };
            let text = i18n.format(
                "report.indicator.devices",
                &[
                    ("total", &report.total_pnp_entities.to_string()),
                    ("problems", &report.problems.len().to_string()),
                ],
            );
            vec![Indicator::new("devices", status, text)]
        }
        other => {
            let (kind, text) = probe_issue_text(other, i18n);
            vec![Indicator::new("devices", issue_status(kind), text)]
        }
    }
}

fn system_indicators(
    info: &Probe<SystemInfo>,
    enterprise: &Probe<EnterpriseInfo>,
    i18n: &I18n,
) -> Vec<Indicator> {
    let mut indicators = Vec::new();
    if !matches!(info, Probe::Ok(_)) {
        let (kind, text) = probe_issue_text(info, i18n);
        indicators.push(Indicator::new("system_info", issue_status(kind), text));
    }
    match enterprise {
        Probe::Ok(ent) => {
            if ent.has_enterprise_lock() {
                let mut reasons = Vec::new();
                if ent.has_mdm_enrollment() {
                    reasons.push(i18n.t("report.indicator.reason_mdm"));
                }
                if ent.has_dsreg_join() {
                    reasons.push(i18n.t("report.indicator.reason_join"));
                }
                if ent.has_absolute_signal() {
                    reasons.push(i18n.t("report.indicator.reason_absolute"));
                }
                indicators.push(Indicator::new(
                    "mdm_absolute",
                    Status::Critical,
                    i18n.format("report.indicator.lock", &[("reasons", &reasons.join(", "))]),
                ));
            }
            let mut unchecked = false;
            if ent.autopilot_needs_admin() || ent.enrollments_need_admin() {
                unchecked = true;
                indicators.push(Indicator::new(
                    "admin_check",
                    Status::NeedsAdmin,
                    i18n.t("report.indicator.system_admin"),
                ));
            }
            let other_error = ent.autopilot_has_other_error()
                || (ent.enrollments.error.is_some() && !ent.enrollments_need_admin());
            let autopilot_missing = ent.autopilot_cache.is_empty();
            if other_error || autopilot_missing {
                unchecked = true;
                indicators.push(Indicator::new(
                    "system_check",
                    Status::Na,
                    i18n.t("report.indicator.system_unreadable"),
                ));
            }
            let dsreg_unreadable = !ent.dsregcmd.available
                || ent.dsregcmd.exit_code != Some(0)
                || ent.dsregcmd.selected_fields.is_empty();
            if dsreg_unreadable {
                unchecked = true;
                indicators.push(Indicator::new(
                    "domain_check",
                    Status::Na,
                    i18n.t("report.indicator.dsreg_unreadable"),
                ));
            }
            if !ent.absolute_signals.service_key_errors.is_empty() {
                unchecked = true;
                indicators.push(Indicator::new(
                    "absolute_check",
                    Status::Na,
                    i18n.t("report.indicator.absolute_unreadable"),
                ));
            }
            if !ent.has_enterprise_lock() && !unchecked {
                indicators.push(Indicator::new(
                    "mdm_absolute",
                    Status::Info,
                    i18n.t("report.indicator.system_clean"),
                ));
            }
        }
        other => {
            let (kind, text) = probe_issue_text(other, i18n);
            indicators.push(Indicator::new("mdm_absolute", issue_status(kind), text));
        }
    }
    indicators
}
