//! Tự kiểm tra bàn phím bằng phím giả lập đi qua hook thật.

use std::time::{Duration, Instant};

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::AppWindow;
use crate::KeyItem;
use crate::controller::Controller;
use crate::hardware::windows::keyboard_hook::{self, KeyboardHook, send_synthetic_key};
use crate::interactive::{InputResult, Verdict};
use crate::interactive_input::InputRuntime;
use crate::screen_selfcheck::{output_dir, save_png};

/// Winit đăng ký Raw Input bàn phím; khi cửa sổ của chính app đang foreground,
/// Windows bỏ qua WH_KEYBOARD_LL của cùng process. Tạm tắt Raw Input keyboard
/// trong lúc đo để hook nhận được phím thật/phím giả lập, rồi bật lại sau.
fn set_winit_raw_keyboard(enabled: bool) {
    let _ = slint::winit_030::invoke_from_active_event_loop(move |event_loop| {
        event_loop.listen_device_events(if enabled {
            slint::winit_030::winit::event_loop::DeviceEvents::WhenFocused
        } else {
            slint::winit_030::winit::event_loop::DeviceEvents::Never
        });
    });
}

impl Controller {
    pub(crate) fn enter_input(&mut self) {
        self.start_input_mode(true);
    }

    #[allow(dead_code)]
    pub(crate) fn enter_input_manual(&mut self) {
        self.start_input_mode(false);
    }

    fn start_input_mode(&mut self, automatic: bool) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        set_winit_raw_keyboard(false);
        let mut runtime = InputRuntime::default();
        match KeyboardHook::start() {
            Ok(hook) => {
                runtime.hook = Some(hook);
                keyboard_hook::set_auto_mode(automatic);
                runtime.auto_active = automatic;
                if automatic {
                    runtime.auto_last_send = Instant::now();
                    runtime.auto_started = Instant::now();
                }
            }
            Err(error) => runtime.start_error = Some(error),
        }
        self.interactive.input = Some(runtime);
        self.interactive.active = Some("input");
        app.set_view(3);
        self.refresh();
    }

    pub(crate) fn input_exit(&mut self) {
        if let Some(mut runtime) = self.interactive.input.take() {
            keyboard_hook::set_auto_mode(false);
            runtime.stop_hook();
        }
        set_winit_raw_keyboard(true);
        self.interactive.active = None;
        self.cancel_queue();
        if let Some(app) = self.app.upgrade() {
            app.set_view(1);
        }
        self.refresh();
    }

    /// Timer 30 ms: gửi lần lượt từng phím giả lập, đọc hook và tự kết thúc.
    pub fn poll_interactive(&mut self) {
        let mut exit = false;
        let mut finished = false;
        let mut changed = false;
        {
            let Some(runtime) = self.interactive.input.as_mut() else {
                return;
            };
            let events = runtime
                .hook
                .as_ref()
                .map(|hook| {
                    let mut events = Vec::new();
                    while let Some(event) = hook.try_recv() {
                        events.push(event);
                    }
                    events
                })
                .unwrap_or_default();
            for event in events {
                changed |= runtime.handle_event(event);
            }
            if runtime
                .esc_down_since
                .is_some_and(|started| started.elapsed() >= Duration::from_secs(2))
            {
                exit = true;
            }
            if runtime.start_error.is_some() {
                finished = true;
            } else if !exit && runtime.auto_active {
                let total = runtime.visible_keys().count();
                let now = Instant::now();
                if runtime.auto_index < total
                    && now.duration_since(runtime.auto_started) >= Duration::from_millis(350)
                    && now.duration_since(runtime.auto_last_send) >= Duration::from_millis(35)
                {
                    let next_key = runtime
                        .visible_keys()
                        .nth(runtime.auto_index)
                        .map(|key| (key.code, key.extended));
                    if let Some((code, extended)) = next_key {
                        if send_synthetic_key(code, extended) {
                            runtime.auto_index += 1;
                        } else {
                            runtime.auto_failed += 1;
                            runtime.auto_index += 1;
                        }
                        runtime.auto_last_send = now;
                        changed = true;
                    }
                }
                if runtime.auto_index >= total {
                    let (tested, _, _, _) = runtime.counts();
                    if tested >= total
                        || now.duration_since(runtime.auto_last_send) >= Duration::from_millis(1200)
                    {
                        finished = true;
                    }
                }
            }
        }
        if exit {
            self.input_exit();
            return;
        }
        if changed {
            self.refresh();
        }
        if finished {
            let automatic = self
                .interactive
                .input
                .as_ref()
                .is_some_and(|runtime| runtime.auto_active);
            if automatic {
                self.finish_input_auto();
            } else {
                self.input_save_manual();
            }
        }
    }

    pub(crate) fn input_save_manual(&mut self) {
        let Some(mut runtime) = self.interactive.input.take() else {
            return;
        };
        keyboard_hook::set_auto_mode(false);
        runtime.stop_hook();
        set_winit_raw_keyboard(true);
        let (tested, total, warnings_count, missing_count) = runtime.counts();
        let verdict = if warnings_count > 0 || missing_count > 0 {
            Verdict::Fail
        } else if tested == total {
            Verdict::Pass
        } else {
            Verdict::Incomplete
        };
        self.interactive.manual.input = Some(InputResult {
            verdict,
            tested,
            total,
            warnings: runtime
                .warnings
                .iter()
                .map(|name| name.to_string())
                .collect(),
            missing: runtime
                .missing
                .iter()
                .map(|name| name.to_string())
                .collect(),
            touchpad_done: 0,
            touchpad_total: 0,
            note: String::new(),
            auto: false,
            screenshot: String::new(),
            auto_error: runtime.start_error.clone(),
        });
        self.finish_interactive_test();
    }

    fn finish_input_auto(&mut self) {
        if self.interactive.input.is_none() {
            return;
        }
        self.refresh();
        let mut auto_error = self
            .interactive
            .input
            .as_ref()
            .and_then(|runtime| runtime.start_error.clone());
        let mut screenshot = String::new();
        if auto_error.is_none() {
            match output_dir() {
                Ok(dir) => {
                    if let Some(app) = self.app.upgrade() {
                        match app.window().take_snapshot() {
                            Ok(buffer) => match save_png(&buffer, "07-keyboard-auto.png", &dir) {
                                Ok(path) => screenshot = path,
                                Err(error) => auto_error = Some(error),
                            },
                            Err(error) => auto_error = Some(format!("snapshot failed: {error}")),
                        }
                    } else {
                        auto_error = Some("AppWindow is not available".into());
                    }
                }
                Err(error) => auto_error = Some(error),
            }
        }
        let Some(mut runtime) = self.interactive.input.take() else {
            return;
        };
        keyboard_hook::set_auto_mode(false);
        runtime.stop_hook();
        set_winit_raw_keyboard(true);
        let (tested, total, warnings_count, missing_count) = runtime.counts();
        let warnings: Vec<String> = runtime
            .warnings
            .iter()
            .map(|name| name.to_string())
            .collect();
        let missing: Vec<String> = runtime
            .missing
            .iter()
            .map(|name| name.to_string())
            .collect();
        if runtime.auto_failed > 0 {
            auto_error = Some(format!(
                "{} simulated key(s) were rejected by SendInput",
                runtime.auto_failed
            ));
        }
        let verdict = if runtime.auto_failed > 0 || warnings_count > 0 || missing_count > 0 {
            Verdict::Fail
        } else if tested == total && auto_error.is_none() {
            Verdict::Pass
        } else {
            Verdict::Incomplete
        };
        self.interactive.manual.input = Some(InputResult {
            verdict,
            tested,
            total,
            warnings,
            missing,
            touchpad_done: 0,
            touchpad_total: 0,
            note: String::new(),
            auto: true,
            screenshot,
            auto_error,
        });
        self.finish_interactive_test();
    }

    pub(crate) fn refresh_input_ui(&self, app: &AppWindow) {
        let Some(runtime) = &self.interactive.input else {
            return;
        };
        app.set_input_title(self.i18n.t("input.title").into());
        let subtitle = if runtime.auto_active {
            "input.subtitle"
        } else {
            "input.subtitle.manual"
        };
        let hint = if runtime.auto_active {
            "input.hint"
        } else {
            "input.hint.manual"
        };
        app.set_input_subtitle(self.i18n.t(subtitle).into());
        app.set_input_hint(self.i18n.t(hint).into());
        app.set_input_exit_label(self.i18n.t("input.exit").into());
        app.set_input_manual(!runtime.auto_active);
        app.set_input_save_label(self.i18n.t("input.finish").into());
        let (tested, total, warnings, missing) = runtime.counts();
        app.set_input_progress_summary(
            self.i18n
                .format(
                    "input.progress",
                    &[
                        ("tested", &tested.to_string()),
                        ("total", &total.to_string()),
                        ("warnings", &warnings.to_string()),
                        ("missing", &missing.to_string()),
                    ],
                )
                .into(),
        );
        let last_key = if let Some(error) = &runtime.start_error {
            self.i18n.format("input.hook_error", &[("message", error)])
        } else if let Some(label) = runtime.last_key {
            self.i18n.format("input.last", &[("key", label)])
        } else {
            self.i18n.t("input.last.none")
        };
        app.set_input_last_key(last_key.into());
        let rows: Vec<ModelRc<KeyItem>> = runtime
            .rows()
            .into_iter()
            .map(|row| ModelRc::new(VecModel::from(row)) as ModelRc<KeyItem>)
            .collect();
        app.set_input_rows(ModelRc::new(VecModel::from(rows)));
    }
}
