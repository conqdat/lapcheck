//! Tự chạy bài kiểm tra 6 màu, chụp frame và phân tích.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use slint::{Color, ComponentHandle};

use crate::controller::Controller;
use crate::interactive::ScreenResult;
use crate::screen_selfcheck::{COLORS, ColorMetric, analyze_and_save, output_dir, write_metrics};

const CAPTURE_INTERVAL: Duration = Duration::from_millis(650);

pub(crate) struct ScreenAutoSession {
    pub index: usize,
    pub last_step: Instant,
    pub dir: PathBuf,
    pub metrics: Vec<ColorMetric>,
    pub error: Option<String>,
    pub manual: bool,
    pub seen: usize,
}

impl ScreenAutoSession {
    fn start() -> Self {
        match output_dir() {
            Ok(dir) => Self {
                index: 0,
                last_step: Instant::now(),
                dir,
                metrics: Vec::new(),
                error: None,
                manual: false,
                seen: 0,
            },
            Err(error) => Self {
                index: 0,
                last_step: Instant::now(),
                dir: PathBuf::new(),
                metrics: Vec::new(),
                error: Some(error),
                manual: false,
                seen: 0,
            },
        }
    }

    #[allow(dead_code)]
    fn start_manual() -> Self {
        Self {
            index: 0,
            last_step: Instant::now(),
            dir: PathBuf::new(),
            metrics: Vec::new(),
            error: None,
            manual: true,
            seen: 1,
        }
    }
}

impl Controller {
    pub(crate) fn enter_screen(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        self.interactive.screen = Some(ScreenAutoSession::start());
        self.interactive.active = Some("screen");
        app.window().set_fullscreen(true);
        app.set_view(2);
        self.refresh();
    }

    pub(crate) fn screen_exit(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        self.interactive.screen = None;
        self.interactive.active = None;
        self.cancel_queue();
        app.window().set_fullscreen(false);
        app.set_view(1);
        self.refresh();
    }

    pub fn poll_screen_auto(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        if app.get_view() != 2 {
            return;
        }
        let (index, dir, elapsed) = {
            let Some(session) = &self.interactive.screen else {
                return;
            };
            if session.manual {
                return;
            }
            (
                session.index,
                session.dir.clone(),
                session.last_step.elapsed(),
            )
        };
        if elapsed < CAPTURE_INTERVAL {
            return;
        }
        if let Some(error) = self
            .interactive
            .screen
            .as_ref()
            .and_then(|session| session.error.clone())
        {
            self.finish_screen_auto(Some(error));
            return;
        }
        let (name, red, green, blue) = COLORS[index.min(COLORS.len() - 1)];
        let captured = app
            .window()
            .take_snapshot()
            .map_err(|error| format!("snapshot failed: {error}"))
            .and_then(|buffer| analyze_and_save(&buffer, name, index, (red, green, blue), &dir));
        if let Some(session) = self.interactive.screen.as_mut() {
            match captured {
                Ok(metric) => {
                    session.metrics.push(metric);
                    session.index += 1;
                    session.last_step = Instant::now();
                }
                Err(error) => session.error = Some(error),
            }
        }
        let done = self
            .interactive
            .screen
            .as_ref()
            .is_some_and(|session| session.index >= COLORS.len() || session.error.is_some());
        if done {
            self.finish_screen_auto(None);
        } else {
            self.refresh();
        }
    }

    fn finish_screen_auto(&mut self, error: Option<String>) {
        let Some(session) = self.interactive.screen.take() else {
            return;
        };
        if !session.metrics.is_empty() {
            let _ = write_metrics(&session.dir, &session.metrics);
        }
        let checked = session.metrics.len();
        let passed = session
            .metrics
            .iter()
            .filter(|metric| metric.mismatch_pixels == 0)
            .count();
        let sample_pixels = session
            .metrics
            .iter()
            .map(|metric| metric.sample_pixels)
            .sum();
        let mismatch_pixels = session
            .metrics
            .iter()
            .map(|metric| metric.mismatch_pixels)
            .sum();
        self.interactive.manual.screen = Some(ScreenResult {
            colors_checked: checked,
            colors_passed: passed,
            sample_pixels,
            mismatch_pixels,
            screenshot_dir: session.dir.to_string_lossy().into_owned(),
            error: error.or(session.error),
            manual_verdict: None,
        });
        if let Some(app) = self.app.upgrade() {
            app.window().set_fullscreen(false);
        }
        self.finish_interactive_test();
    }

    pub(crate) fn refresh_screen_auto_ui(&self, app: &crate::AppWindow) {
        let Some(session) = &self.interactive.screen else {
            return;
        };
        let index = session.index.min(COLORS.len() - 1);
        let (name, red, green, blue) = COLORS[index];
        app.set_screen_color(Color::from_rgb_u8(red, green, blue));
        let label_key = if session.manual {
            "screen.manual_label"
        } else {
            "screen.auto_label"
        };
        let label = self.i18n.format(
            label_key,
            &[
                ("current", &(index + 1).to_string()),
                ("total", &COLORS.len().to_string()),
                ("color", &self.i18n.t(&format!("screen.color.{name}"))),
            ],
        );
        app.set_screen_color_label(label.into());
        app.set_screen_exit_label(self.i18n.t("screen.exit").into());
        app.set_screen_manual(session.manual);
        app.set_screen_next_label(self.i18n.t("screen.next_color").into());
        app.set_manual_pass_label(self.i18n.t("manual.verdict.pass").into());
        app.set_manual_fail_label(self.i18n.t("manual.verdict.fail").into());
    }

    #[allow(dead_code)]
    pub(crate) fn enter_screen_manual(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        self.interactive.screen = Some(ScreenAutoSession::start_manual());
        self.interactive.active = Some("screen");
        app.window().set_fullscreen(true);
        app.set_view(2);
        self.refresh();
    }

    pub(crate) fn screen_next_manual(&mut self) {
        if let Some(session) = self.interactive.screen.as_mut() {
            if !session.manual {
                return;
            }
            session.index = (session.index + 1) % COLORS.len();
            session.seen = session.seen.max(session.index + 1);
            self.refresh();
        }
    }

    pub(crate) fn screen_verdict_manual(&mut self, value: i32) {
        let Some(session) = self.interactive.screen.take() else {
            return;
        };
        if !session.manual {
            return;
        }
        self.interactive.manual.screen = Some(ScreenResult {
            colors_checked: session.seen,
            colors_passed: 0,
            sample_pixels: 0,
            mismatch_pixels: 0,
            screenshot_dir: String::new(),
            error: None,
            manual_verdict: Some(crate::interactive::Verdict::from_user_choice(value)),
        });
        if let Some(app) = self.app.upgrade() {
            app.window().set_fullscreen(false);
        }
        self.finish_interactive_test();
    }
}
