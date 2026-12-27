//! Checklist 7 mục ngoại hình/cổng kết nối: chọn Đạt / Có lỗi / Không kiểm.

use crate::controller::Controller;
use crate::phase4::{PHYSICAL_COUNT, PhysicalAnswer, PhysicalResult};
use crate::scan_format::physical::PHYSICAL_KEYS;

pub(crate) struct PhysicalRuntime {
    pub index: usize,
    pub answers: [PhysicalAnswer; PHYSICAL_COUNT],
}

impl Default for PhysicalRuntime {
    fn default() -> Self {
        Self {
            index: 0,
            answers: [PhysicalAnswer::Skip; PHYSICAL_COUNT],
        }
    }
}

impl Controller {
    #[allow(dead_code)]
    pub(crate) fn enter_physical(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        self.physical = Some(PhysicalRuntime::default());
        self.interactive.active = Some("physical");
        app.set_view(6);
        self.refresh();
    }

    pub(crate) fn physical_back(&mut self) {
        if let Some(runtime) = &mut self.physical {
            if runtime.index > 0 {
                runtime.index -= 1;
                self.refresh();
            }
        }
    }

    pub(crate) fn physical_answer(&mut self, value: i32) {
        let answer = match value {
            1 => PhysicalAnswer::Pass,
            2 => PhysicalAnswer::Fail,
            _ => PhysicalAnswer::Skip,
        };
        let Some(runtime) = &mut self.physical else {
            return;
        };
        runtime.answers[runtime.index] = answer;
        if runtime.index + 1 < PHYSICAL_COUNT {
            runtime.index += 1;
            self.refresh();
            return;
        }
        let Some(runtime) = self.physical.take() else {
            return;
        };
        self.interactive.manual.physical = Some(PhysicalResult {
            answers: runtime.answers,
        });
        self.finish_interactive_test();
    }

    pub(crate) fn physical_exit(&mut self) {
        self.physical = None;
        self.cancel_queue();
        self.finish_interactive_test();
    }

    pub(crate) fn refresh_physical_ui(&self, app: &crate::AppWindow) {
        let Some(runtime) = &self.physical else {
            return;
        };
        app.set_physical_title(self.i18n.t("physical.title").into());
        app.set_physical_subtitle(self.i18n.t("physical.subtitle").into());
        app.set_physical_progress_label(
            self.i18n
                .format(
                    "physical.progress",
                    &[
                        ("current", &(runtime.index + 1).to_string()),
                        ("total", &PHYSICAL_COUNT.to_string()),
                    ],
                )
                .into(),
        );
        let key = PHYSICAL_KEYS[runtime.index];
        app.set_physical_question_title(self.i18n.t(&format!("physical.items.{key}")).into());
        app.set_physical_question_hint(self.i18n.t(&format!("physical.hints.{key}")).into());
        app.set_physical_pass_label(self.i18n.t("physical.pass").into());
        app.set_physical_fail_label(self.i18n.t("physical.fail").into());
        app.set_physical_skip_label(self.i18n.t("physical.skip").into());
        app.set_physical_back_label(self.i18n.t("physical.back").into());
        app.set_physical_exit_label(self.i18n.t("physical.exit").into());
        app.set_physical_question_index(runtime.index as i32);
    }
}
