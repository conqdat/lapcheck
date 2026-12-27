use super::*;

fn enterprise_with(entries: Vec<EnrollmentEntry>) -> EnterpriseInfo {
    EnterpriseInfo {
        dsregcmd: DsregStatus {
            available: true,
            exit_code: Some(0),
            selected_fields: BTreeMap::new(),
            stderr: None,
        },
        enrollments: EnrollmentsInfo {
            subkey_count: entries.len(),
            entries,
            error: None,
        },
        autopilot_cache: Vec::new(),
        absolute_signals: AbsoluteSignals {
            service_keys_present: Vec::new(),
            service_key_errors: Vec::new(),
            executable_files_present: Vec::new(),
        },
    }
}

fn entry(provider: Option<&str>, upn: bool, discovery: bool) -> EnrollmentEntry {
    EnrollmentEntry {
        subkey: "test".into(),
        provider_id: provider.map(str::to_owned),
        enrollment_type: Some(1),
        enrollment_state: Some(1),
        has_upn: upn,
        has_discovery_service_url: discovery,
    }
}

#[test]
fn mdm_warning_requires_upn_or_discovery_url() {
    let provider_only = enterprise_with(vec![entry(Some("Provider"), false, false)]);
    assert!(!provider_only.has_mdm_enrollment());
    assert!(!provider_only.has_enterprise_lock());
    assert!(enterprise_with(vec![entry(None, true, false)]).has_mdm_enrollment());
    assert!(enterprise_with(vec![entry(None, false, true)]).has_mdm_enrollment());
}

#[test]
fn autopilot_access_denied_is_needs_admin_not_generic_error() {
    let mut info = enterprise_with(Vec::new());
    info.autopilot_cache.push(DirectoryProbe {
        path: "test".into(),
        exists: None,
        readable: false,
        entries: Vec::new(),
        error: Some("Access is denied. (os error 5)".into()),
    });
    assert!(info.autopilot_needs_admin());
    assert!(!info.autopilot_has_other_error());
}
