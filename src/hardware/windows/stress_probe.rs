//! Đo tải CPU, xung PDH, trạng thái nguồn, RAM trống và nhiệt ACPI.

use std::ptr;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE,
    PDH_HCOUNTER, PDH_HQUERY, PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData,
    PdhGetFormattedCounterValue, PdhOpenQueryW, PdhRemoveCounter,
};
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetSystemTimes;

use crate::hardware::windows::winutil;
use crate::hardware::windows::wmi_util;
use crate::phase4::TempReading;

#[derive(Clone, Copy, Debug)]
pub struct CpuTimes {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

fn ft_u64(value: &FILETIME) -> u64 {
    ((value.dwHighDateTime as u64) << 32) | value.dwLowDateTime as u64
}

pub fn cpu_times() -> Option<CpuTimes> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    (ok != 0).then(|| CpuTimes {
        idle: ft_u64(&idle),
        kernel: ft_u64(&kernel),
        user: ft_u64(&user),
    })
}

pub fn cpu_load_percent(previous: &CpuTimes, current: &CpuTimes) -> Option<f64> {
    let idle = current.idle.checked_sub(previous.idle)?;
    let kernel = current.kernel.checked_sub(previous.kernel)?;
    let user = current.user.checked_sub(previous.user)?;
    let total = kernel.checked_add(user)?;
    if total == 0 {
        return None;
    }
    Some((100.0 * (total.saturating_sub(idle)) as f64 / total as f64).clamp(0.0, 100.0))
}

fn cpu_base_mhz() -> Option<f64> {
    static BASE: OnceLock<Option<f64>> = OnceLock::new();
    *BASE.get_or_init(|| {
        winutil::reg_u32(
            windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "~MHz",
        )
        .ok()
        .flatten()
        .map(f64::from)
        .filter(|mhz| *mhz > 0.0)
    })
}

pub struct PerformanceCounter {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    base_mhz: f64,
}

impl PerformanceCounter {
    pub fn new() -> Option<Self> {
        let base_mhz = cpu_base_mhz()?;
        let path = winutil::to_wide(r"\Processor Information(_Total)\% Processor Performance");
        let mut query: PDH_HQUERY = ptr::null_mut();
        let mut counter: PDH_HCOUNTER = ptr::null_mut();
        unsafe {
            if PdhOpenQueryW(ptr::null(), 0, &mut query) != 0 {
                return None;
            }
            if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 {
                PdhCloseQuery(query);
                return None;
            }
            PdhCollectQueryData(query);
        }
        Some(Self {
            query,
            counter,
            base_mhz,
        })
    }

    /// Trả về (% Processor Performance, xung MHz).
    pub fn sample(&self) -> Option<(f64, f64)> {
        let mut value = PDH_FMT_COUNTERVALUE::default();
        let mut kind = 0u32;
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            if PdhGetFormattedCounterValue(self.counter, PDH_FMT_DOUBLE, &mut kind, &mut value) != 0
            {
                return None;
            }
            if value.CStatus != PDH_CSTATUS_VALID_DATA && value.CStatus != PDH_CSTATUS_NEW_DATA {
                return None;
            }
            let percent = value.Anonymous.doubleValue;
            Some((percent, percent * self.base_mhz / 100.0))
        }
    }
}

impl Drop for PerformanceCounter {
    fn drop(&mut self) {
        unsafe {
            PdhRemoveCounter(self.counter);
            PdhCloseQuery(self.query);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcState {
    Online,
    Offline,
    Unknown,
}

pub fn ac_state() -> AcState {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe {
        if GetSystemPowerStatus(&mut status) == 0 {
            return AcState::Unknown;
        }
    }
    match status.ACLineStatus {
        1 => AcState::Online,
        0 => AcState::Offline,
        _ => AcState::Unknown,
    }
}

pub fn battery_charging() -> Option<bool> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe {
        if GetSystemPowerStatus(&mut status) == 0 || status.BatteryFlag == 255 {
            return None;
        }
    }
    Some(status.BatteryFlag & 8 != 0)
}

pub struct MemoryStatus {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

pub fn memory_status() -> Option<MemoryStatus> {
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0).then_some(MemoryStatus {
        total_bytes: status.ullTotalPhys,
        available_bytes: status.ullAvailPhys,
    })
}

pub fn read_acpi_temperature() -> TempReading {
    let connection = match wmi_util::connect("root\\WMI") {
        Ok(connection) => connection,
        Err(error) => return classify_temperature_error(&error.to_string()),
    };
    let rows = match wmi_util::query(
        &connection,
        "SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature",
    ) {
        Ok(rows) => rows,
        Err(error) => return classify_temperature_error(&error.to_string()),
    };
    let max = rows
        .iter()
        .filter_map(|row| wmi_util::u64_of(row, "CurrentTemperature"))
        .map(|raw| raw as f64 / 10.0 - 273.15)
        .filter(|celsius| celsius.is_finite() && *celsius > -20.0 && *celsius < 150.0)
        .fold(None, |best: Option<f64>, value| {
            Some(best.map_or(value, |b| b.max(value)))
        });
    match max {
        Some(value) => TempReading::Value(value),
        None => TempReading::Unsupported,
    }
}

fn classify_temperature_error(message: &str) -> TempReading {
    let lower = message.to_lowercase();
    if lower.contains("access")
        || lower.contains("denied")
        || lower.contains("80070005")
        || lower.contains("80041003")
    {
        TempReading::NeedsAdmin
    } else {
        TempReading::Error(message.to_string())
    }
}
