use crate::i18n::I18n;
use crate::interactive::{
    AvResult, CameraState, InputResult, ManualResults, ScreenResult, Verdict,
};

use super::ScanDisplay;

pub fn format_manual(id: &str, manual: &ManualResults, i18n: &I18n) -> Option<ScanDisplay> {
    match id {
        "screen" => manual
            .screen
            .as_ref()
            .map(|result| format_screen(result, i18n)),
        "input" => manual
            .input
            .as_ref()
            .map(|result| format_input(result, i18n)),
        "av" => manual.av.as_ref().map(|result| format_av(result, i18n)),
        "stress" => manual
            .stress
            .as_ref()
            .map(|result| super::stress::format_stress(result, i18n)),
        "physical" => manual
            .physical
            .as_ref()
            .map(|result| super::physical::format_physical(result, i18n)),
        "ports" => manual
            .ports
            .as_ref()
            .map(|result| super::ports::format_ports(result, i18n)),
        _ => None,
    }
}

fn verdict_parts(verdict: Verdict, i18n: &I18n) -> (&'static str, String) {
    match verdict {
        Verdict::Pass => ("ok", i18n.t("manual.verdict.pass")),
        Verdict::Fail => ("warning", i18n.t("manual.verdict.fail")),
        Verdict::Incomplete => ("na", i18n.t("manual.verdict.incomplete")),
    }
}

fn with_note(mut detail: String, note: &str, i18n: &I18n) -> String {
    if !note.trim().is_empty() {
        detail.push('\n');
        detail.push_str(&i18n.format("scan.manual.note", &[("note", note.trim())]));
    }
    detail
}

fn format_screen(result: &ScreenResult, i18n: &I18n) -> ScanDisplay {
    if let Some(verdict) = result.manual_verdict {
        let (kind, verdict_text) = verdict_parts(verdict, i18n);
        return ScanDisplay {
            status_kind: kind,
            status_text: verdict_text.clone(),
            detail: i18n.format(
                "screen.manual_detail",
                &[
                    ("checked", &result.colors_checked.to_string()),
                    ("verdict", &verdict_text),
                ],
            ),
        };
    }
    if let Some(error) = &result.error {
        return ScanDisplay {
            status_kind: "warning",
            status_text: i18n.t("scan.screen.auto_error"),
            detail: i18n.format("scan.screen.error_detail", &[("message", error)]),
        };
    }
    let passed = result.colors_passed == result.colors_checked;
    ScanDisplay {
        status_kind: if passed { "ok" } else { "warning" },
        status_text: i18n.t(if passed {
            "scan.screen.auto_pass"
        } else {
            "scan.screen.auto_fail"
        }),
        detail: i18n.format(
            "scan.screen.auto_detail",
            &[
                ("passed", &result.colors_passed.to_string()),
                ("checked", &result.colors_checked.to_string()),
                ("mismatch", &result.mismatch_pixels.to_string()),
                ("dir", &result.screenshot_dir),
            ],
        ),
    }
}

fn format_input(result: &InputResult, i18n: &I18n) -> ScanDisplay {
    if result.auto {
        let passed = result.auto_error.is_none()
            && result.tested == result.total
            && result.warnings.is_empty()
            && result.missing.is_empty();
        let screenshot = if result.screenshot.is_empty() {
            i18n.t("scan.input.auto_no_shot")
        } else {
            result.screenshot.clone()
        };
        let mut detail = i18n.format(
            "scan.input.auto_detail",
            &[
                ("tested", &result.tested.to_string()),
                ("total", &result.total.to_string()),
                ("warnings", &result.warnings.len().to_string()),
                ("missing", &result.missing.len().to_string()),
                ("screenshot", &screenshot),
            ],
        );
        if let Some(error) = &result.auto_error {
            detail.push('\n');
            detail.push_str(&i18n.format("scan.input.auto_error", &[("message", error)]));
        }
        return ScanDisplay {
            status_kind: if passed { "ok" } else { "warning" },
            status_text: i18n.t(if passed {
                "scan.input.auto_pass"
            } else {
                "scan.input.auto_fail"
            }),
            detail,
        };
    }
    let (kind, verdict) = verdict_parts(result.verdict, i18n);
    let tested = result.tested.to_string();
    let total = result.total.to_string();
    let untested = (result.total.saturating_sub(result.tested)).to_string();
    let warning_count = result.warnings.len().to_string();
    let missing_count = result.missing.len().to_string();
    let mut detail = i18n.format(
        "scan.manual.input",
        &[
            ("tested", &tested),
            ("total", &total),
            ("untested", &untested),
            ("warnings", &warning_count),
            ("missing", &missing_count),
        ],
    );
    if !result.warnings.is_empty() {
        detail.push('\n');
        detail.push_str(&i18n.format(
            "scan.manual.input.warnings",
            &[("names", &result.warnings.join(", "))],
        ));
    }
    if !result.missing.is_empty() {
        detail.push('\n');
        detail.push_str(&i18n.format(
            "scan.manual.input.missing",
            &[("names", &result.missing.join(", "))],
        ));
    }
    if result.touchpad_total > 0 {
        detail.push('\n');
        detail.push_str(&i18n.format(
            "scan.manual.input.touchpad",
            &[
                ("done", &result.touchpad_done.to_string()),
                ("total", &result.touchpad_total.to_string()),
            ],
        ));
    }
    ScanDisplay {
        status_kind: kind,
        status_text: verdict,
        detail: with_note(detail, &result.note, i18n),
    }
}

fn option_text(value: Option<bool>, i18n: &I18n) -> String {
    match value {
        Some(true) => i18n.t("manual.option.yes"),
        Some(false) => i18n.t("manual.option.no"),
        None => i18n.t("manual.option.not_tested"),
    }
}

fn camera_text(camera: CameraState, i18n: &I18n) -> String {
    let key = match camera {
        CameraState::NotTested => "scan.manual.camera.not_tested",
        CameraState::Available => "scan.manual.camera.available",
        CameraState::PrivacyBlocked => "scan.manual.camera.privacy_blocked",
        CameraState::Unavailable => "scan.manual.camera.unavailable",
        CameraState::Rejected => "scan.manual.camera.rejected",
        CameraState::Error => "scan.manual.camera.error",
    };
    i18n.t(key)
}

fn format_av(result: &AvResult, i18n: &I18n) -> ScanDisplay {
    let (kind, verdict) = verdict_parts(result.verdict, i18n);
    let detail = i18n.format(
        "scan.manual.av",
        &[
            ("speaker", &option_text(result.speaker_ok, i18n)),
            ("mic", &option_text(result.mic_ok, i18n)),
            ("camera", &camera_text(result.camera, i18n)),
        ],
    );
    ScanDisplay {
        status_kind: kind,
        status_text: verdict,
        detail: with_note(detail, &result.note, i18n),
    }
}
