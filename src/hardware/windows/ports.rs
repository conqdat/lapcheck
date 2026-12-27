//! Nhận diện nguồn sạc, USB và USB4/Type-C hiện có qua PnP/WMI.

use crate::hardware::windows::stress_probe::{AcState, ac_state, battery_charging};
use crate::hardware::windows::wmi_util;
use crate::phase4::PortsResult;

pub fn scan_ports() -> Result<PortsResult, String> {
    let connection = wmi_util::connect("root\\CIMV2").map_err(|error| error.to_string())?;
    let rows = wmi_util::query(
        &connection,
        "SELECT Name, PNPDeviceID, Status, ConfigManagerErrorCode FROM Win32_PnPEntity",
    )
    .map_err(|error| error.to_string())?;
    let mut usb_nodes = 0usize;
    let mut usb_root_hubs = 0usize;
    let mut usb_errors = 0usize;
    let mut usb4_host_routers = 0usize;
    let mut ucsi_present = false;
    for row in &rows {
        let id = wmi_util::text(row, "PNPDeviceID")
            .unwrap_or_default()
            .to_uppercase();
        let name = wmi_util::text(row, "Name")
            .unwrap_or_default()
            .to_uppercase();
        if id.starts_with("USB\\") {
            usb_nodes += 1;
            if id.starts_with("USB\\ROOT_HUB") {
                usb_root_hubs += 1;
            }
            let status = wmi_util::text(row, "Status").unwrap_or_default();
            let error_code = wmi_util::u64_of(row, "ConfigManagerErrorCode").unwrap_or(0);
            if error_code != 0 || (!status.is_empty() && status != "OK") {
                usb_errors += 1;
            }
        }
        if id.starts_with("USB4\\")
            || id.contains("USB4_MS_CM")
            || name.contains("USB4(TM) HOST ROUTER")
        {
            usb4_host_routers += 1;
        }
        if id.contains("USBC000") || name.contains("UCM-UCSI") || name.contains("UCSI") {
            ucsi_present = true;
        }
    }
    let ac_online = match ac_state() {
        AcState::Online => Some(true),
        AcState::Offline => Some(false),
        AcState::Unknown => None,
    };
    Ok(PortsResult {
        error: None,
        ac_online,
        charging: battery_charging(),
        usb_nodes,
        usb_root_hubs,
        usb_errors,
        usb4_host_routers,
        ucsi_present,
    })
}
