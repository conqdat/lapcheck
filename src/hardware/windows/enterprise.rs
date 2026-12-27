use std::collections::BTreeMap;
use std::os::windows::process::CommandExt;
use std::process::Command;

use serde::Serialize;

use super::winutil::{hklm, reg_key_exists, reg_string, reg_subkeys, reg_u32, system_root};
use crate::hardware::probe::Probe;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const ENROLLMENTS_KEY: &str = r"SOFTWARE\Microsoft\Enrollments";

#[derive(Debug, Serialize)]
pub struct EnterpriseInfo {
    pub dsregcmd: DsregStatus,
    pub enrollments: EnrollmentsInfo,
    pub autopilot_cache: Vec<DirectoryProbe>,
    pub absolute_signals: AbsoluteSignals,
}

#[derive(Debug, Serialize)]
pub struct DsregStatus {
    pub available: bool,
    pub exit_code: Option<i32>,
    pub selected_fields: BTreeMap<String, String>,
    pub stderr: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EnrollmentsInfo {
    pub subkey_count: usize,
    pub entries: Vec<EnrollmentEntry>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EnrollmentEntry {
    pub subkey: String,
    pub provider_id: Option<String>,
    pub enrollment_type: Option<u32>,
    pub enrollment_state: Option<u32>,
    pub has_upn: bool,
    pub has_discovery_service_url: bool,
}

#[derive(Debug, Serialize)]
pub struct DirectoryProbe {
    pub path: String,
    pub exists: Option<bool>,
    pub readable: bool,
    pub entries: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AbsoluteSignals {
    pub service_keys_present: Vec<String>,
    pub service_key_errors: Vec<String>,
    pub executable_files_present: Vec<String>,
}

impl EnterpriseInfo {
    /// Chỉ UPN hoặc DiscoveryServiceFullURL thực tế mới là tín hiệu MDM.
    /// ProviderID, EnrollmentType và số subkey thô không đủ để cảnh báo.
    pub fn has_mdm_enrollment(&self) -> bool {
        self.enrollments
            .entries
            .iter()
            .any(|entry| entry.has_upn || entry.has_discovery_service_url)
    }

    pub fn has_dsreg_join(&self) -> bool {
        self.dsregcmd
            .selected_fields
            .iter()
            .filter(|(key, _)| {
                matches!(
                    key.as_str(),
                    "AzureAdJoined" | "EnterpriseJoined" | "DomainJoined"
                )
            })
            .any(|(_, value)| value.eq_ignore_ascii_case("YES"))
    }

    pub fn has_absolute_signal(&self) -> bool {
        !self.absolute_signals.service_keys_present.is_empty()
            || !self.absolute_signals.executable_files_present.is_empty()
    }

    pub fn has_enterprise_lock(&self) -> bool {
        self.has_mdm_enrollment() || self.has_dsreg_join() || self.has_absolute_signal()
    }

    pub fn autopilot_needs_admin(&self) -> bool {
        self.autopilot_cache
            .iter()
            .any(|directory| is_access_denied(directory.error.as_deref()))
    }

    pub fn autopilot_readable(&self) -> bool {
        self.autopilot_cache
            .iter()
            .any(|directory| directory.readable)
    }

    pub fn autopilot_has_other_error(&self) -> bool {
        self.autopilot_cache.iter().any(|directory| {
            directory.error.is_some() && !is_access_denied(directory.error.as_deref())
        })
    }

    pub fn enrollments_need_admin(&self) -> bool {
        is_access_denied(self.enrollments.error.as_deref())
    }
}

fn is_access_denied(error: Option<&str>) -> bool {
    error.is_some_and(|message| {
        let lower = message.to_ascii_lowercase();
        lower.contains("access is denied")
            || lower.contains("access denied")
            || lower.contains("os error 5")
            || lower.contains("windows error 5")
    })
}

pub fn collect() -> Probe<EnterpriseInfo> {
    Probe::Ok(EnterpriseInfo {
        dsregcmd: probe_dsregcmd(),
        enrollments: probe_enrollments(),
        autopilot_cache: probe_autopilot_cache(),
        absolute_signals: probe_absolute(),
    })
}

fn probe_dsregcmd() -> DsregStatus {
    let output = Command::new("dsregcmd.exe")
        .arg("/status")
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let output = match output {
        Ok(o) => o,
        Err(err) => {
            return DsregStatus {
                available: false,
                exit_code: None,
                selected_fields: BTreeMap::new(),
                stderr: Some(err.to_string()),
            };
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let selected = [
        "AzureAdJoined",
        "EnterpriseJoined",
        "DomainJoined",
        "TpmProtected",
        "DeviceAuthStatus",
    ];
    let mut fields = BTreeMap::new();
    for line in stdout.lines() {
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            if selected
                .iter()
                .any(|wanted| wanted.eq_ignore_ascii_case(key))
            {
                fields.insert(key.to_string(), value.trim().to_string());
            }
        }
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    DsregStatus {
        available: true,
        exit_code: output.status.code(),
        selected_fields: fields,
        stderr: if stderr.trim().is_empty() {
            None
        } else {
            Some(stderr.trim().to_string())
        },
    }
}

fn probe_enrollments() -> EnrollmentsInfo {
    let subkeys = match reg_subkeys(hklm(), ENROLLMENTS_KEY) {
        Ok(names) => names,
        Err(code) => {
            return EnrollmentsInfo {
                subkey_count: 0,
                entries: Vec::new(),
                error: Some(format!(
                    "Không đọc được khóa Enrollments (Windows error {code})"
                )),
            };
        }
    };
    let mut entries = Vec::new();
    for subkey in &subkeys {
        let path = format!("{ENROLLMENTS_KEY}\\{subkey}");
        let provider_id = reg_string(hklm(), &path, "ProviderID").ok().flatten();
        let enrollment_type = reg_u32(hklm(), &path, "EnrollmentType").ok().flatten();
        let enrollment_state = reg_u32(hklm(), &path, "EnrollmentState").ok().flatten();
        let has_upn = reg_string(hklm(), &path, "UPN")
            .ok()
            .flatten()
            .is_some_and(|s| !s.is_empty());
        let discovery = reg_string(hklm(), &path, "DiscoveryServiceFullURL")
            .ok()
            .flatten();
        entries.push(EnrollmentEntry {
            subkey: subkey.clone(),
            provider_id,
            enrollment_type,
            enrollment_state,
            has_upn,
            has_discovery_service_url: discovery.is_some_and(|s| !s.is_empty()),
        });
    }
    EnrollmentsInfo {
        subkey_count: subkeys.len(),
        entries,
        error: None,
    }
}

fn probe_autopilot_cache() -> Vec<DirectoryProbe> {
    let root = format!(r"{}\Provisioning\Autopilot", system_root());
    let enrollment_data = format!(r"{root}\EnrollmentData");
    [root, enrollment_data]
        .into_iter()
        .map(probe_directory)
        .collect()
}

fn probe_directory(path: String) -> DirectoryProbe {
    let exists = std::path::Path::new(&path).try_exists().ok();
    match std::fs::read_dir(&path) {
        Ok(reader) => {
            let mut entries: Vec<String> = reader
                .filter_map(|entry| entry.ok())
                .filter_map(|entry| entry.file_name().into_string().ok())
                .take(30)
                .collect();
            entries.sort();
            DirectoryProbe {
                path,
                exists,
                readable: true,
                entries,
                error: None,
            }
        }
        Err(err) => DirectoryProbe {
            path,
            exists,
            readable: false,
            entries: Vec::new(),
            error: Some(err.to_string()),
        },
    }
}

fn probe_absolute() -> AbsoluteSignals {
    let mut service_keys_present = Vec::new();
    let mut service_key_errors = Vec::new();
    for name in ["rpcnet", "rpcnetp"] {
        let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
        match reg_key_exists(hklm(), &key) {
            Ok(true) => service_keys_present.push(key),
            Ok(false) => {}
            Err(code) => service_key_errors.push(format!("{key}: Windows error {code}")),
        }
    }
    let mut executable_files_present = Vec::new();
    for name in ["rpcnet.exe", "rpcnetp.exe"] {
        let path = format!(r"{}\System32\{name}", system_root());
        if std::path::Path::new(&path).is_file() {
            executable_files_present.push(path);
        }
    }
    AbsoluteSignals {
        service_keys_present,
        service_key_errors,
        executable_files_present,
    }
}

#[cfg(test)]
#[path = "enterprise_tests.rs"]
mod tests;
