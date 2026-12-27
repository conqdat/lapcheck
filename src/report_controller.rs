//! Nối kết quả Phase 1–4 với màn hình báo cáo, clipboard và hộp thoại lưu file.

use slint::{ModelRc, VecModel};

use crate::controller::Controller;
use crate::i18n::Language;
use crate::report::model::{ReportBundle, redact_serial, serial_display, status_text};
use crate::scoring::ScoringConfig;
use crate::scoring::evaluate::evaluate;
use crate::{AppWindow, ReportItem};

pub(crate) struct ReportRuntime {
    pub bundle: ReportBundle,
    pub mask_serial: bool,
    pub language: Language,
    pub feedback: String,
}

impl Controller {
    pub fn current_report(&self) -> Option<ReportBundle> {
        self.report.as_ref().map(|runtime| runtime.bundle.clone())
    }

    pub(crate) fn build_report_bundle(&self) -> ReportBundle {
        let now = chrono::Local::now().format("%d/%m/%Y %H:%M").to_string();
        evaluate(
            self.scan.as_ref(),
            &self.interactive.manual,
            &ScoringConfig::embedded(),
            &self.i18n,
            now.clone(),
            now,
        )
    }

    pub(crate) fn sync_report_language(&mut self) {
        let needs_rebuild = self
            .report
            .as_ref()
            .is_some_and(|runtime| runtime.language != self.state.language);
        if needs_rebuild {
            let bundle = self.build_report_bundle();
            if let Some(runtime) = &mut self.report {
                runtime.bundle = bundle;
                runtime.language = self.state.language;
                runtime.feedback.clear();
            }
        }
    }

    pub(crate) fn show_report(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let mask_serial = self
            .report
            .as_ref()
            .map_or(true, |runtime| runtime.mask_serial);
        let bundle = self.build_report_bundle();
        self.report = Some(ReportRuntime {
            bundle,
            mask_serial,
            language: self.state.language,
            feedback: String::new(),
        });
        app.set_view(7);
        self.refresh();
    }

    pub(crate) fn refresh_report_ui(&self, app: &AppWindow) {
        let i18n = &self.i18n;
        let report_available = self.scan.as_ref().is_some_and(|scan| !scan.running)
            && self.interactive.active.is_none();
        app.set_report_available(report_available);
        app.set_report_open_label(i18n.t("report.open").into());
        let Some(runtime) = &self.report else {
            return;
        };
        let bundle = &runtime.bundle;
        let has_score = bundle.grade.score.is_some();
        app.set_report_title(i18n.t("report.title").into());
        app.set_report_subtitle(i18n.t("report.subtitle").into());
        app.set_report_score_label(i18n.t("report.png.score_label").into());
        app.set_report_has_score(has_score);
        app.set_report_score_text(
            match bundle.grade.score {
                Some(score) => format!("{score:.1}"),
                None => i18n.t("report.score.insufficient"),
            }
            .into(),
        );
        app.set_report_score_unit("/10".into());
        app.set_report_worst_label(i18n.t("report.png.worst_label").into());
        app.set_report_worst_text(
            bundle
                .grade
                .worst
                .map(|status| status_text(status, i18n))
                .unwrap_or_else(|| "—".into())
                .into(),
        );
        app.set_report_worst_kind(
            bundle
                .grade
                .worst
                .map_or("none", |status| status.kind())
                .into(),
        );
        app.set_report_coverage_text(
            i18n.format(
                "report.coverage",
                &[
                    ("covered", &bundle.grade.covered_count.to_string()),
                    ("total", &bundle.grade.total_count.to_string()),
                ],
            )
            .into(),
        );
        app.set_report_coverage_percent(if bundle.grade.total_count == 0 {
            0
        } else {
            (bundle.grade.covered_count * 100 / bundle.grade.total_count) as i32
        });
        app.set_report_scored_text(
            i18n.format(
                "report.png.scored_line",
                &[
                    ("scored", &bundle.grade.scored_count.to_string()),
                    ("total", &bundle.grade.total_count.to_string()),
                ],
            )
            .into(),
        );
        app.set_report_critical(bundle.has_critical());
        app.set_report_insufficient(!has_score);
        let note = if bundle.has_critical() {
            i18n.t("report.png.critical_cap")
        } else if !has_score {
            i18n.format(
                "report.png.insufficient_hint",
                &[(
                    "minimum",
                    &ScoringConfig::embedded().min_scored_modules.to_string(),
                )],
            )
        } else if bundle.needs_admin() {
            i18n.t("report.png.unscored_hint")
        } else {
            i18n.t("report.png.formula")
        };
        app.set_report_score_note(note.into());
        app.set_report_serial_label(i18n.t("report.png.serial_label").into());
        app.set_report_serial_text(
            serial_display(bundle.meta.serial.as_deref(), runtime.mask_serial).into(),
        );
        app.set_report_mask_on(runtime.mask_serial);
        app.set_report_mask_label(
            i18n.t(if runtime.mask_serial {
                "report.mask.on"
            } else {
                "report.mask.off"
            })
            .into(),
        );
        app.set_report_copy_label(i18n.t("report.copy.button").into());
        app.set_report_png_label(i18n.t("report.export.png").into());
        app.set_report_txt_label(i18n.t("report.export.txt").into());
        app.set_report_back_label(i18n.t("report.back_results").into());
        app.set_report_av_label(i18n.t("report.check_av").into());
        app.set_report_modules_label(i18n.t("report.png.modules_label").into());
        app.set_report_modules_hint(i18n.t("report.png.modules_hint").into());
        app.set_report_unchecked_label(i18n.t("report.png.unchecked_label").into());
        app.set_report_next_label(i18n.t("report.png.next_label").into());
        let mut left = Vec::new();
        let mut right = Vec::new();
        for (index, module) in bundle.modules.iter().enumerate() {
            let item = ReportItem {
                id: module.assessment.id.into(),
                title: module.title.clone().into(),
                status_text: status_text(module.assessment.status, i18n).into(),
                status_kind: module.assessment.status.kind().into(),
                short: redact_serial(
                    &module.short,
                    bundle.meta.serial.as_deref(),
                    runtime.mask_serial,
                )
                .into(),
            };
            if index % 2 == 0 {
                left.push(item);
            } else {
                right.push(item);
            }
        }
        app.set_report_left_items(ModelRc::new(VecModel::from(left)));
        app.set_report_right_items(ModelRc::new(VecModel::from(right)));
        let unchecked = bundle.unchecked_modules();
        let unchecked_text = if unchecked.is_empty() {
            i18n.format(
                "report.png.all_covered",
                &[("total", &bundle.grade.total_count.to_string())],
            )
        } else {
            unchecked
                .iter()
                .map(|module| {
                    format!(
                        "• {} — {}",
                        module.title,
                        status_text(module.assessment.status, i18n)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        app.set_report_unchecked_text(unchecked_text.into());
        let next_text = bundle
            .next_steps
            .iter()
            .enumerate()
            .map(|(index, step)| format!("{}. {}", index + 1, step))
            .collect::<Vec<_>>()
            .join("\n");
        app.set_report_next_text(next_text.into());
        app.set_report_feedback(runtime.feedback.clone().into());
        let av_visible = self.interactive.manual.av.is_none()
            && self.interactive.active.is_none()
            && self.scan.as_ref().is_some_and(|scan| {
                !scan.running && scan.entries.iter().any(|entry| entry.id == "av")
            });
        app.set_report_av_visible(av_visible);
    }
}
