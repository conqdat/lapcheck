//! Trạng thái runtime của bài kiểm tra loa / mic / camera.

use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::hardware::windows::camera::CameraFrame;
use crate::interactive::CameraState;
use crate::media_audio::{MicSession, PlaybackHandle};

pub struct AvRuntime {
    pub speaker_ok: Option<bool>,
    pub speaker_error: Option<String>,
    pub mic_ok: Option<bool>,
    pub mic: Option<MicSession>,
    pub last_mic_phase: u8,
    pub last_mic_level: u32,
    pub camera_state: CameraState,
    pub camera_error: Option<String>,
    pub camera_confirmed: Option<bool>,
    pub camera_pending: bool,
    pub camera_rx: Option<Receiver<Result<CameraFrame, String>>>,
    pub playback: Option<PlaybackHandle>,
    pub image: Option<(u32, u32, Vec<u8>)>,
    pub auto_running: bool,
    pub auto_stage: u8,
    pub auto_step_started: Instant,
}

impl Default for AvRuntime {
    fn default() -> Self {
        Self {
            speaker_ok: None,
            speaker_error: None,
            mic_ok: None,
            mic: None,
            last_mic_phase: 0,
            last_mic_level: 0,
            camera_state: CameraState::NotTested,
            camera_error: None,
            camera_confirmed: None,
            camera_pending: false,
            camera_rx: None,
            playback: None,
            image: None,
            auto_running: false,
            auto_stage: 0,
            auto_step_started: Instant::now(),
        }
    }
}

impl AvRuntime {
    pub fn start_auto(&mut self) {
        self.auto_running = true;
        self.auto_stage = 0;
        self.auto_step_started = Instant::now();
    }

    pub fn stop_audio(&mut self) {
        if let Some(playback) = self.playback.take() {
            playback.stop();
        }
        if let Some(mic) = self.mic.take() {
            mic.stop();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvAutoAction {
    None,
    Play(i32),
    StartMic,
    Finish,
}

pub const AUTO_TONE_MS: u64 = 950;

/// State machine thuần, dễ unit test: trái → phải → cả hai → ghi/phát lại mic → chờ xác nhận.
pub fn next_auto_action(
    running: bool,
    stage: u8,
    elapsed_ms: u64,
    mic_phase: Option<u8>,
) -> (u8, AvAutoAction) {
    if !running {
        return (stage, AvAutoAction::None);
    }
    match stage {
        0 if elapsed_ms >= AUTO_TONE_MS => (1, AvAutoAction::Play(1)),
        1 if elapsed_ms >= AUTO_TONE_MS => (2, AvAutoAction::Play(2)),
        2 if elapsed_ms >= AUTO_TONE_MS => (3, AvAutoAction::StartMic),
        3 if matches!(mic_phase, Some(3) | Some(4)) => (4, AvAutoAction::Finish),
        _ => (stage, AvAutoAction::None),
    }
}

#[cfg(test)]
mod tests {
    use super::{AvAutoAction, next_auto_action};

    #[test]
    fn auto_av_walks_left_right_both_mic_then_waits_for_confirmation() {
        assert_eq!(
            next_auto_action(true, 0, 949, None),
            (0, AvAutoAction::None)
        );
        assert_eq!(
            next_auto_action(true, 0, 950, None),
            (1, AvAutoAction::Play(1))
        );
        assert_eq!(
            next_auto_action(true, 1, 950, None),
            (2, AvAutoAction::Play(2))
        );
        assert_eq!(
            next_auto_action(true, 2, 950, None),
            (3, AvAutoAction::StartMic)
        );
        assert_eq!(
            next_auto_action(true, 3, 3000, Some(0)),
            (3, AvAutoAction::None)
        );
        assert_eq!(
            next_auto_action(true, 3, 3000, Some(1)),
            (3, AvAutoAction::None)
        );
        assert_eq!(
            next_auto_action(true, 3, 3000, Some(2)),
            (3, AvAutoAction::None)
        );
        assert_eq!(
            next_auto_action(true, 3, 3000, Some(3)),
            (4, AvAutoAction::Finish)
        );
        assert_eq!(
            next_auto_action(true, 3, 3000, Some(4)),
            (4, AvAutoAction::Finish)
        );
        assert_eq!(
            next_auto_action(false, 4, 9999, Some(3)),
            (4, AvAutoAction::None)
        );
    }
}
