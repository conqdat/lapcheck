//! Điều khiển bài stress test: bắt đầu, dừng, giải phóng worker và đổ kết quả.

use crate::AppWindow;
use crate::controller::Controller;
use crate::hardware::windows::stress_probe::{AcState, ac_state};
use crate::phase4::{StressResult, StressSample, StressStopReason, TempReading};
use crate::stress_test::{StressEvent, StressSession};

pub(crate) struct StressRuntime {
    pub session: Option<StressSession>,
    pub sample: Option<StressSample>,
    pub requested_secs: u64,
    pub workers: usize,
    pub waiting_confirm: bool,
    pub stopping: bool,
    pub on_battery: bool,
}

fn empty_result(error: String, requested_secs: u64, on_battery: bool) -> StressResult {
    StressResult {
        error: Some(error),
        requested_secs,
        elapsed_secs: 0,
        stop_reason: StressStopReason::UserStopped,
        average_load_percent: None,
        average_performance_percent: None,
        average_frequency_mhz: None,
        max_temp_c: None,
        temp: TempReading::Unsupported,
        ram_checked_bytes: 0,
        ram_ok: false,
        ram_error: None,
        on_battery,
        samples: 0,
        workers: 0,
    }
}

impl Controller {
    pub(crate) fn enter_stress(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let on_battery = ac_state() == AcState::Offline;
        let workers = std::thread::available_parallelism()
            .map(|value| value.get())
            .unwrap_or(1);
        self.stress = Some(StressRuntime {
            session: None,
            sample: None,
            requested_secs: u64::from(self.state.stress_minutes) * 60,
            workers,
            waiting_confirm: on_battery,
            stopping: false,
            on_battery,
        });
        self.interactive.active = Some("stress");
        app.set_view(5);
        if !on_battery {
            self.begin_stress();
        } else {
            self.refresh();
        }
    }

    fn begin_stress(&mut self) {
        let Some(runtime) = &mut self.stress else {
            return;
        };
        let requested = runtime.requested_secs;
        let on_battery = runtime.on_battery;
        match StressSession::start(requested, on_battery) {
            Ok(session) => {
                runtime.workers = session.workers;
                runtime.session = Some(session);
                runtime.waiting_confirm = false;
                runtime.stopping = false;
                runtime.sample = None;
            }
            Err(error) => {
                self.interactive.manual.stress = Some(empty_result(error, requested, on_battery));
                self.stress = None;
                self.finish_interactive_test();
                return;
            }
        }
        self.refresh();
    }

    pub(crate) fn stress_continue(&mut self) {
        if self
            .stress
            .as_ref()
            .is_some_and(|runtime| runtime.waiting_confirm && runtime.session.is_none())
        {
            self.begin_stress();
        }
    }

    pub(crate) fn stress_stop(&mut self) {
        let Some(runtime) = &mut self.stress else {
            return;
        };
        if let Some(session) = &runtime.session {
            session.request_stop();
            runtime.stopping = true;
            self.refresh();
        }
    }

    pub(crate) fn stress_exit(&mut self) {
        let Some(runtime) = &self.stress else {
            return;
        };
        if runtime.session.is_some() {
            self.stress_stop();
            return;
        }
        if runtime.waiting_confirm {
            self.stress = None;
            self.interactive.active = None;
            if let Some(app) = self.app.upgrade() {
                app.set_view(1);
            }
            self.refresh();
        }
    }

    pub fn poll_stress(&mut self) {
        let mut changed = false;
        let mut finished: Option<StressResult> = None;
        if let Some(runtime) = &mut self.stress {
            if let Some(session) = &runtime.session {
                while let Some(event) = session.try_recv() {
                    match event {
                        StressEvent::Sample(sample) => {
                            runtime.sample = Some(sample);
                            changed = true;
                        }
                        StressEvent::Finished(result) => {
                            finished = Some(result);
                            break;
                        }
                    }
                }
            }
        }
        if let Some(result) = finished {
            self.finish_stress(result);
        } else if changed {
            self.refresh();
        }
    }

    fn finish_stress(&mut self, result: StressResult) {
        if let Some(mut runtime) = self.stress.take() {
            if let Some(mut session) = runtime.session.take() {
                session.join();
            }
        }
        self.interactive.manual.stress = Some(result);
        self.finish_interactive_test();
    }

    pub(crate) fn refresh_stress_ui(&self, app: &AppWindow) {
        let Some(runtime) = &self.stress else {
            return;
        };
        app.set_stress_run_title(self.i18n.t("stress.title").into());
        app.set_stress_subtitle(
            self.i18n
                .format(
                    "stress.subtitle",
                    &[
                        ("minutes", &self.i18n.minutes(self.state.stress_minutes)),
                        ("workers", &runtime.workers.to_string()),
                    ],
                )
                .into(),
        );
        app.set_stress_exit_label(self.i18n.t("stress.button.exit").into());
        app.set_stress_continue_label(self.i18n.t("stress.button.continue").into());
        app.set_stress_stop_label(self.i18n.t("stress.button.stop").into());
        app.set_stress_continue_visible(runtime.waiting_confirm && runtime.session.is_none());
        app.set_stress_stop_visible(runtime.session.is_some());
        let elapsed = runtime
            .sample
            .as_ref()
            .map_or(0, |sample| sample.elapsed_secs);
        app.set_stress_progress_label(
            self.i18n
                .format(
                    "stress.progress",
                    &[
                        ("elapsed", &elapsed.to_string()),
                        ("total", &runtime.requested_secs.to_string()),
                    ],
                )
                .into(),
        );
        app.set_stress_progress_percent(
            (elapsed.saturating_mul(100) / runtime.requested_secs.max(1)).min(100) as i32,
        );
        let phase_key = if runtime.waiting_confirm {
            "stress.phase.battery"
        } else if runtime.stopping {
            "stress.phase.stopping"
        } else if runtime.session.is_some() {
            "stress.phase.running"
        } else {
            "stress.phase.ready"
        };
        app.set_stress_phase_label(self.i18n.t(phase_key).into());
        app.set_stress_cpu_load_title(self.i18n.t("stress.metric.load").into());
        app.set_stress_cpu_perf_title(self.i18n.t("stress.metric.performance").into());
        app.set_stress_temp_title(self.i18n.t("stress.metric.temperature").into());
        app.set_stress_ram_title(self.i18n.t("stress.metric.ram").into());
        let not_yet = self.i18n.t("stress.value.not_yet");
        let sample = runtime.sample.as_ref();
        app.set_stress_cpu_load_value(
            sample
                .and_then(|s| s.load_percent)
                .map_or_else(
                    || not_yet.clone(),
                    |v| {
                        self.i18n
                            .format("stress.value.load", &[("value", &format!("{v:.0}"))])
                    },
                )
                .into(),
        );
        app.set_stress_cpu_perf_value(
            sample
                .and_then(|s| s.performance_percent.zip(s.frequency_mhz))
                .map_or_else(
                    || not_yet.clone(),
                    |(percent, mhz)| {
                        self.i18n.format(
                            "stress.value.performance",
                            &[
                                ("percent", &format!("{percent:.0}")),
                                ("freq", &format!("{mhz:.0} MHz")),
                            ],
                        )
                    },
                )
                .into(),
        );
        let temp_text = temp_text(sample.and_then(|s| s.temp.clone()), &self.i18n);
        app.set_stress_temp_value(temp_text.into());
        let ram_text = sample.map_or_else(
            || self.i18n.t("stress.ram.pending"),
            |s| ram_text(s, &self.i18n),
        );
        app.set_stress_ram_value(ram_text.into());
        let mut warnings = Vec::new();
        if runtime.waiting_confirm {
            warnings.push(self.i18n.t("stress.warning.battery"));
        } else if runtime.on_battery {
            warnings.push(self.i18n.t("stress.warning.on_battery"));
        }
        if runtime.session.is_some() {
            warnings.push(self.i18n.t("stress.warning.stop_hint"));
        }
        if matches!(
            sample.and_then(|s| s.temp.as_ref()),
            Some(TempReading::NeedsAdmin)
        ) {
            warnings.push(self.i18n.t("stress.warning.temp_admin"));
        }
        app.set_stress_warning(warnings.join("\n").into());
    }
}

fn temp_text(temp: Option<TempReading>, i18n: &crate::i18n::I18n) -> String {
    match temp {
        Some(TempReading::Value(value)) => format!("{value:.1} °C"),
        Some(TempReading::NeedsAdmin) => i18n.t("stress.temp.needs_admin"),
        Some(TempReading::Unsupported) => i18n.t("stress.temp.unsupported"),
        Some(TempReading::Error(message)) => {
            i18n.format("stress.temp.error", &[("message", &message)])
        }
        None => i18n.t("stress.value.not_yet"),
    }
}

fn ram_text(sample: &StressSample, i18n: &crate::i18n::I18n) -> String {
    if sample.ram_ok {
        i18n.format(
            "stress.ram.ok",
            &[(
                "mb",
                &(sample.ram_checked_bytes / (1024 * 1024)).to_string(),
            )],
        )
    } else if let Some(error) = &sample.ram_error {
        i18n.format("stress.ram.error", &[("message", error)])
    } else {
        i18n.t("stress.ram.pending")
    }
}
