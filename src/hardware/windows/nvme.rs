use std::mem::size_of;
use std::ptr;

use serde::Serialize;
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Storage::Nvme::NVME_HEALTH_INFO_LOG;
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    IOCTL_STORAGE_QUERY_PROPERTY, NVMeDataTypeLogPage, PropertyStandardQuery, ProtocolTypeNvme,
    STORAGE_PROTOCOL_SPECIFIC_DATA, StorageDeviceProtocolSpecificProperty,
};

use crate::hardware::probe::{Probe, status_for_win_error};

const NVME_LOG_PAGE_HEALTH_INFO: u32 = 0x02;
const DESCRIPTOR_SIZE: usize = 48;

#[derive(Debug, Serialize)]
pub struct NvmeHealth {
    pub query: &'static str,
    pub log_page: u32,
    pub critical_warning_byte: u8,
    pub critical_warning_bits: Vec<&'static str>,
    pub temperature_c: Option<f64>,
    pub available_spare_percent: u8,
    pub available_spare_threshold_percent: u8,
    pub percentage_used: u8,
    pub health_percent: f64,
    pub data_units_read: String,
    pub data_units_written: String,
    pub tbw_bytes: String,
    pub tbw_tb_decimal: f64,
    pub host_read_commands: String,
    pub host_write_commands: String,
    pub controller_busy_time_minutes: String,
    pub power_cycles: String,
    pub power_on_hours: String,
    pub unsafe_shutdowns: String,
    pub media_errors: String,
    pub error_info_log_entries: String,
    pub warning_composite_temp_time_minutes: u32,
    pub critical_composite_temp_time_minutes: u32,
    pub temperature_sensor_1_c: Option<f64>,
    pub temperature_sensor_2_c: Option<f64>,
    pub raw_health_log_hex: String,
}

fn le128(bytes: &[u8; 16]) -> u128 {
    u128::from_le_bytes(*bytes)
}

fn critical_bits(byte: u8) -> Vec<&'static str> {
    let names = [
        "available_spare_below_threshold",
        "temperature_above_threshold",
        "reliability_degraded",
        "read_only_mode",
        "volatile_memory_backup_failed",
        "persistent_memory_region_read_only",
    ];
    names
        .iter()
        .enumerate()
        .filter(|(index, _)| byte & (1u8 << index) != 0)
        .map(|(_, name)| *name)
        .collect()
}

pub fn query_health(handle: HANDLE) -> Probe<NvmeHealth> {
    let data_size = size_of::<NVME_HEALTH_INFO_LOG>();
    let protocol_size = size_of::<STORAGE_PROTOCOL_SPECIFIC_DATA>();
    let query_offset = 8usize; // FIELD_OFFSET(STORAGE_PROPERTY_QUERY, AdditionalParameters)
    let data_offset = query_offset + protocol_size;
    let buffer_len = data_offset + data_size;
    let mut buffer = vec![0u8; buffer_len];

    // STORAGE_PROPERTY_QUERY: PropertyId = StorageDeviceProtocolSpecificProperty,
    // QueryType = PropertyStandardQuery.
    buffer[0..4].copy_from_slice(&StorageDeviceProtocolSpecificProperty.to_le_bytes());
    buffer[4..8].copy_from_slice(&PropertyStandardQuery.to_le_bytes());
    // STORAGE_PROTOCOL_SPECIFIC_DATA at AdditionalParameters (offset 8).
    buffer[query_offset..query_offset + 4].copy_from_slice(&ProtocolTypeNvme.to_le_bytes());
    buffer[query_offset + 4..query_offset + 8]
        .copy_from_slice(&(NVMeDataTypeLogPage as u32).to_le_bytes());
    buffer[query_offset + 8..query_offset + 12]
        .copy_from_slice(&NVME_LOG_PAGE_HEALTH_INFO.to_le_bytes());
    buffer[query_offset + 12..query_offset + 16].copy_from_slice(&0u32.to_le_bytes());
    buffer[query_offset + 16..query_offset + 20]
        .copy_from_slice(&(protocol_size as u32).to_le_bytes());
    buffer[query_offset + 20..query_offset + 24].copy_from_slice(&(data_size as u32).to_le_bytes());

    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            buffer.as_ptr() as *const _,
            buffer.len() as u32,
            buffer.as_mut_ptr() as *mut _,
            buffer.len() as u32,
            &mut returned,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        let error = unsafe { windows_sys::Win32::Foundation::GetLastError() };
        return status_for_win_error(error, "IOCTL_STORAGE_QUERY_PROPERTY NVMe log page 0x02");
    }

    let version = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
    let described_size = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]);
    if version as usize != DESCRIPTOR_SIZE || described_size as usize != DESCRIPTOR_SIZE {
        return Probe::error(format!(
            "Descriptor NVMe không như mong đợi: version={version}, size={described_size}, returned={returned}"
        ));
    }
    let out_offset = u32::from_le_bytes([
        buffer[query_offset + 16],
        buffer[query_offset + 17],
        buffer[query_offset + 18],
        buffer[query_offset + 19],
    ]) as usize;
    let out_len = u32::from_le_bytes([
        buffer[query_offset + 20],
        buffer[query_offset + 21],
        buffer[query_offset + 22],
        buffer[query_offset + 23],
    ]) as usize;
    if out_offset < protocol_size || out_len < data_size {
        return Probe::error(format!(
            "ProtocolDataOffset/Length không hợp lệ: offset={out_offset}, length={out_len}"
        ));
    }
    let start = query_offset + out_offset;
    if start + data_size > buffer.len() || start + data_size > returned as usize {
        return Probe::error(format!(
            "Vùng log NVMe vượt buffer: start={start}, data_size={data_size}, returned={returned}"
        ));
    }
    let log =
        unsafe { ptr::read_unaligned(buffer.as_ptr().add(start) as *const NVME_HEALTH_INFO_LOG) };
    let critical_warning = unsafe { log.CriticalWarning.AsUchar };
    let kelvin = u16::from_le_bytes(log.Temperature);
    let data_written = le128(&log.DataUnitWritten);
    let tbw_bytes = data_written.saturating_mul(512_000u128);
    let percent_used = log.PercentageUsed;
    let health_percent = if percent_used >= 100 {
        0.0
    } else {
        (100 - percent_used) as f64
    };
    let raw_slice = &buffer[start..start + data_size.min(512)];

    Probe::Ok(NvmeHealth {
        query: "IOCTL_STORAGE_QUERY_PROPERTY / StorageDeviceProtocolSpecificProperty",
        log_page: NVME_LOG_PAGE_HEALTH_INFO,
        critical_warning_byte: critical_warning,
        critical_warning_bits: critical_bits(critical_warning),
        temperature_c: if kelvin == 0 {
            None
        } else {
            Some(kelvin as f64 - 273.15)
        },
        available_spare_percent: log.AvailableSpare,
        available_spare_threshold_percent: log.AvailableSpareThreshold,
        percentage_used: percent_used,
        health_percent,
        data_units_read: le128(&log.DataUnitRead).to_string(),
        data_units_written: data_written.to_string(),
        tbw_bytes: tbw_bytes.to_string(),
        tbw_tb_decimal: tbw_bytes as f64 / 1_000_000_000_000.0,
        host_read_commands: le128(&log.HostReadCommands).to_string(),
        host_write_commands: le128(&log.HostWrittenCommands).to_string(),
        controller_busy_time_minutes: le128(&log.ControllerBusyTime).to_string(),
        power_cycles: le128(&log.PowerCycle).to_string(),
        power_on_hours: le128(&log.PowerOnHours).to_string(),
        unsafe_shutdowns: le128(&log.UnsafeShutdowns).to_string(),
        media_errors: le128(&log.MediaErrors).to_string(),
        error_info_log_entries: le128(&log.ErrorInfoLogEntryCount).to_string(),
        warning_composite_temp_time_minutes: log.WarningCompositeTemperatureTime,
        critical_composite_temp_time_minutes: log.CriticalCompositeTemperatureTime,
        temperature_sensor_1_c: if log.TemperatureSensor1 == 0 {
            None
        } else {
            Some(log.TemperatureSensor1 as f64 - 273.15)
        },
        temperature_sensor_2_c: if log.TemperatureSensor2 == 0 {
            None
        } else {
            Some(log.TemperatureSensor2 as f64 - 273.15)
        },
        raw_health_log_hex: raw_slice.iter().map(|b| format!("{b:02x}")).collect(),
    })
}
