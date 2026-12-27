//! Kết quả của các bài kiểm tra tương tác (Phase 3).

#[derive(Debug, Default)]
pub struct ManualResults {
    pub screen: Option<ScreenResult>,
    pub input: Option<InputResult>,
    pub av: Option<AvResult>,
    pub stress: Option<crate::phase4::StressResult>,
    pub physical: Option<crate::phase4::PhysicalResult>,
    pub ports: Option<crate::phase4::PortsResult>,
}

impl ManualResults {
    pub fn has_result(&self, id: &str) -> bool {
        match id {
            "screen" => self.screen.is_some(),
            "input" => self.input.is_some(),
            "av" => self.av.is_some(),
            "stress" => self.stress.is_some(),
            "physical" => self.physical.is_some(),
            "ports" => self.ports.is_some(),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
    Incomplete,
}

impl Verdict {
    pub fn from_user_choice(value: i32) -> Self {
        if value > 0 { Self::Pass } else { Self::Fail }
    }
}

#[derive(Debug)]
pub struct ScreenResult {
    pub colors_checked: usize,
    pub colors_passed: usize,
    pub sample_pixels: u64,
    pub mismatch_pixels: u64,
    pub screenshot_dir: String,
    pub error: Option<String>,
    pub manual_verdict: Option<Verdict>,
}

#[derive(Debug)]
pub struct InputResult {
    pub verdict: Verdict,
    pub tested: usize,
    pub total: usize,
    pub warnings: Vec<String>,
    pub missing: Vec<String>,
    pub touchpad_done: usize,
    pub touchpad_total: usize,
    pub note: String,
    pub auto: bool,
    pub screenshot: String,
    pub auto_error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraState {
    NotTested,
    Available,
    PrivacyBlocked,
    Unavailable,
    Rejected,
    Error,
}

#[derive(Debug)]
pub struct AvResult {
    pub verdict: Verdict,
    pub speaker_ok: Option<bool>,
    pub mic_ok: Option<bool>,
    pub camera: CameraState,
    pub note: String,
}
