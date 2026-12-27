use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::mpsc::Receiver;
use std::time::Duration;

use slint::{ComponentHandle, ModelRc, TimerMode, VecModel};

use crate::app_state::{AppState, MODULE_COUNT, MODULES};
use crate::i18n::{I18n, Language};
use crate::interactive_av_controller::register_av_callbacks;
use crate::interactive_controller::{InteractiveRuntime, register_mode_callbacks};
use crate::physical_controller::PhysicalRuntime;
use crate::ports_controller::PortsRuntime;
use crate::report_actions::register_report_callbacks;
use crate::report_controller::ReportRuntime;
use crate::scan::ScanEvent;
use crate::scan_view::ScanView;
use crate::stress_controller::StressRuntime;
use crate::ui_text::{apply_static_texts, friendly_time};
use crate::{AppWindow, ModuleItem, Theme};

pub struct Controller {
    pub(crate) app: slint::Weak<AppWindow>,
    pub(crate) state: AppState,
    pub(crate) i18n: I18n,
    pub(crate) scan: Option<ScanView>,
    pub(crate) scan_rx: Option<Receiver<ScanEvent>>,
    pub(crate) scan_timer: slint::Timer,
    pub(crate) interactive: InteractiveRuntime,
    pub(crate) stress: Option<StressRuntime>,
    pub(crate) physical: Option<PhysicalRuntime>,
    pub(crate) ports: Option<PortsRuntime>,
    pub(crate) report: Option<ReportRuntime>,
}

pub fn attach(app: &AppWindow) -> Rc<RefCell<Controller>> {
    let controller = Rc::new(RefCell::new(Controller {
        app: app.as_weak(),
        state: AppState::default(),
        i18n: I18n::new(Language::Vi),
        scan: None,
        scan_rx: None,
        scan_timer: slint::Timer::default(),
        interactive: InteractiveRuntime::default(),
        stress: None,
        physical: None,
        ports: None,
        report: None,
    }));
    controller.borrow_mut().refresh();

    let weak = Rc::downgrade(&controller);
    {
        let weak = weak.clone();
        app.on_module_toggled(move |id| {
            update(&weak, |controller| {
                controller.state.toggle(id.as_str());
            });
        });
    }
    {
        let weak = weak.clone();
        app.on_preset_selected(move |index| {
            update(&weak, |controller| {
                if let Some(preset) = AppState::preset_from_index(index) {
                    controller.state.select_preset(preset);
                }
            });
        });
    }
    {
        let weak = weak.clone();
        app.on_stress_minutes_changed(move |minutes| {
            update(&weak, |controller| {
                controller.state.set_stress_minutes(minutes);
            });
        });
    }
    {
        let weak = weak.clone();
        app.on_language_changed(move |index| {
            update(&weak, |controller| {
                if let Some(language) = Language::from_index(index) {
                    controller.state.language = language;
                }
            });
        });
    }
    {
        let weak = weak.clone();
        app.on_theme_changed(move |index| {
            update(&weak, |controller| {
                controller.state.set_theme(index);
            });
        });
    }
    {
        let weak = weak.clone();
        app.on_start_scan(move || {
            update(&weak, |controller| {
                controller.start_scan();
            });
        });
    }
    app.on_relaunch_admin(move || {
        // Chỉ nâng quyền khi người dùng bấm nút và xác nhận hộp thoại UAC.
        if crate::admin::relaunch_as_admin().is_ok() {
            std::process::exit(0);
        }
    });
    register_mode_callbacks(&weak, app);
    register_av_callbacks(&weak, app);
    register_report_callbacks(&weak, app);
    {
        let weak = weak.clone();
        app.on_stress_exit(move || {
            update(&weak, |controller| controller.stress_exit());
        });
    }
    {
        let weak = weak.clone();
        app.on_stress_continue(move || {
            update(&weak, |controller| controller.stress_continue());
        });
    }
    {
        let weak = weak.clone();
        app.on_stress_stop(move || {
            update(&weak, |controller| controller.stress_stop());
        });
    }
    {
        let weak = weak.clone();
        app.on_physical_exit(move || {
            update(&weak, |controller| controller.physical_exit());
        });
    }
    {
        let weak = weak.clone();
        app.on_physical_back(move || {
            update(&weak, |controller| controller.physical_back());
        });
    }
    {
        let weak = weak.clone();
        app.on_physical_answer(move |value| {
            update(&weak, |controller| controller.physical_answer(value));
        });
    }
    {
        let timer_weak = Rc::downgrade(&controller);
        controller.borrow().scan_timer.start(
            TimerMode::Repeated,
            Duration::from_millis(30),
            move || {
                if let Some(cell) = timer_weak.upgrade() {
                    if let Ok(mut controller) = cell.try_borrow_mut() {
                        controller.drain_scan_events();
                        controller.poll_interactive();
                        controller.poll_av();
                        controller.poll_screen_auto();
                        controller.poll_stress();
                        controller.poll_ports();
                    }
                }
            },
        );
    }

    controller
}

pub(crate) fn update(weak: &Weak<RefCell<Controller>>, change: impl FnOnce(&mut Controller)) {
    if let Some(cell) = weak.upgrade() {
        let mut controller = cell.borrow_mut();
        change(&mut controller);
        controller.refresh();
    }
}

impl Controller {
    pub fn refresh(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        self.i18n = I18n::new(self.state.language);
        self.sync_report_language();
        app.global::<Theme>().set_dark(self.state.dark);
        apply_static_texts(&app, &self.i18n);
        self.apply_dynamic(&app);
        self.apply_modules(&app);
        self.refresh_scan_ui(&app);
        self.refresh_interactive_ui(&app);
        self.refresh_stress_ui(&app);
        self.refresh_physical_ui(&app);
        self.refresh_report_ui(&app);
    }

    fn apply_dynamic(&self, app: &AppWindow) {
        let total = self.state.total_seconds();
        let selected_count = self.state.selected_count();
        let active_preset = self.state.active_preset();

        app.set_language(self.state.language.code().into());
        app.set_total_seconds(total as i32);
        app.set_stress_minutes(self.state.stress_minutes as i32);
        app.set_active_preset(active_preset.into());
        app.set_time_value(total.to_string().into());
        app.set_time_unit(self.i18n.seconds_unit(total).into());
        app.set_time_friendly(friendly_time(total, &self.i18n).into());
        app.set_preset_badge(self.i18n.t(&format!("preset.{active_preset}")).into());
        app.set_selected_summary(
            self.i18n
                .format(
                    "summary.selected",
                    &[
                        ("selected", &selected_count.to_string()),
                        ("total", &MODULE_COUNT.to_string()),
                    ],
                )
                .into(),
        );
        let quick_count = MODULES.iter().filter(|module| module.quick).count();
        app.set_quick_meta(
            self.i18n
                .format(
                    "card.meta",
                    &[
                        ("count", &quick_count.to_string()),
                        ("time", &self.i18n.seconds(self.state.quick_seconds())),
                    ],
                )
                .into(),
        );
        app.set_full_meta(
            self.i18n
                .format(
                    "card.meta",
                    &[
                        ("count", &MODULE_COUNT.to_string()),
                        ("time", &self.i18n.seconds(self.state.full_seconds())),
                    ],
                )
                .into(),
        );
    }

    fn apply_modules(&self, app: &AppWindow) {
        let items: Vec<ModuleItem> = MODULES
            .iter()
            .enumerate()
            .map(|(index, module)| {
                let kind = self.i18n.t(module.kind.i18n_key());
                let title = self.i18n.t(&format!("modules.{}.title", module.id));
                let subtitle = self.i18n.t(&format!("modules.{}.subtitle", module.id));
                let time_label = if module.id == "stress" {
                    self.i18n.minutes(self.state.stress_minutes)
                } else {
                    self.i18n.seconds(self.state.effective_seconds(index))
                };
                ModuleItem {
                    id: module.id.into(),
                    title: title.into(),
                    subtitle: subtitle.into(),
                    kind: kind.into(),
                    monogram: module.monogram.into(),
                    time_label: time_label.into(),
                    selected: self.state.is_selected_at(index),
                }
            })
            .collect();
        let left_items: Vec<ModuleItem> = items.iter().step_by(2).cloned().collect();
        let right_items: Vec<ModuleItem> = items.iter().skip(1).step_by(2).cloned().collect();
        app.set_left_modules(ModelRc::new(VecModel::from(left_items)));
        app.set_right_modules(ModelRc::new(VecModel::from(right_items)));
    }
}
