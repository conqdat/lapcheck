use serde::Serialize;
use serde_json::Value;

use super::wmi_util::{self, text, u64_of};
use crate::hardware::probe::{Probe, from_wmi};

#[derive(Debug, Serialize)]
pub struct DeviceInfo {
    pub name: Option<String>,
    pub pnp_class: Option<String>,
    pub pnp_device_id: Option<String>,
    pub manufacturer: Option<String>,
    pub status: Option<String>,
    pub config_manager_error_code: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct DevicesReport {
    pub total_pnp_entities: usize,
    pub problems: Vec<DeviceInfo>,
    pub disabled_code_22: Vec<DeviceInfo>,
    pub wifi_adapters: Vec<DeviceInfo>,
    pub bluetooth_adapters: Vec<DeviceInfo>,
    pub camera_devices: Vec<DeviceInfo>,
    pub microphone_devices: Vec<DeviceInfo>,
}

fn map_info(row: &Value) -> DeviceInfo {
    DeviceInfo {
        name: text(row, "Name"),
        pnp_class: text(row, "PNPClass"),
        pnp_device_id: text(row, "PNPDeviceID"),
        manufacturer: text(row, "Manufacturer"),
        status: text(row, "Status"),
        config_manager_error_code: u64_of(row, "ConfigManagerErrorCode"),
    }
}

fn contains_any(value: &Option<String>, needles: &[&str]) -> bool {
    value
        .as_deref()
        .map(|s| {
            let lower = s.to_ascii_lowercase();
            needles
                .iter()
                .any(|n| lower.contains(&n.to_ascii_lowercase()))
        })
        .unwrap_or(false)
}

pub fn collect() -> Probe<DevicesReport> {
    match collect_inner() {
        Ok(report) => Probe::Ok(report),
        Err(err) => from_wmi(err),
    }
}

fn collect_inner() -> Result<DevicesReport, wmi::WMIError> {
    let con = wmi_util::connect("ROOT\\CIMV2")?;
    let rows = wmi_util::query(
        &con,
        "SELECT Name, PNPClass, PNPDeviceID, Manufacturer, Status, ConfigManagerErrorCode FROM Win32_PnPEntity",
    )?;
    let infos: Vec<DeviceInfo> = rows.iter().map(map_info).collect();

    let problems: Vec<DeviceInfo> = infos
        .iter()
        .filter(|d| d.config_manager_error_code.is_some_and(|code| code != 0))
        .map(clone_info)
        .collect();
    let disabled_code_22: Vec<DeviceInfo> = infos
        .iter()
        .filter(|d| d.config_manager_error_code == Some(22))
        .map(clone_info)
        .collect();
    let wifi_adapters = infos
        .iter()
        .filter(|d| {
            contains_any(&d.name, &["wi-fi", "wifi", "wireless", "wlan", "802.11"])
                || (d.pnp_class.as_deref() == Some("Net")
                    && contains_any(&d.name, &["wireless", "wlan"]))
        })
        .map(clone_info)
        .collect();
    let bluetooth_adapters = infos
        .iter()
        .filter(|d| {
            contains_any(&d.name, &["bluetooth"]) || d.pnp_class.as_deref() == Some("Bluetooth")
        })
        .map(clone_info)
        .collect();
    let camera_devices = infos
        .iter()
        .filter(|d| {
            matches!(d.pnp_class.as_deref(), Some("Camera") | Some("Image"))
                || (d.pnp_class.as_deref() != Some("MEDIA") && contains_any(&d.name, &["webcam"]))
        })
        .map(clone_info)
        .collect();
    let microphone_devices = infos
        .iter()
        .filter(|d| {
            (d.pnp_class.as_deref() == Some("AudioEndpoint")
                && contains_any(&d.name, &["microphone", "mic array", "mic"]))
                || contains_any(&d.name, &["microphone", "mic array"])
        })
        .map(clone_info)
        .collect();

    Ok(DevicesReport {
        total_pnp_entities: infos.len(),
        problems,
        disabled_code_22,
        wifi_adapters,
        bluetooth_adapters,
        camera_devices,
        microphone_devices,
    })
}

fn clone_info(d: &DeviceInfo) -> DeviceInfo {
    DeviceInfo {
        name: d.name.clone(),
        pnp_class: d.pnp_class.clone(),
        pnp_device_id: d.pnp_device_id.clone(),
        manufacturer: d.manufacturer.clone(),
        status: d.status.clone(),
        config_manager_error_code: d.config_manager_error_code,
    }
}
