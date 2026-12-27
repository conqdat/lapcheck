//! Điều phối các bài test tự động chạy sau auto scan; mục thủ công mở bằng nút nhỏ trong thẻ.

use std::cell::RefCell;
use std::rc::Weak;

use crate::AppWindow;
use crate::controller::Controller;
use crate::interactive::ManualResults;
use crate::interactive_av::AvRuntime;
use crate::interactive_input::InputRuntime;
use crate::screen_auto::ScreenAutoSession;

pub(crate) struct InteractiveRuntime {
    pub manual: ManualResults,
    pub screen: Option<ScreenAutoSession>,
    pub input: Option<InputRuntime>,
    pub av: Option<AvRuntime>,
    pub active: Option<&'static str>,
    pub queue: Vec<&'static str>,
    pub auto_after_scan: bool,
}

impl Default for InteractiveRuntime {
    fn default() -> Self {
        Self {
            manual: ManualResults::default(),
            screen: None,
            input: None,
            av: None,
            active: None,
            queue: Vec::new(),
            auto_after_scan: false,
        }
    }
}

impl Controller {
    fn pending_module(&self, id: &str) -> bool {
        self.scan
            .as_ref()
            .is_some_and(|scan| !scan.running && scan.entries.iter().any(|entry| entry.id == id))
            && !self.interactive.manual.has_result(id)
    }

    fn auto_pending(&self) -> Vec<&'static str> {
        ["screen", "input", "ports", "stress"]
            .into_iter()
            .filter(|id| self.pending_module(id))
            .collect()
    }

    pub(crate) fn start_auto_tests(&mut self) {
        self.interactive.queue = self.auto_pending();
        self.advance_queue();
    }

    /// Gọi sau khi auto scan kết thúc: chạy hết các bài hỗ trợ tự động.
    pub(crate) fn maybe_start_auto_after_scan(&mut self) {
        if self.interactive.auto_after_scan
            && self.interactive.active.is_none()
            && self.scan.as_ref().is_some_and(|scan| !scan.running)
        {
            self.interactive.auto_after_scan = false;
            self.start_auto_tests();
        }
    }

    fn advance_queue(&mut self) {
        while let Some(id) = self.interactive.queue.first().copied() {
            self.interactive.queue.remove(0);
            if self.interactive.manual.has_result(id) {
                continue;
            }
            self.interactive.active = Some(id);
            match id {
                "screen" => self.enter_screen(),
                "input" => self.enter_input(),
                "stress" => self.enter_stress(),
                "ports" => self.enter_ports(),
                _ => {}
            }
            return;
        }
        self.interactive.active = None;
        self.show_report();
    }

    /// Nút nhỏ trong thẻ trắng cho mục thủ công còn lại (AV).
    pub(crate) fn start_manual_item(&mut self, id: slint::SharedString) {
        if self.interactive.active.is_some() || self.is_scan_running() {
            return;
        }
        let id = match id.as_str() {
            "av" => "av",
            _ => return,
        };
        if !self.pending_module(id) {
            return;
        }
        self.interactive.queue.clear();
        self.interactive.auto_after_scan = false;
        match id {
            "av" => self.enter_av(),
            _ => {}
        }
    }

    pub(crate) fn cancel_queue(&mut self) {
        self.interactive.queue.clear();
        self.interactive.auto_after_scan = false;
    }

    pub(crate) fn finish_interactive_test(&mut self) {
        self.interactive.active = None;
        self.advance_queue();
    }

    pub(crate) fn refresh_interactive_ui(&self, app: &AppWindow) {
        self.refresh_screen_auto_ui(app);
        self.refresh_input_ui(app);
        self.refresh_av_ui(app);
    }
}

pub(crate) fn register_mode_callbacks(weak: &Weak<RefCell<Controller>>, app: &AppWindow) {
    let w = weak.clone();
    app.on_manual_action(move |id| {
        crate::controller::update(&w, |controller| controller.start_manual_item(id));
    });
    let w = weak.clone();
    app.on_screen_exit(move || {
        crate::controller::update(&w, |controller| controller.screen_exit());
    });
    let w = weak.clone();
    app.on_screen_next(move || {
        crate::controller::update(&w, |controller| controller.screen_next_manual());
    });
    let w = weak.clone();
    app.on_screen_verdict(move |value| {
        crate::controller::update(&w, |controller| controller.screen_verdict_manual(value));
    });
    let w = weak.clone();
    app.on_input_exit(move || {
        crate::controller::update(&w, |controller| controller.input_exit());
    });
    let w = weak.clone();
    app.on_input_save(move || {
        crate::controller::update(&w, |controller| controller.input_save_manual());
    });
}
