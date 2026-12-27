//! Điều khiển loa / mic / camera cho Phase 3.

use std::cell::RefCell;
use std::rc::Weak;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Instant;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

use crate::AppWindow;
use crate::av_refresh::camera_error_state;
use crate::controller::{Controller, update};
use crate::interactive::CameraState;
use crate::interactive_av::{AvAutoAction, AvRuntime, next_auto_action};
use crate::media_audio::{MicSession, ToneSide, start_tone};

const CAMERA_PRIVACY_URI: &str = "ms-settings:privacy-webcam";

impl Controller {
    pub(crate) fn enter_av(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let mut runtime = AvRuntime::default();
        runtime.start_auto();
        self.interactive.av = Some(runtime);
        self.interactive.active = Some("av");
        app.set_av_note("".into());
        app.set_av_camera_has_preview(false);
        app.set_av_camera_image(Image::default());
        app.set_av_mic_level(0);
        app.set_view(4);
        self.av_play_side(0);
        self.av_open_camera();
        self.refresh();
    }
    pub(crate) fn av_exit(&mut self) {
        if let Some(mut av) = self.interactive.av.take() {
            av.stop_audio();
        }
        self.interactive.active = None;
        self.cancel_queue();
        if let Some(app) = self.app.upgrade() {
            app.set_av_camera_has_preview(false);
            app.set_av_camera_image(Image::default());
            app.set_av_mic_level(0);
            app.set_view(1);
        }
        self.refresh();
    }
    pub(crate) fn av_play_side(&mut self, side: i32) {
        let Some(av) = self.interactive.av.as_mut() else {
            return;
        };
        if let Some(playback) = av.playback.take() {
            playback.stop();
        }
        let side = match side {
            0 => ToneSide::Left,
            1 => ToneSide::Right,
            _ => ToneSide::Both,
        };
        match start_tone(side) {
            Ok(handle) => {
                av.playback = Some(handle);
                av.speaker_error = None;
            }
            Err(message) => av.speaker_error = Some(message),
        }
        self.refresh();
    }
    pub(crate) fn av_answer(&mut self, kind: slint::SharedString, value: i32) {
        if self
            .interactive
            .av
            .as_ref()
            .is_some_and(|av| av.auto_running)
        {
            return;
        }
        let Some(av) = self.interactive.av.as_mut() else {
            return;
        };
        let accepted = value > 0;
        match kind.as_str() {
            "speaker" => {
                av.speaker_ok = Some(accepted);
                av.speaker_error = None;
            }
            "mic" => av.mic_ok = Some(accepted),
            "camera" => av.camera_confirmed = Some(accepted),
            _ => return,
        }
        self.refresh();
    }
    pub(crate) fn av_start_mic(&mut self) {
        let Some(av) = self.interactive.av.as_mut() else {
            return;
        };
        if let Some(mic) = av.mic.take() {
            mic.stop();
        }
        av.mic = Some(MicSession::start());
        av.last_mic_phase = 0;
        av.last_mic_level = 0;
        self.refresh();
    }
    pub(crate) fn av_open_camera(&mut self) {
        let Some(av) = self.interactive.av.as_mut() else {
            return;
        };
        if av.camera_pending {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("lapcheck-camera".into())
            .spawn(move || {
                let _ = tx.send(crate::hardware::windows::camera::capture_first_frame());
            });
        av.camera_rx = Some(rx);
        av.camera_pending = true;
        av.camera_state = CameraState::NotTested;
        av.camera_error = None;
        av.camera_confirmed = None;
        self.refresh();
    }
    pub(crate) fn av_open_camera_settings(&self) {
        let _ = crate::admin::open_windows_settings(CAMERA_PRIVACY_URI);
    }
    pub(crate) fn av_save(&mut self) {
        if self
            .interactive
            .av
            .as_ref()
            .is_some_and(|av| av.auto_running)
        {
            return;
        }
        let Some(mut av) = self.interactive.av.take() else {
            return;
        };
        av.stop_audio();
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let camera =
            if av.camera_state == CameraState::Available && av.camera_confirmed == Some(false) {
                CameraState::Rejected
            } else {
                av.camera_state
            };
        let failed = av.speaker_ok == Some(false)
            || av.mic_ok == Some(false)
            || camera == CameraState::Rejected
            || camera == CameraState::Error;
        let passed = av.speaker_ok == Some(true)
            && av.mic_ok == Some(true)
            && camera == CameraState::Available
            && av.camera_confirmed == Some(true);
        let verdict = if failed {
            crate::interactive::Verdict::Fail
        } else if passed {
            crate::interactive::Verdict::Pass
        } else {
            crate::interactive::Verdict::Incomplete
        };
        self.interactive.manual.av = Some(crate::interactive::AvResult {
            verdict,
            speaker_ok: av.speaker_ok,
            mic_ok: av.mic_ok,
            camera,
            note: app.get_av_note().to_string(),
        });
        self.interactive.active = None;
        app.set_av_camera_has_preview(false);
        app.set_av_camera_image(Image::default());
        app.set_av_mic_level(0);
        self.finish_interactive_test();
    }
    pub(crate) fn advance_auto_av(&mut self) {
        let action = {
            let Some(av) = self.interactive.av.as_mut() else {
                return;
            };
            let elapsed_ms = av.auto_step_started.elapsed().as_millis() as u64;
            let mic_phase = av.mic.as_ref().map(|mic| mic.phase.load(Ordering::SeqCst));
            let (next_stage, action) =
                next_auto_action(av.auto_running, av.auto_stage, elapsed_ms, mic_phase);
            if action == AvAutoAction::None {
                return;
            }
            av.auto_stage = next_stage;
            av.auto_step_started = Instant::now();
            if action == AvAutoAction::Finish {
                av.auto_running = false;
            }
            action
        };
        match action {
            AvAutoAction::Play(side) => self.av_play_side(side),
            AvAutoAction::StartMic => self.av_start_mic(),
            AvAutoAction::Finish => self.refresh(),
            AvAutoAction::None => {}
        }
    }
    pub(crate) fn poll_av(&mut self) {
        self.advance_auto_av();
        let mut changed = false;
        let mut camera_result = None;
        let mut camera_failed = false;
        if let Some(av) = self.interactive.av.as_mut() {
            if av.camera_pending {
                if let Some(rx) = &av.camera_rx {
                    match rx.try_recv() {
                        Ok(result) => {
                            camera_result = Some(result);
                            av.camera_rx = None;
                            av.camera_pending = false;
                            changed = true;
                        }
                        Err(mpsc::TryRecvError::Empty) => {}
                        Err(mpsc::TryRecvError::Disconnected) => {
                            av.camera_rx = None;
                            av.camera_pending = false;
                            av.camera_error = Some("camera worker stopped".into());
                            av.camera_state = CameraState::Error;
                            camera_failed = true;
                            changed = true;
                        }
                    }
                }
            }
            if let Some(mic) = &av.mic {
                let phase = mic.phase.load(Ordering::SeqCst);
                let level = mic.level.load(Ordering::SeqCst);
                if phase != av.last_mic_phase || level != av.last_mic_level {
                    av.last_mic_phase = phase;
                    av.last_mic_level = level;
                    changed = true;
                }
            }
        }
        if let Some(result) = camera_result {
            if let Some(av) = self.interactive.av.as_mut() {
                match result {
                    Ok(frame) => {
                        let state = if av.camera_error.is_some() {
                            CameraState::Error
                        } else {
                            CameraState::Available
                        };
                        av.camera_state = state;
                        let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                            &frame.rgba,
                            frame.width,
                            frame.height,
                        );
                        if let Some(app) = self.app.upgrade() {
                            app.set_av_camera_image(Image::from_rgba8(buffer));
                            app.set_av_camera_has_preview(true);
                        }
                        av.camera_state = CameraState::Available;
                        av.camera_error = None;
                        av.camera_confirmed = None;
                        av.image = Some((frame.width, frame.height, Vec::new()));
                    }
                    Err(message) => {
                        let state = camera_error_state(&message);
                        av.camera_state = state;
                        av.camera_error = Some(message.clone());
                        av.camera_confirmed = None;
                        av.image = None;
                        if let Some(app) = self.app.upgrade() {
                            app.set_av_camera_has_preview(false);
                            app.set_av_camera_image(Image::default());
                        }
                    }
                }
            }
        }
        if camera_failed {
            if let Some(app) = self.app.upgrade() {
                app.set_av_camera_has_preview(false);
            }
        }
        if changed {
            self.refresh();
        }
    }
}

pub(crate) fn register_av_callbacks(weak: &Weak<RefCell<Controller>>, app: &AppWindow) {
    let w = weak.clone();
    app.on_av_exit(move || {
        update(&w, |c| c.av_exit());
    });
    let w = weak.clone();
    app.on_av_save(move || {
        update(&w, |c| c.av_save());
    });
    let w = weak.clone();
    app.on_av_play_side(move |side| {
        update(&w, |c| c.av_play_side(side));
    });
    let w = weak.clone();
    app.on_av_answer(move |kind, value| {
        update(&w, |c| c.av_answer(kind, value));
    });
    let w = weak.clone();
    app.on_av_start_mic(move || {
        update(&w, |c| c.av_start_mic());
    });
    let w = weak.clone();
    app.on_av_open_camera(move || {
        update(&w, |c| c.av_open_camera());
    });
    let w = weak.clone();
    app.on_av_open_camera_settings(move || {
        update(&w, |c| c.av_open_camera_settings());
    });
}
