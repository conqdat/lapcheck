use crate::i18n::I18n;
use crate::scoring::Status;

use super::model::{ReportBundle, redact_serial, serial_display, status_text};

pub fn score_text(bundle: &ReportBundle, i18n: &I18n) -> String {
    match bundle.grade.score {
        Some(score) => i18n.format("report.score.value", &[("score", &format!("{score:.1}"))]),
        None => i18n.t("report.score.insufficient"),
    }
}

pub fn worst_text(bundle: &ReportBundle, i18n: &I18n) -> String {
    bundle
        .grade
        .worst
        .map(|status| status_text(status, i18n))
        .unwrap_or_else(|| i18n.t("report.worst.none"))
}

pub fn coverage_text(bundle: &ReportBundle, i18n: &I18n) -> String {
    i18n.format(
        "report.coverage",
        &[
            ("covered", &bundle.grade.covered_count.to_string()),
            ("total", &bundle.grade.total_count.to_string()),
        ],
    )
}

pub fn summary_compact(bundle: &ReportBundle, i18n: &I18n, masked: bool) -> String {
    let mut lines = Vec::new();
    lines.push(i18n.format(
        "report.copy.header",
        &[
            ("score", &score_text(bundle, i18n)),
            ("worst", &worst_text(bundle, i18n)),
            ("coverage", &coverage_text(bundle, i18n)),
        ],
    ));
    lines.push(i18n.format(
        "report.copy.identity",
        &[
            ("device", &bundle.meta.model),
            ("os", &bundle.meta.os),
            (
                "serial",
                &serial_display(bundle.meta.serial.as_deref(), masked),
            ),
        ],
    ));
    for module in &bundle.modules {
        let status = status_text(module.assessment.status, i18n);
        if module.assessment.status == Status::Skipped {
            lines.push(i18n.format(
                "report.copy.skipped_item",
                &[("status", &status), ("title", &module.title)],
            ));
        } else {
            lines.push(i18n.format(
                "report.copy.item",
                &[
                    ("status", &status),
                    ("title", &module.title),
                    ("short", &module.short),
                ],
            ));
        }
    }
    let missing: Vec<String> = bundle
        .unchecked_modules()
        .into_iter()
        .map(|module| module.title.clone())
        .collect();
    if !missing.is_empty() {
        lines.push(i18n.format("report.copy.missing", &[("names", &missing.join(", "))]));
    }
    if !bundle.next_steps.is_empty() {
        lines.push(i18n.t("report.copy.next"));
        for (index, step) in bundle.next_steps.iter().enumerate() {
            lines.push(format!("{}. {}", index + 1, step));
        }
    }
    redact_serial(&lines.join("\n"), bundle.meta.serial.as_deref(), masked)
}

pub fn full_text(bundle: &ReportBundle, i18n: &I18n, masked: bool) -> String {
    let mut lines = Vec::new();
    lines.push(i18n.t("report.text.title"));
    lines.push(i18n.format("report.text.generated", &[("time", &bundle.generated_at)]));
    lines.push(String::new());
    lines.push(i18n.format("report.text.device", &[("device", &bundle.meta.model)]));
    lines.push(i18n.format("report.text.os", &[("os", &bundle.meta.os)]));
    lines.push(i18n.format(
        "report.text.serial",
        &[(
            "serial",
            &serial_display(bundle.meta.serial.as_deref(), masked),
        )],
    ));
    if masked {
        lines.push(i18n.t("report.text.mask_note"));
    }
    lines.push(String::new());
    lines.push(i18n.format("report.text.score", &[("score", &score_text(bundle, i18n))]));
    lines.push(i18n.format("report.text.worst", &[("worst", &worst_text(bundle, i18n))]));
    lines.push(i18n.format(
        "report.text.coverage",
        &[("coverage", &coverage_text(bundle, i18n))],
    ));
    lines.push(i18n.format(
        "report.text.scored",
        &[
            ("scored", &bundle.grade.scored_count.to_string()),
            ("total", &bundle.grade.total_count.to_string()),
        ],
    ));
    if bundle.has_critical() {
        lines.push(i18n.t("report.text.critical_note"));
    }
    lines.push(String::new());
    lines.push(i18n.t("report.text.modules"));
    for module in &bundle.modules {
        let status = status_text(module.assessment.status, i18n);
        lines.push(format!(
            "[{}] {} — {}",
            status, module.title, module.weight_note
        ));
        if !module.short.is_empty() {
            lines.push(format!(
                "  {}: {}",
                i18n.t("report.text.indicators"),
                module.short
            ));
        }
        if !module.detail.trim().is_empty() {
            lines.push(format!("  {}:", i18n.t("report.text.detail")));
            for detail_line in module.detail.lines().filter(|line| !line.trim().is_empty()) {
                lines.push(format!("    {detail_line}"));
            }
        }
        if !module.todo.is_empty() {
            lines.push(format!("  {}: {}", i18n.t("report.text.todo"), module.todo));
        }
        lines.push(String::new());
    }
    lines.push(i18n.t("report.text.unchecked"));
    let unchecked = bundle.unchecked_modules();
    if unchecked.is_empty() {
        lines.push(i18n.t("report.text.unchecked_none"));
    } else {
        for module in unchecked {
            lines.push(format!(
                "- {} — {}",
                module.title,
                status_text(module.assessment.status, i18n)
            ));
        }
    }
    lines.push(String::new());
    lines.push(i18n.t("report.text.next"));
    for (index, step) in bundle.next_steps.iter().enumerate() {
        lines.push(format!("{}. {}", index + 1, step));
    }
    lines.push(String::new());
    lines.push(i18n.t("report.text.footnote"));
    lines.push(i18n.t("report.text.tool_note"));
    redact_serial(&lines.join("\n"), bundle.meta.serial.as_deref(), masked)
}
