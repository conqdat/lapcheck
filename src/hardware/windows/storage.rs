use std::ptr;

use serde::Serialize;
use serde_json::Value;
use windows_sys::Win32::Foundation::{
    GENERIC_READ, GENERIC_WRITE, GetLastError, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};

use super::nvme::{self, NvmeHealth};
use super::sata::{self, SataHealth};
use super::storage_speed::{self, StorageSpeed};
use super::winutil::{OwnedHandle, to_wide};
use super::wmi_util::{self, text, u64_of};
use crate::hardware::probe::{Probe, from_wmi, status_for_win_error};

#[derive(Debug, Serialize)]
pub struct StorageReport {
    pub enumeration_source: &'static str,
    pub disks: Vec<DiskProbe>,
    pub speed: Option<Probe<StorageSpeed>>,
}

#[derive(Debug, Serialize)]
pub struct DiskProbe {
    pub index: Option<u32>,
    pub friendly_name: Option<String>,
    pub serial_number: Option<String>,
    pub bus_type_code: Option<u64>,
    pub bus_type: Option<String>,
    pub media_type_code: Option<u64>,
    pub media_type: Option<String>,
    pub size_bytes: Option<u64>,
    pub wmi_health_status: Option<Value>,
    pub wmi_operational_status: Option<Value>,
    pub skipped_reason: Option<String>,
    pub open_access_used: Option<String>,
    pub health: Option<Probe<StorageHealth>>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum StorageHealth {
    Nvme(NvmeHealth),
    SataSmart(SataHealth),
}

fn bus_type_label(code: u64) -> String {
    let label = match code {
        0 => "Unknown",
        1 => "SCSI",
        2 => "ATAPI",
        3 => "ATA",
        4 => "IEEE1394",
        5 => "SSA",
        6 => "FibreChannel",
        7 => "USB",
        8 => "RAID",
        9 => "iSCSI",
        10 => "SAS",
        11 => "SATA",
        12 => "SD",
        13 => "MMC",
        14 => "Virtual",
        15 => "FileBackedVirtual",
        16 => "StorageSpaces",
        17 => "NVMe",
        18 => "SCM",
        19 => "UFS",
        _ => "Unknown",
    };
    format!("{label} ({code})")
}

fn media_type_label(code: u64) -> &'static str {
    match code {
        0 => "Unspecified",
        3 => "HDD",
        4 => "SSD",
        5 => "SCM",
        _ => "Unknown",
    }
}

fn open_device(index: u32) -> Result<(OwnedHandle, &'static str), Probe<StorageHealth>> {
    let path = format!(r"\\.\PhysicalDrive{index}");
    let path_w = to_wide(&path);
    let attempts: [(u32, &'static str); 3] = [
        (0, "0 (query-only)"),
        (GENERIC_READ, "GENERIC_READ"),
        (GENERIC_READ | GENERIC_WRITE, "GENERIC_READ|GENERIC_WRITE"),
    ];
    let mut access_denied = false;
    let mut last_error = 0u32;
    for (access, label) in attempts {
        let handle = unsafe {
            CreateFileW(
                path_w.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                ptr::null_mut(),
            )
        };
        if handle != INVALID_HANDLE_VALUE && !handle.is_null() {
            return Ok((OwnedHandle(handle), label));
        }
        last_error = unsafe { GetLastError() };
        if last_error == windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED {
            access_denied = true;
        }
    }
    Err(if access_denied {
        Probe::NeedsAdmin
    } else {
        status_for_win_error(last_error, "CreateFileW PhysicalDrive")
    })
}

pub fn collect() -> Probe<StorageReport> {
    match collect_inner() {
        Ok(mut report) => {
            if report
                .disks
                .iter()
                .any(|disk| disk.skipped_reason.is_none())
            {
                report.speed = Some(storage_speed::benchmark());
            }
            Probe::Ok(report)
        }
        Err(err) => from_wmi(err),
    }
}

fn collect_inner() -> Result<StorageReport, wmi::WMIError> {
    let con = wmi_util::connect("ROOT\\Microsoft\\Windows\\Storage")?;
    let rows: Vec<Value> = wmi_util::query(
        &con,
        "SELECT DeviceId, FriendlyName, SerialNumber, MediaType, BusType, Size, HealthStatus, OperationalStatus FROM MSFT_PhysicalDisk",
    )?;
    let mut disks = Vec::new();
    for row in &rows {
        let index = text(row, "DeviceId").and_then(|s| s.trim().parse::<u32>().ok());
        let bus_code = u64_of(row, "BusType");
        let media_code = u64_of(row, "MediaType");
        let mut disk = DiskProbe {
            index,
            friendly_name: text(row, "FriendlyName"),
            serial_number: text(row, "SerialNumber"),
            bus_type_code: bus_code,
            bus_type: bus_code.map(bus_type_label),
            media_type_code: media_code,
            media_type: media_code.map(|c| media_type_label(c).to_string()),
            size_bytes: u64_of(row, "Size"),
            wmi_health_status: row.get("HealthStatus").cloned(),
            wmi_operational_status: row.get("OperationalStatus").cloned(),
            skipped_reason: None,
            open_access_used: None,
            health: None,
        };
        if bus_code == Some(7) {
            disk.skipped_reason = Some("BusType USB (7) — bỏ qua theo đặc tả".to_string());
            disks.push(disk);
            continue;
        }
        let Some(idx) = index else {
            disk.health = Some(Probe::unsupported(
                "DeviceId không phải số PhysicalDrive hợp lệ",
            ));
            disks.push(disk);
            continue;
        };
        match bus_code {
            Some(17) => match open_device(idx) {
                Ok((handle, access_label)) => {
                    disk.open_access_used = Some(access_label.to_string());
                    disk.health = Some(match nvme::query_health(handle.raw()) {
                        Probe::Ok(data) => Probe::Ok(StorageHealth::Nvme(data)),
                        Probe::Unsupported(msg) => Probe::Unsupported(msg),
                        Probe::NeedsAdmin => Probe::NeedsAdmin,
                        Probe::Error(msg) => Probe::Error(msg),
                    });
                }
                Err(err) => disk.health = Some(err),
            },
            Some(11) | Some(3) => match open_device(idx) {
                Ok((handle, access_label)) => {
                    disk.open_access_used = Some(access_label.to_string());
                    disk.health = Some(match sata::query_smart(handle.raw()) {
                        Probe::Ok(data) => Probe::Ok(StorageHealth::SataSmart(data)),
                        Probe::Unsupported(msg) => Probe::Unsupported(msg),
                        Probe::NeedsAdmin => Probe::NeedsAdmin,
                        Probe::Error(msg) => Probe::Error(msg),
                    });
                }
                Err(err) => disk.health = Some(err),
            },
            Some(8) => {
                disk.health = Some(Probe::unsupported(
                    "BusType RAID (8): có thể bị Intel RST/RAID chặn truy vấn; Phase 0 chưa đọc",
                ));
            }
            Some(other) => {
                disk.health = Some(Probe::unsupported(format!(
                    "Chưa có bộ đọc cho bus {}",
                    bus_type_label(other)
                )));
            }
            None => {
                disk.health = Some(Probe::error("WMI không trả BusType"));
            }
        }
        disks.push(disk);
    }
    Ok(StorageReport {
        enumeration_source: "MSFT_PhysicalDisk (root\\Microsoft\\Windows\\Storage)",
        disks,
        speed: None,
    })
}
