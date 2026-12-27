use crate::i18n::I18n;
use crate::scoring::{Grade, ModuleAssessment, ScoringConfig, Status, grade};

#[derive(Clone, Debug)]
pub struct ReportMeta {
    pub model: String,
    pub os: String,
    pub serial: Option<String>,
    pub checked_at: String,
}

#[derive(Clone, Debug)]
pub struct ModuleView {
    pub assessment: ModuleAssessment,
    pub title: String,
    pub short: String,
    pub detail: String,
    pub todo: String,
    pub weight_note: String,
}

#[derive(Clone, Debug)]
pub struct ReportBundle {
    pub meta: ReportMeta,
    pub modules: Vec<ModuleView>,
    pub grade: Grade,
    pub next_steps: Vec<String>,
    pub generated_at: String,
}

pub fn status_text(status: Status, i18n: &I18n) -> String {
    i18n.t(&format!("report.status.{}", status.kind()))
}

pub fn mask_serial(serial: &str) -> String {
    let trimmed = serial.trim();
    if trimmed.is_empty() {
        return "N/A".to_string();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 4 {
        return "••••".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("••••••{tail}")
}

pub fn serial_display(serial: Option<&str>, masked: bool) -> String {
    match serial.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if masked => mask_serial(value),
        Some(value) => value.to_string(),
        None => "N/A".to_string(),
    }
}

/// Che serial ở mọi chuỗi xuất ra (kể cả dòng chi tiết do scan_format tạo),
/// không chỉ riêng dòng "Serial:" ở đầu báo cáo.
pub fn redact_serial(text: &str, serial: Option<&str>, masked: bool) -> String {
    if !masked {
        return text.to_string();
    }
    let Some(raw) = serial.map(str::trim).filter(|value| !value.is_empty()) else {
        return text.to_string();
    };
    if raw.eq_ignore_ascii_case("n/a")
        || raw.eq_ignore_ascii_case("none")
        || raw.eq_ignore_ascii_case("to be filled by o.e.m.")
    {
        return text.to_string();
    }
    text.replace(raw, &mask_serial(raw))
}

pub fn weight_note(weight: f64, included: bool, i18n: &I18n) -> String {
    if included {
        i18n.format(
            "report.weight.included",
            &[("weight", &format!("{weight:.1}"))],
        )
    } else {
        i18n.t("report.weight.excluded")
    }
}

impl ReportBundle {
    pub fn from_parts(
        meta: ReportMeta,
        modules: Vec<ModuleView>,
        config: &ScoringConfig,
        i18n: &I18n,
        generated_at: String,
    ) -> Self {
        let assessments: Vec<ModuleAssessment> = modules
            .iter()
            .map(|module| module.assessment.clone())
            .collect();
        let grade = grade(&assessments, config);
        let next_steps = build_next_steps(&modules, &grade, config, i18n);
        Self {
            meta,
            modules,
            grade,
            next_steps,
            generated_at,
        }
    }

    pub fn unchecked_modules(&self) -> Vec<&ModuleView> {
        self.modules
            .iter()
            .filter(|module| !module.assessment.covered)
            .collect()
    }

    pub fn has_critical(&self) -> bool {
        self.grade.critical_count > 0
    }

    pub fn needs_admin(&self) -> bool {
        self.modules.iter().any(|module| {
            module.assessment.status == Status::NeedsAdmin
                || module
                    .assessment
                    .indicators
                    .iter()
                    .any(|indicator| indicator.status == Status::NeedsAdmin)
        })
    }
}

fn build_next_steps(
    modules: &[ModuleView],
    grade: &Grade,
    config: &ScoringConfig,
    i18n: &I18n,
) -> Vec<String> {
    let mut steps = Vec::new();
    if grade.critical_count > 0 {
        steps.push(i18n.t("report.todo.critical"));
    }
    if modules.iter().any(|module| {
        module.assessment.status == Status::NeedsAdmin
            || module
                .assessment
                .indicators
                .iter()
                .any(|indicator| indicator.status == Status::NeedsAdmin)
    }) {
        steps.push(i18n.t("report.todo.needs_admin"));
    }
    if grade.score.is_none() {
        steps.push(i18n.format(
            "report.todo.insufficient",
            &[
                ("minimum", &config.min_scored_modules.to_string()),
                ("scored", &grade.scored_count.to_string()),
            ],
        ));
    }
    let missing: Vec<&str> = modules
        .iter()
        .filter(|module| !module.assessment.covered)
        .map(|module| module.title.as_str())
        .collect();
    if !missing.is_empty() {
        steps.push(i18n.format("report.todo.missing", &[("names", &missing.join(", "))]));
    }
    steps.push(i18n.t("report.todo.bios_absolute"));
    steps.push(i18n.t("report.todo.bios_reset"));
    steps
}
