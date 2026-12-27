use std::collections::BTreeMap;

use crate::hardware::probe::Probe;
use crate::hardware::windows::battery::{BatteryInfo, BatteryReport};
use crate::hardware::windows::enterprise::{
    AbsoluteSignals, DirectoryProbe, DsregStatus, EnrollmentEntry, EnrollmentsInfo, EnterpriseInfo,
};
use crate::hardware::windows::nvme::NvmeHealth;
use crate::hardware::windows::storage::{DiskProbe, StorageHealth, StorageReport};
use crate::i18n::{I18n, Language};
use crate::scan::AutoScanResult;

use super::config::ScoringConfig;
use super::engine::{Indicator, ModuleAssessment, Status};
use super::score_auto::assess_auto;

pub(super) const IDS: [&str; 9] = [
    "system", "battery", "storage", "devices", "screen", "input", "av", "stress", "ports",
];

pub(super) fn assessed(id: &'static str, status: Status) -> ModuleAssessment {
    if status.is_measured()
        || status == Status::Info
        || status == Status::NeedsAdmin
        || status == Status::Na
    {
        ModuleAssessment::from_indicators(id, vec![Indicator::new("test", status, "test")])
    } else {
        ModuleAssessment::unchecked(id, status)
    }
}

pub(super) fn modules(statuses: [Status; 9]) -> Vec<ModuleAssessment> {
    IDS.iter()
        .zip(statuses)
        .map(|(id, status)| assessed(id, status))
        .collect()
}

pub(super) fn battery_assessment(health: Option<f64>) -> ModuleAssessment {
    let battery = BatteryInfo {
        instance_name: None,
        device_name: Some("Test battery".into()),
        manufacturer: None,
        chemistry: None,
        designed_capacity_mwh: Some(50_000),
        full_charged_capacity_mwh: health.map(|percent| (percent * 500.0) as u64),
        health_raw_percent: health,
        health_percent_capped: health,
        cycle_count: Some(10),
        cycle_count_raw: Some(10),
        power_online: Some(true),
        charging: None,
        discharging: None,
        rate_mw: None,
        rate_w: None,
        remaining_capacity_mwh: None,
        voltage_mv: None,
        note: None,
    };
    let result: Result<AutoScanResult, String> =
        Ok(AutoScanResult::Battery(Probe::Ok(BatteryReport {
            batteries: if health.is_some() {
                vec![battery]
            } else {
                Vec::new()
            },
            win32_battery_count: None,
        })));
    let i18n = I18n::new(Language::Vi);
    assess_auto("battery", &result, &ScoringConfig::embedded(), &i18n)
}

pub(super) fn nvme(health: f64, critical: u8, media_errors: &str) -> NvmeHealth {
    NvmeHealth {
        query: "test",
        log_page: 2,
        critical_warning_byte: critical,
        critical_warning_bits: Vec::new(),
        temperature_c: None,
        available_spare_percent: 100,
        available_spare_threshold_percent: 10,
        percentage_used: (100.0 - health) as u8,
        health_percent: health,
        data_units_read: "0".into(),
        data_units_written: "0".into(),
        tbw_bytes: "0".into(),
        tbw_tb_decimal: 0.0,
        host_read_commands: "0".into(),
        host_write_commands: "0".into(),
        controller_busy_time_minutes: "0".into(),
        power_cycles: "0".into(),
        power_on_hours: "0".into(),
        unsafe_shutdowns: "0".into(),
        media_errors: media_errors.into(),
        error_info_log_entries: "0".into(),
        warning_composite_temp_time_minutes: 0,
        critical_composite_temp_time_minutes: 0,
        temperature_sensor_1_c: None,
        temperature_sensor_2_c: None,
        raw_health_log_hex: String::new(),
    }
}

pub(super) fn storage_assessment(
    health: f64,
    critical: u8,
    media_errors: &str,
) -> ModuleAssessment {
    let disk = DiskProbe {
        index: Some(0),
        friendly_name: Some("Test SSD".into()),
        serial_number: None,
        bus_type_code: Some(17),
        bus_type: Some("NVMe".into()),
        media_type_code: Some(4),
        media_type: Some("SSD".into()),
        size_bytes: None,
        wmi_health_status: None,
        wmi_operational_status: None,
        skipped_reason: None,
        open_access_used: None,
        health: Some(Probe::Ok(StorageHealth::Nvme(nvme(
            health,
            critical,
            media_errors,
        )))),
    };
    let result: Result<AutoScanResult, String> =
        Ok(AutoScanResult::Storage(Probe::Ok(StorageReport {
            enumeration_source: "test",
            disks: vec![disk],
            speed: None,
        })));
    let i18n = I18n::new(Language::Vi);
    assess_auto("storage", &result, &ScoringConfig::embedded(), &i18n)
}

pub(super) fn system_info() -> crate::hardware::windows::system::SystemInfo {
    use crate::hardware::windows::system::*;
    SystemInfo {
        computer: ComputerInfo {
            manufacturer: Some("LENOVO".into()),
            model: Some("21VR".into()),
            total_physical_memory_bytes: None,
            uuid: None,
        },
        bios: BiosInfo {
            manufacturer: None,
            version: None,
            smbios_bios_version: None,
            serial_number: Some("PF4X12345678".into()),
            release_date: None,
        },
        baseboard: None,
        processors: Vec::new(),
        memory: MemoryInfo {
            modules: Vec::new(),
            reported_slot_count: None,
            max_capacity_kb: None,
        },
        gpus: Vec::new(),
        os: OsInfo {
            caption: Some("Windows 11 Pro".into()),
            version: None,
            build_number: None,
            architecture: None,
        },
        activation: Vec::new(),
        activation_error: None,
    }
}

pub(super) fn enterprise(mdm: bool, admin: bool) -> EnterpriseInfo {
    EnterpriseInfo {
        dsregcmd: DsregStatus {
            available: true,
            exit_code: Some(0),
            selected_fields: BTreeMap::new(),
            stderr: None,
        },
        enrollments: EnrollmentsInfo {
            subkey_count: 1,
            entries: vec![EnrollmentEntry {
                subkey: "test".into(),
                provider_id: Some("Provider".into()),
                enrollment_type: Some(1),
                enrollment_state: Some(1),
                has_upn: mdm,
                has_discovery_service_url: false,
            }],
            error: None,
        },
        autopilot_cache: vec![DirectoryProbe {
            path: "test".into(),
            exists: Some(true),
            readable: !admin,
            entries: Vec::new(),
            error: admin.then(|| "Access is denied. (os error 5)".into()),
        }],
        absolute_signals: AbsoluteSignals {
            service_keys_present: Vec::new(),
            service_key_errors: Vec::new(),
            executable_files_present: Vec::new(),
        },
    }
}
