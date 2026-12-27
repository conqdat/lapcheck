use serde::Serialize;
use serde_json::Value;

use super::wmi_util::{self, i64_of, text, u64_of};
use crate::hardware::probe::{Probe, from_wmi};

#[derive(Debug, Serialize)]
pub struct SystemInfo {
    pub computer: ComputerInfo,
    pub bios: BiosInfo,
    pub baseboard: Option<BoardInfo>,
    pub processors: Vec<CpuInfo>,
    pub memory: MemoryInfo,
    pub gpus: Vec<GpuInfo>,
    pub os: OsInfo,
    pub activation: Vec<ActivationInfo>,
    pub activation_error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ComputerInfo {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub total_physical_memory_bytes: Option<u64>,
    pub uuid: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BiosInfo {
    pub manufacturer: Option<String>,
    pub version: Option<String>,
    pub smbios_bios_version: Option<String>,
    pub serial_number: Option<String>,
    pub release_date: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct BoardInfo {
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial_number: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CpuInfo {
    pub name: Option<String>,
    pub cores: Option<u64>,
    pub logical_processors: Option<u64>,
    pub max_clock_mhz: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct MemoryModule {
    pub slot: Option<String>,
    pub bank: Option<String>,
    pub capacity_bytes: Option<u64>,
    pub speed_mts: Option<u64>,
    pub configured_clock_mts: Option<u64>,
    pub manufacturer: Option<String>,
    pub part_number: Option<String>,
    pub smbios_memory_type: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct MemoryInfo {
    pub modules: Vec<MemoryModule>,
    pub reported_slot_count: Option<u64>,
    pub max_capacity_kb: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct GpuInfo {
    pub name: Option<String>,
    pub adapter_ram_bytes: Option<u64>,
    pub driver_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OsInfo {
    pub caption: Option<String>,
    pub version: Option<String>,
    pub build_number: Option<String>,
    pub architecture: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ActivationInfo {
    pub name: Option<String>,
    pub description: Option<String>,
    pub license_status: Option<i64>,
    pub license_status_text: String,
    pub partial_product_key_present: bool,
}

fn first(rows: &[Value]) -> Option<&Value> {
    rows.first()
}

fn license_text(code: Option<i64>) -> String {
    match code {
        Some(0) => "Unlicensed".into(),
        Some(1) => "Licensed".into(),
        Some(2) => "OOB Grace".into(),
        Some(3) => "OOT Grace".into(),
        Some(4) => "Non-Genuine Grace".into(),
        Some(5) => "Notification".into(),
        Some(6) => "Extended Grace".into(),
        Some(other) => format!("Unknown code {other}"),
        None => "N/A".into(),
    }
}

pub fn collect() -> Probe<SystemInfo> {
    match collect_inner() {
        Ok(info) => Probe::Ok(info),
        Err(err) => from_wmi(err),
    }
}

fn collect_inner() -> Result<SystemInfo, wmi::WMIError> {
    let con = wmi_util::connect("ROOT\\CIMV2")?;

    let cs = wmi_util::query(
        &con,
        "SELECT Manufacturer, Model, TotalPhysicalMemory FROM Win32_ComputerSystem",
    )?;
    let cs0 = first(&cs);
    let product_rows = wmi_util::query(&con, "SELECT UUID FROM Win32_ComputerSystemProduct")?;
    let computer = ComputerInfo {
        manufacturer: cs0.and_then(|v| text(v, "Manufacturer")),
        model: cs0.and_then(|v| text(v, "Model")),
        total_physical_memory_bytes: cs0.and_then(|v| u64_of(v, "TotalPhysicalMemory")),
        uuid: first(&product_rows).and_then(|v| text(v, "UUID")),
    };

    let bios_rows = wmi_util::query(
        &con,
        "SELECT Manufacturer, Version, SMBIOSBIOSVersion, SerialNumber, ReleaseDate FROM Win32_BIOS",
    )?;
    let b = first(&bios_rows);
    let bios = BiosInfo {
        manufacturer: b.and_then(|v| text(v, "Manufacturer")),
        version: b.and_then(|v| text(v, "Version")),
        smbios_bios_version: b.and_then(|v| text(v, "SMBIOSBIOSVersion")),
        serial_number: b.and_then(|v| text(v, "SerialNumber")),
        release_date: b.and_then(|v| text(v, "ReleaseDate")),
    };

    let board_rows = wmi_util::query(
        &con,
        "SELECT Manufacturer, Product, SerialNumber FROM Win32_BaseBoard",
    )?;
    let baseboard = first(&board_rows).map(|v| BoardInfo {
        manufacturer: text(v, "Manufacturer"),
        product: text(v, "Product"),
        serial_number: text(v, "SerialNumber"),
    });

    let cpu_rows = wmi_util::query(
        &con,
        "SELECT Name, NumberOfCores, NumberOfLogicalProcessors, MaxClockSpeed FROM Win32_Processor",
    )?;
    let processors = cpu_rows
        .iter()
        .map(|v| CpuInfo {
            name: text(v, "Name"),
            cores: u64_of(v, "NumberOfCores"),
            logical_processors: u64_of(v, "NumberOfLogicalProcessors"),
            max_clock_mhz: u64_of(v, "MaxClockSpeed"),
        })
        .collect();

    let mem_rows = wmi_util::query(
        &con,
        "SELECT DeviceLocator, BankLabel, Capacity, Speed, ConfiguredClockSpeed, Manufacturer, PartNumber, SMBIOSMemoryType FROM Win32_PhysicalMemory",
    )?;
    let modules = mem_rows
        .iter()
        .map(|v| MemoryModule {
            slot: text(v, "DeviceLocator"),
            bank: text(v, "BankLabel"),
            capacity_bytes: u64_of(v, "Capacity"),
            speed_mts: u64_of(v, "Speed"),
            configured_clock_mts: u64_of(v, "ConfiguredClockSpeed"),
            manufacturer: text(v, "Manufacturer"),
            part_number: text(v, "PartNumber"),
            smbios_memory_type: u64_of(v, "SMBIOSMemoryType"),
        })
        .collect();
    let array_rows = wmi_util::query(
        &con,
        "SELECT MemoryDevices, MaxCapacity FROM Win32_PhysicalMemoryArray",
    )?;
    let memory = MemoryInfo {
        modules,
        reported_slot_count: first(&array_rows).and_then(|v| u64_of(v, "MemoryDevices")),
        max_capacity_kb: first(&array_rows).and_then(|v| u64_of(v, "MaxCapacity")),
    };

    let gpu_rows = wmi_util::query(
        &con,
        "SELECT Name, AdapterRAM, DriverVersion FROM Win32_VideoController",
    )?;
    let gpus = gpu_rows
        .iter()
        .map(|v| GpuInfo {
            name: text(v, "Name"),
            adapter_ram_bytes: u64_of(v, "AdapterRAM"),
            driver_version: text(v, "DriverVersion"),
        })
        .collect();

    let os_rows = wmi_util::query(
        &con,
        "SELECT Caption, Version, BuildNumber, OSArchitecture FROM Win32_OperatingSystem",
    )?;
    let o = first(&os_rows);
    let os = OsInfo {
        caption: o.and_then(|v| text(v, "Caption")),
        version: o.and_then(|v| text(v, "Version")),
        build_number: o.and_then(|v| text(v, "BuildNumber")),
        architecture: o.and_then(|v| text(v, "OSArchitecture")),
    };

    let activation_wql = "SELECT Name, Description, LicenseStatus, PartialProductKey FROM SoftwareLicensingProduct \
        WHERE ApplicationId='55c92734-d682-4d71-983e-d6ec3f16059f' AND PartialProductKey IS NOT NULL";
    let (activation, activation_error) = match wmi_util::query(&con, activation_wql) {
        Ok(rows) => {
            let items = rows
                .iter()
                .map(|v| {
                    let code = i64_of(v, "LicenseStatus");
                    ActivationInfo {
                        name: text(v, "Name"),
                        description: text(v, "Description"),
                        license_status: code,
                        license_status_text: license_text(code),
                        partial_product_key_present: text(v, "PartialProductKey")
                            .is_some_and(|s| !s.is_empty()),
                    }
                })
                .collect();
            (items, None)
        }
        Err(err) => (Vec::new(), Some(err.to_string())),
    };

    Ok(SystemInfo {
        computer,
        bios,
        baseboard,
        processors,
        memory,
        gpus,
        os,
        activation,
        activation_error,
    })
}
