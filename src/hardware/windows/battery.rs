use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use super::wmi_util::{self, bool_of, text, u64_of};
use crate::hardware::probe::{Probe, from_wmi};

#[derive(Debug, Serialize)]
pub struct BatteryReport {
    pub batteries: Vec<BatteryInfo>,
    pub win32_battery_count: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct BatteryInfo {
    pub instance_name: Option<String>,
    pub device_name: Option<String>,
    pub manufacturer: Option<String>,
    pub chemistry: Option<String>,
    pub designed_capacity_mwh: Option<u64>,
    pub full_charged_capacity_mwh: Option<u64>,
    pub health_raw_percent: Option<f64>,
    pub health_percent_capped: Option<f64>,
    pub cycle_count: Option<u64>,
    pub cycle_count_raw: Option<u64>,
    pub power_online: Option<bool>,
    pub charging: Option<bool>,
    pub discharging: Option<bool>,
    pub rate_mw: Option<u64>,
    pub rate_w: Option<f64>,
    pub remaining_capacity_mwh: Option<u64>,
    pub voltage_mv: Option<u64>,
    pub note: Option<String>,
}

fn key_of(row: &Value) -> Option<String> {
    text(row, "InstanceName").map(|s| s.to_ascii_lowercase())
}

fn indexed(rows: &[Value]) -> HashMap<String, &Value> {
    rows.iter()
        .filter_map(|row| key_of(row).map(|key| (key, row)))
        .collect()
}

fn lookup<'a>(map: &'a HashMap<String, &Value>, key: Option<&String>) -> Option<&'a Value> {
    key.and_then(|k| map.get(k)).copied()
}

pub fn collect() -> Probe<BatteryReport> {
    match collect_inner() {
        Ok(report) => Probe::Ok(report),
        Err(err) => from_wmi(err),
    }
}

fn collect_inner() -> Result<BatteryReport, wmi::WMIError> {
    let con = wmi_util::connect("ROOT\\WMI")?;
    let static_rows = wmi_util::query(&con, "SELECT * FROM BatteryStaticData")?;
    let full_rows = wmi_util::query(&con, "SELECT * FROM BatteryFullChargedCapacity")?;
    let cycle_rows = wmi_util::query(&con, "SELECT * FROM BatteryCycleCount")?;
    let status_rows = wmi_util::query(&con, "SELECT * FROM BatteryStatus")?;

    let full = indexed(&full_rows);
    let cycles = indexed(&cycle_rows);
    let status = indexed(&status_rows);

    let mut batteries = Vec::new();
    for row in &static_rows {
        let key = key_of(row);
        let full_row = lookup(&full, key.as_ref());
        let cycle_row = lookup(&cycles, key.as_ref());
        let status_row = lookup(&status, key.as_ref());

        let designed = u64_of(row, "DesignedCapacity");
        let charged = full_row.and_then(|v| u64_of(v, "FullChargedCapacity"));
        let (raw_health, capped_health) = match (designed, charged) {
            (Some(design), Some(charge)) if design > 0 => {
                let raw = charge as f64 / design as f64 * 100.0;
                (Some(raw), Some(raw.min(100.0)))
            }
            _ => (None, None),
        };
        let cycle_raw = cycle_row.and_then(|v| u64_of(v, "CycleCount"));
        let cycle_count = cycle_raw.filter(|n| *n > 0);
        let rate_mw = status_row.and_then(|v| u64_of(v, "Rate"));
        let notes = [
            (
                designs_missing(designed),
                "Thiếu DesignedCapacity hoặc bằng 0",
            ),
            (cycle_count.is_none(), "Cycle count thiếu hoặc bằng 0 → N/A"),
            (status_row.is_none(), "Không có bản ghi BatteryStatus"),
        ];
        let note = notes
            .iter()
            .filter(|(flag, _)| *flag)
            .map(|(_, text)| *text)
            .collect::<Vec<_>>()
            .join("; ");
        batteries.push(BatteryInfo {
            instance_name: text(row, "InstanceName"),
            device_name: text(row, "DeviceName"),
            manufacturer: text(row, "ManufacturerName"),
            chemistry: text(row, "Chemistry"),
            designed_capacity_mwh: designed,
            full_charged_capacity_mwh: charged,
            health_raw_percent: raw_health,
            health_percent_capped: capped_health,
            cycle_count,
            cycle_count_raw: cycle_raw,
            power_online: status_row.and_then(|v| bool_of(v, "PowerOnline")),
            charging: status_row.and_then(|v| bool_of(v, "Charging")),
            discharging: status_row.and_then(|v| bool_of(v, "Discharging")),
            rate_mw,
            rate_w: rate_mw.map(|mw| mw as f64 / 1000.0),
            remaining_capacity_mwh: status_row.and_then(|v| u64_of(v, "RemainingCapacity")),
            voltage_mv: status_row.and_then(|v| u64_of(v, "Voltage")),
            note: if note.is_empty() { None } else { Some(note) },
        });
    }

    // Đối chiếu số lượng với lớp Win32_Battery cổ điển; lỗi ở đây không làm mất dữ liệu root\wmi.
    let win32_battery_count = wmi_util::connect("ROOT\\CIMV2")
        .ok()
        .and_then(|c| wmi_util::query(&c, "SELECT DeviceID FROM Win32_Battery").ok())
        .map(|rows| rows.len());

    Ok(BatteryReport {
        batteries,
        win32_battery_count,
    })
}

fn designs_missing(designed: Option<u64>) -> bool {
    !matches!(designed, Some(n) if n > 0)
}
