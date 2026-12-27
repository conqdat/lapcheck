use crate::hardware::probe::Probe;
use crate::hardware::windows::enterprise::EnterpriseInfo;
use crate::hardware::windows::system::SystemInfo;
use crate::i18n::I18n;

use super::{ScanDisplay, display, probe_problem, value_or_na};

pub(super) fn format_system(
    info: &Probe<SystemInfo>,
    enterprise: &Probe<EnterpriseInfo>,
    i18n: &I18n,
) -> ScanDisplay {
    if let Some(problem) = probe_problem(info, i18n) {
        return problem;
    }
    if let Some(problem) = probe_problem(enterprise, i18n) {
        return problem;
    }
    let (Probe::Ok(info), Probe::Ok(ent)) = (info, enterprise) else {
        return display("error", i18n.t("scan.status.error"), i18n);
    };

    let make_model = [
        info.computer.manufacturer.as_deref(),
        info.computer.model.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let serial = value_or_na(info.bios.serial_number.clone(), i18n);
    let bios = value_or_na(
        info.bios
            .smbios_bios_version
            .clone()
            .or(info.bios.version.clone()),
        i18n,
    );
    let line1 = i18n.format(
        "scan.system.identity",
        &[
            ("device", &value_or_na(Some(make_model), i18n)),
            ("serial", &serial),
            ("bios", &bios),
        ],
    );

    let cpu = info.processors.first();
    let cpu_name = value_or_na(cpu.and_then(|c| c.name.clone()), i18n);
    let cores = cpu
        .and_then(|c| c.cores)
        .map_or_else(|| i18n.t("common.na"), |n| n.to_string());
    let threads = cpu
        .and_then(|c| c.logical_processors)
        .map_or_else(|| i18n.t("common.na"), |n| n.to_string());
    let module_bytes: u64 = info
        .memory
        .modules
        .iter()
        .filter_map(|m| m.capacity_bytes)
        .sum();
    let ram = if module_bytes > 0 {
        format!("{:.1}", module_bytes as f64 / 1024.0 / 1024.0 / 1024.0)
    } else if let Some(bytes) = info.computer.total_physical_memory_bytes {
        format!("{:.1}", bytes as f64 / 1024.0 / 1024.0 / 1024.0)
    } else {
        i18n.t("common.na")
    };
    let gpu = info
        .gpus
        .iter()
        .filter_map(|g| g.name.clone())
        .take(2)
        .collect::<Vec<_>>()
        .join(" / ");
    let line2 = i18n.format(
        "scan.system.hardware",
        &[
            ("cpu", &cpu_name),
            ("cores", &cores),
            ("threads", &threads),
            ("ram", &ram),
            ("gpu", &value_or_na(Some(gpu), i18n)),
        ],
    );

    // OS caption must come from Win32_OperatingSystem (never Registry ProductName).
    let os = value_or_na(info.os.caption.clone(), i18n);
    let version = value_or_na(info.os.version.clone(), i18n);
    let build = value_or_na(info.os.build_number.clone(), i18n);
    let activation = info
        .activation
        .iter()
        .map(|item| item.license_status_text.clone())
        .next()
        .unwrap_or_else(|| i18n.t("common.na"));
    let line3 = i18n.format(
        "scan.system.os",
        &[
            ("os", &os),
            ("version", &version),
            ("build", &build),
            ("activation", &activation),
        ],
    );

    let lock = if ent.has_mdm_enrollment() {
        i18n.t("scan.mdm.enrollment")
    } else if ent.has_dsreg_join() {
        i18n.t("scan.mdm.join")
    } else if ent.has_absolute_signal() {
        i18n.t("scan.mdm.absolute")
    } else {
        i18n.t("scan.mdm.none")
    };
    let autopilot = if ent.autopilot_needs_admin() {
        i18n.t("scan.autopilot.admin")
    } else if !ent.autopilot_readable() || ent.autopilot_has_other_error() {
        i18n.t("scan.autopilot.error")
    } else {
        i18n.t("scan.autopilot.ok")
    };
    let line4 = i18n.format(
        "scan.system.enterprise",
        &[("lock", &lock), ("autopilot", &autopilot)],
    );

    let kind = if ent.has_enterprise_lock() {
        "locked"
    } else if ent.autopilot_needs_admin() || ent.enrollments_need_admin() {
        "needs_admin"
    } else if ent.autopilot_has_other_error() || ent.enrollments.error.is_some() {
        "warning"
    } else {
        "ok"
    };
    display(kind, [line1, line2, line3, line4].join("\n"), i18n)
}
