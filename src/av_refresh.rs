use std::sync::atomic::Ordering;

use crate::AppWindow;
use crate::controller::Controller;
use crate::interactive::CameraState;

impl Controller {
    pub(crate) fn refresh_av_ui(&self, app: &AppWindow) {
        let Some(av) = &self.interactive.av else {
            return;
        };
        app.set_av_title(self.i18n.t("av.title").into());
        let subtitle = if av.auto_running {
            if av.auto_stage >= 3 {
                self.i18n.t("av.auto.running_mic")
            } else {
                self.i18n.t("av.auto.running_speaker")
            }
        } else if av.auto_stage == 4 {
            self.i18n.t("av.auto.ready")
        } else {
            self.i18n.t("av.subtitle")
        };
        app.set_av_subtitle(subtitle.into());
        app.set_av_auto_running(av.auto_running);
        app.set_av_exit_label(self.i18n.t("input.exit").into());
        app.set_av_save_label(self.i18n.t("input.save").into());
        app.set_av_speaker_title(self.i18n.t("av.speaker.title").into());
        app.set_av_speaker_hint(self.i18n.t("av.speaker.hint").into());
        app.set_av_mic_title(self.i18n.t("av.mic.title").into());
        app.set_av_mic_hint(self.i18n.t("av.mic.hint").into());
        app.set_av_camera_title(self.i18n.t("av.camera.title").into());
        app.set_av_camera_open_label(self.i18n.t("av.camera.open").into());
        app.set_av_camera_settings_label(self.i18n.t("av.camera.settings").into());
        app.set_av_left_label(self.i18n.t("av.play.left").into());
        app.set_av_right_label(self.i18n.t("av.play.right").into());
        app.set_av_both_label(self.i18n.t("av.play.both").into());
        app.set_av_correct_side_label(self.i18n.t("av.speaker.good").into());
        app.set_av_wrong_side_label(self.i18n.t("av.speaker.bad").into());
        app.set_av_record_label(self.i18n.t("av.mic.record").into());
        app.set_av_mic_good_label(self.i18n.t("av.mic.good").into());
        app.set_av_mic_bad_label(self.i18n.t("av.mic.bad").into());
        app.set_av_camera_good_label(self.i18n.t("av.camera.good").into());
        app.set_av_camera_bad_label(self.i18n.t("av.camera.bad").into());
        app.set_av_speaker_good_label(self.i18n.t("av.speaker.good").into());
        app.set_av_speaker_bad_label(self.i18n.t("av.speaker.bad").into());

        let speaker_state = if let Some(error) = &av.speaker_error {
            self.i18n.format("av.speaker.error", &[("message", error)])
        } else {
            match av.speaker_ok {
                Some(true) => self.i18n.t("av.speaker.confirmed_ok"),
                Some(false) => self.i18n.t("av.speaker.confirmed_bad"),
                None => self.i18n.t("av.speaker.not_confirmed"),
            }
        };
        app.set_av_speaker_state(speaker_state.into());

        let mic_state = if let Some(mic) = &av.mic {
            match mic.phase.load(Ordering::SeqCst) {
                0 => self.i18n.t("av.mic.starting"),
                1 => self.i18n.t("av.mic.recording"),
                2 => self.i18n.t("av.mic.playing"),
                4 => {
                    let message = mic
                        .error
                        .lock()
                        .ok()
                        .and_then(|slot| slot.clone())
                        .unwrap_or_else(|| "microphone error".into());
                    self.i18n.format("av.mic.error", &[("message", &message)])
                }
                _ => match av.mic_ok {
                    Some(true) => self.i18n.t("av.mic.confirmed_ok"),
                    Some(false) => self.i18n.t("av.mic.confirmed_bad"),
                    None => self.i18n.t("av.mic.done"),
                },
            }
        } else {
            match av.mic_ok {
                Some(true) => self.i18n.t("av.mic.confirmed_ok"),
                Some(false) => self.i18n.t("av.mic.confirmed_bad"),
                None => self.i18n.t("av.mic.not_tested"),
            }
        };
        app.set_av_mic_state(mic_state.into());
        let level = if av.mic.is_some() && av.last_mic_phase == 1 {
            av.last_mic_level.min(100)
        } else {
            0
        };
        app.set_av_mic_level(level as i32);

        let camera_state = if av.camera_pending {
            self.i18n.t("av.camera.opening")
        } else if av.camera_state == CameraState::Available {
            match av.camera_confirmed {
                Some(true) => self.i18n.t("scan.manual.camera.available"),
                Some(false) => self.i18n.t("av.camera.confirmed_no"),
                None => self.i18n.t("av.camera.preview_ready"),
            }
        } else {
            self.i18n.t(match av.camera_state {
                CameraState::NotTested => "av.camera.not_tested",
                CameraState::PrivacyBlocked => "scan.manual.camera.privacy_blocked",
                CameraState::Unavailable => "scan.manual.camera.unavailable",
                CameraState::Rejected => "av.camera.confirmed_no",
                CameraState::Error => "scan.manual.camera.error",
                CameraState::Available => "scan.manual.camera.available",
            })
        };
        app.set_av_camera_state(camera_state.into());
        let camera_hint = if av.camera_pending || av.camera_state == CameraState::NotTested {
            self.i18n.t("av.camera.hint.initial")
        } else {
            match av.camera_state {
                CameraState::PrivacyBlocked => self.i18n.t("av.camera.hint.privacy_blocked"),
                CameraState::Unavailable => self.i18n.t("av.camera.hint.unavailable"),
                CameraState::Error => self.i18n.format(
                    "av.camera.hint.error",
                    &[(
                        "message",
                        av.camera_error.as_deref().unwrap_or("camera error"),
                    )],
                ),
                _ => self.i18n.t("av.camera.hint.available"),
            }
        };
        app.set_av_camera_hint(camera_hint.into());
        app.set_av_camera_has_preview(av.camera_state == CameraState::Available);
        app.set_av_camera_settings_visible(matches!(
            av.camera_state,
            CameraState::PrivacyBlocked | CameraState::Unavailable | CameraState::Error
        ));
    }
}

pub(crate) fn camera_error_state(message: &str) -> CameraState {
    let lower = message.to_ascii_lowercase();
    if lower.contains("no camera device") {
        CameraState::Unavailable
    } else if lower.contains("access is denied")
        || lower.contains("0x80070005")
        || lower.contains("denied")
        || lower.contains("privacy")
        || lower.contains("not authorized")
    {
        CameraState::PrivacyBlocked
    } else {
        CameraState::Error
    }
}
