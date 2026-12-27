use crate::hardware::probe::Probe;
use crate::hardware::windows::storage::{DiskProbe, StorageHealth, StorageReport};
use crate::i18n::I18n;

use super::{ScanDisplay, display, error_detail, probe_problem, value_or_na};

pub(super) fn format_storage(probe: &Probe<StorageReport>, i18n: &I18n) -> ScanDisplay {
    if let Some(problem) = probe_problem(probe, i18n) {
        return problem;
    }
    let Probe::Ok(report) = probe else {
        return display("error", i18n.t("scan.status.error"), i18n);
    };
    let disks: Vec<&DiskProbe> = report
        .disks
        .iter()
        .filter(|disk| disk.skipped_reason.is_none())
        .collect();
    if disks.is_empty() {
        return display("na", i18n.t("scan.storage.none"), i18n);
    }
    let mut lines = Vec::new();
    let mut kind = "ok";
    for disk in disks.iter().take(2) {
        let (disk_lines, disk_kind) = storage_lines(disk, i18n);
        lines.extend(disk_lines);
        kind = worse_status(kind, disk_kind);
    }
    if let Some(speed) = &report.speed {
        let speed_line = match speed {
            Probe::Ok(data) => i18n.format(
                "scan.storage.speed",
                &[
                    ("read", &format!("{:.0}", data.read_mib_s)),
                    ("write", &format!("{:.0}", data.write_mib_s)),
                    ("size", &data.size_mib.to_string()),
                    ("drive", &data.drive),
                ],
            ),
            Probe::NeedsAdmin => i18n.t("scan.storage.speed_admin"),
            Probe::Unsupported(message) | Probe::Error(message) => {
                i18n.format("scan.storage.speed_unavailable", &[("reason", message)])
            }
        };
        lines.push(speed_line);
    }
    display(kind, lines.join("\n"), i18n)
}

fn storage_lines(disk: &DiskProbe, i18n: &I18n) -> (Vec<String>, &'static str) {
    let name = value_or_na(disk.friendly_name.clone(), i18n);
    let bus = disk.bus_type.clone().unwrap_or_else(|| i18n.t("common.na"));
    let Some(health) = &disk.health else {
        return (
            vec![i18n.format(
                "scan.storage.line1",
                &[
                    ("name", &name),
                    ("bus", &bus),
                    ("health", &i18n.t("scan.storage.health_na")),
                ],
            )],
            "na",
        );
    };
    match health {
        Probe::Ok(StorageHealth::Nvme(nvme)) => {
            let health_text = i18n.format(
                "scan.storage.health",
                &[("n", &format!("{:.0}", nvme.health_percent))],
            );
            let line1 = i18n.format(
                "scan.storage.line1",
                &[("name", &name), ("bus", &bus), ("health", &health_text)],
            );
            let temp = nvme
                .temperature_c
                .map(|c| format!("{c:.1} °C"))
                .unwrap_or_else(|| i18n.t("common.na"));
            let line2 = i18n.format(
                "scan.storage.line2",
                &[
                    ("media", &nvme.media_errors),
                    ("tbw", &format!("{:.2}", nvme.tbw_tb_decimal)),
                    ("hours", &nvme.power_on_hours),
                    ("temp", &temp),
                ],
            );
            let kind = if nvme.critical_warning_byte != 0 {
                "critical"
            } else if nvme.media_errors != "0" {
                "warning"
            } else {
                "ok"
            };
            (vec![line1, line2], kind)
        }
        Probe::Ok(StorageHealth::SataSmart(_)) => {
            let line1 = i18n.format(
                "scan.storage.line1",
                &[
                    ("name", &name),
                    ("bus", &bus),
                    ("health", &i18n.t("scan.storage.health_na")),
                ],
            );
            (vec![line1, i18n.t("scan.storage.sata")], "ok")
        }
        Probe::NeedsAdmin => {
            let line1 = i18n.format(
                "scan.storage.line1",
                &[
                    ("name", &name),
                    ("bus", &bus),
                    ("health", &i18n.t("scan.storage.health_na")),
                ],
            );
            (
                vec![line1, i18n.t("scan.storage.need_admin")],
                "needs_admin",
            )
        }
        Probe::Unsupported(message) => {
            let line1 = i18n.format(
                "scan.storage.line1",
                &[
                    ("name", &name),
                    ("bus", &bus),
                    ("health", &i18n.t("scan.storage.health_na")),
                ],
            );
            (vec![line1, error_detail(message, i18n)], "unsupported")
        }
        Probe::Error(message) => {
            let line1 = i18n.format(
                "scan.storage.line1",
                &[
                    ("name", &name),
                    ("bus", &bus),
                    ("health", &i18n.t("scan.storage.health_na")),
                ],
            );
            (vec![line1, error_detail(message, i18n)], "error")
        }
    }
}

fn worse_status(a: &'static str, b: &'static str) -> &'static str {
    fn rank(kind: &str) -> u8 {
        match kind {
            "critical" => 6,
            "error" => 5,
            "needs_admin" => 4,
            "warning" => 3,
            "unsupported" => 2,
            "na" => 1,
            _ => 0,
        }
    }
    if rank(b) > rank(a) { b } else { a }
}
