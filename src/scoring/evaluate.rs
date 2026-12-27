use crate::app_state::MODULES;
use crate::i18n::I18n;
use crate::interactive::ManualResults;
use crate::report::model::{ModuleView, ReportBundle, ReportMeta, status_text, weight_note};
use crate::scan::AutoScanResult;
use crate::scan_format::{format_manual, format_result};
use crate::scan_view::{EntryState, ScanView};

use super::config::ScoringConfig;
use super::engine::{ModuleAssessment, Status};
use super::score_auto::assess_auto;
use super::score_manual::assess_manual;

pub fn evaluate(
    scan: Option<&ScanView>,
    manual: &ManualResults,
    config: &ScoringConfig,
    i18n: &I18n,
    generated_at: String,
    checked_at: String,
) -> ReportBundle {
    let meta = meta_from_scan(scan, i18n, checked_at);
    let modules = MODULES
        .iter()
        .map(|definition| {
            let id = definition.id;
            let (assessment, detail) =
                match scan.and_then(|view| view.entries.iter().find(|entry| entry.id == id)) {
                    Some(entry) => match &entry.state {
                        EntryState::Done(result) => (
                            assess_auto(id, result, config, i18n),
                            format_result(id, result, i18n).detail,
                        ),
                        EntryState::Unavailable => match assess_manual(id, manual, config, i18n) {
                            Some(assessment) => {
                                let detail = format_manual(id, manual, i18n)
                                    .map(|display| display.detail)
                                    .unwrap_or_default();
                                (assessment, detail)
                            }
                            None => (
                                ModuleAssessment::unchecked(id, Status::Skipped),
                                i18n.t("report.detail.not_finished"),
                            ),
                        },
                        EntryState::Queued | EntryState::Running => (
                            ModuleAssessment::unchecked(id, Status::Skipped),
                            i18n.t("report.detail.not_finished"),
                        ),
                    },
                    None => (
                        ModuleAssessment::unchecked(id, Status::Skipped),
                        i18n.t("report.detail.not_selected"),
                    ),
                };
            let short = if assessment.indicators.is_empty() {
                status_text(assessment.status, i18n)
            } else {
                assessment
                    .indicators
                    .iter()
                    .take(2)
                    .map(|indicator| indicator.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" • ")
            };
            let todo = todo_for(id, &assessment, i18n);
            let weight = config.weight(id);
            let weight_included = weight > 0.0 && assessment.included;
            ModuleView {
                assessment,
                title: i18n.t(&format!("modules.{id}.title")),
                short,
                detail,
                todo,
                weight_note: weight_note(weight, weight_included, i18n),
            }
        })
        .collect::<Vec<_>>();
    ReportBundle::from_parts(meta, modules, config, i18n, generated_at)
}

fn todo_for(id: &str, assessment: &ModuleAssessment, i18n: &I18n) -> String {
    let status = assessment.status;
    let mut parts = Vec::new();
    if matches!(
        status,
        Status::Critical | Status::Warning | Status::Na | Status::NeedsAdmin | Status::Skipped
    ) {
        let key = format!("report.todo.item.{}.{}", status.kind(), id);
        let text = i18n.t(&key);
        if text == key {
            parts.push(i18n.t(&format!("report.todo.item.{}.generic", status.kind())));
        } else {
            parts.push(text);
        }
    }
    if status != Status::NeedsAdmin
        && assessment
            .indicators
            .iter()
            .any(|indicator| indicator.status == Status::NeedsAdmin)
    {
        parts.push(i18n.t("report.todo.item.needs_admin.generic"));
    }
    parts.join(" ")
}

fn meta_from_scan(scan: Option<&ScanView>, i18n: &I18n, checked_at: String) -> ReportMeta {
    let mut meta = ReportMeta {
        model: i18n.t("report.unknown_device"),
        os: i18n.t("report.unknown_os"),
        serial: None,
        checked_at,
    };
    let Some(scan) = scan else {
        return meta;
    };
    for entry in &scan.entries {
        if entry.id != "system" {
            continue;
        }
        if let EntryState::Done(Ok(AutoScanResult::System {
            info: crate::hardware::probe::Probe::Ok(info),
            ..
        })) = &entry.state
        {
            let model = [
                info.computer.manufacturer.as_deref(),
                info.computer.model.as_deref(),
            ]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
            if !model.is_empty() {
                meta.model = model;
            }
            if let Some(caption) = info
                .os
                .caption
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                meta.os = caption.to_string();
            }
            meta.serial = info.bios.serial_number.clone();
        }
    }
    meta
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::hardware::probe::Probe;
    use crate::hardware::windows::system::{BiosInfo, ComputerInfo, OsInfo, SystemInfo};
    use crate::i18n::Language;
    use crate::scan::ScanEvent;

    fn info(serial: &str) -> SystemInfo {
        SystemInfo {
            computer: ComputerInfo {
                manufacturer: Some("LENOVO".into()),
                model: Some("21VR".into()),
                total_physical_memory_bytes: None,
                uuid: None,
            },
            bios: BiosInfo {
                manufacturer: None,
                version: None,
                smbios_bios_version: None,
                serial_number: Some(serial.into()),
                release_date: None,
            },
            baseboard: None,
            processors: Vec::new(),
            memory: crate::hardware::windows::system::MemoryInfo {
                modules: Vec::new(),
                reported_slot_count: None,
                max_capacity_kb: None,
            },
            gpus: Vec::new(),
            os: OsInfo {
                caption: Some("Windows 11 Pro".into()),
                version: None,
                build_number: None,
                architecture: None,
            },
            activation: Vec::new(),
            activation_error: None,
        }
    }

    #[test]
    fn serial_is_masked_and_meta_comes_from_completed_system_scan() {
        let mut scan = ScanView::for_selection(&AppState::default());
        scan.handle_event(ScanEvent::Finished(
            "system",
            Ok(AutoScanResult::System {
                info: Probe::Ok(info("PF4X12345678")),
                enterprise: Probe::NeedsAdmin,
            }),
        ));
        let i18n = I18n::new(Language::Vi);
        let bundle = evaluate(
            Some(&scan),
            &ManualResults::default(),
            &ScoringConfig::embedded(),
            &i18n,
            "25/12/2026 15:00".into(),
            "25/12/2026 15:00".into(),
        );
        assert_eq!(bundle.meta.model, "LENOVO 21VR");
        assert_eq!(bundle.meta.os, "Windows 11 Pro");
        assert_eq!(bundle.meta.serial.as_deref(), Some("PF4X12345678"));
        assert_eq!(
            crate::report::model::serial_display(bundle.meta.serial.as_deref(), true),
            "••••••5678"
        );
        assert!(
            !crate::report::model::serial_display(bundle.meta.serial.as_deref(), true)
                .contains("PF4X")
        );
        assert!(
            !bundle
                .modules
                .iter()
                .find(|m| m.assessment.id == "system")
                .unwrap()
                .assessment
                .covered
        );
    }
}
