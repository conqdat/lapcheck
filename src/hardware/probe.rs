//! Kết quả từng phép dò, bám sát hợp đồng IPC `Probe<T>` trong PLAN.md.
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", content = "data", rename_all = "snake_case")]
pub enum Probe<T> {
    Ok(T),
    Unsupported(String),
    NeedsAdmin,
    Error(String),
}

impl<T> Probe<T> {
    pub fn unsupported(reason: impl Into<String>) -> Self {
        Self::Unsupported(reason.into())
    }

    pub fn error(reason: impl Into<String>) -> Self {
        Self::Error(reason.into())
    }
}

pub fn from_wmi<T>(err: wmi::WMIError) -> Probe<T> {
    if let wmi::WMIError::HResultError { hres } = err {
        // E_ACCESSDENIED and WBEM_E_ACCESS_DENIED.
        if hres == 0x8007_0005u32 as i32 || hres == 0x8004_1003u32 as i32 {
            return Probe::NeedsAdmin;
        }
        return Probe::Error(format!("WMI HRESULT {hres:#010X}"));
    }
    Probe::Error(format!("WMI: {err}"))
}

pub fn from_wmi_optional<T>(err: wmi::WMIError) -> Probe<T> {
    if let wmi::WMIError::HResultError { hres } = err {
        // WBEM_E_NOT_FOUND, WBEM_E_INVALID_NAMESPACE, WBEM_E_INVALID_CLASS.
        let missing = [0x8004_1002u32, 0x8004_100Eu32, 0x8004_1010u32];
        if missing.contains(&(hres as u32)) {
            return Probe::Unsupported(format!("WMI không có lớp/namespace này ({hres:#010X})"));
        }
    }
    from_wmi(err)
}

pub fn status_for_win_error<T>(error: u32, context: &str) -> Probe<T> {
    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED, ERROR_GEN_FAILURE, ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER,
        ERROR_IO_DEVICE, ERROR_NOT_SUPPORTED,
    };
    match error {
        ERROR_ACCESS_DENIED => Probe::NeedsAdmin,
        ERROR_INVALID_FUNCTION
        | ERROR_NOT_SUPPORTED
        | ERROR_INVALID_PARAMETER
        | ERROR_IO_DEVICE
        | ERROR_GEN_FAILURE => Probe::Unsupported(format!(
            "{context}: Windows error {error} (không hỗ trợ / không có dữ liệu)"
        )),
        _ => Probe::Error(format!("{context}: Windows error {error}")),
    }
}
