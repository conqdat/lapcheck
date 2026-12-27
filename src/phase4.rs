//! Kết quả Stress test và kiểm tra ngoại hình (Phase 4).

#[derive(Clone, Debug, PartialEq)]
pub enum TempReading {
    Value(f64),
    NeedsAdmin,
    Unsupported,
    Error(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StressStopReason {
    Completed,
    UserStopped,
    OverTemperature,
}

#[derive(Clone, Debug)]
pub struct StressSample {
    pub elapsed_secs: u64,
    pub load_percent: Option<f64>,
    pub performance_percent: Option<f64>,
    pub frequency_mhz: Option<f64>,
    pub temp: Option<TempReading>,
    pub max_temp_c: Option<f64>,
    pub ram_checked_bytes: u64,
    pub ram_ok: bool,
    pub ram_error: Option<String>,
    pub on_battery: bool,
}

#[derive(Clone, Debug)]
pub struct StressResult {
    pub error: Option<String>,
    pub requested_secs: u64,
    pub elapsed_secs: u64,
    pub stop_reason: StressStopReason,
    pub average_load_percent: Option<f64>,
    pub average_performance_percent: Option<f64>,
    pub average_frequency_mhz: Option<f64>,
    pub max_temp_c: Option<f64>,
    pub temp: TempReading,
    pub ram_checked_bytes: u64,
    pub ram_ok: bool,
    pub ram_error: Option<String>,
    pub on_battery: bool,
    pub samples: usize,
    pub workers: usize,
}

pub const PHYSICAL_COUNT: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalAnswer {
    Pass,
    Fail,
    Skip,
}

#[derive(Clone, Debug)]
pub struct PhysicalResult {
    pub answers: [PhysicalAnswer; PHYSICAL_COUNT],
}

#[derive(Clone, Debug)]
pub struct PortsResult {
    pub error: Option<String>,
    pub ac_online: Option<bool>,
    pub charging: Option<bool>,
    pub usb_nodes: usize,
    pub usb_root_hubs: usize,
    pub usb_errors: usize,
    pub usb4_host_routers: usize,
    pub ucsi_present: bool,
}

impl PortsResult {
    pub fn from_error(message: String) -> Self {
        Self {
            error: Some(message),
            ac_online: None,
            charging: None,
            usb_nodes: 0,
            usb_root_hubs: 0,
            usb_errors: 0,
            usb4_host_routers: 0,
            ucsi_present: false,
        }
    }
}
