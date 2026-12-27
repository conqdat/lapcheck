//! Bộ nhớ trạng thái và xử lý sự kiện của bài kiểm tra bàn phím.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::KeyItem;
use crate::hardware::windows::keyboard_hook::{KeyEvent, KeyboardHook};

const DOUBLE_TYPE_THRESHOLD: Duration = Duration::from_millis(50);

#[derive(Clone, Copy)]
pub struct KeyDef {
    pub label: &'static str,
    pub code: u16,
    pub extended: bool,
    pub numpad: bool,
}

macro_rules! k {
    ($label:expr, $code:expr, $extended:expr, $numpad:expr) => {
        KeyDef {
            label: $label,
            code: $code,
            extended: $extended,
            numpad: $numpad,
        }
    };
}

pub const KEYS: &[KeyDef] = &[
    k!("Esc", 0x01, false, false),
    k!("F1", 0x3B, false, false),
    k!("F2", 0x3C, false, false),
    k!("F3", 0x3D, false, false),
    k!("F4", 0x3E, false, false),
    k!("F5", 0x3F, false, false),
    k!("F6", 0x40, false, false),
    k!("F7", 0x41, false, false),
    k!("F8", 0x42, false, false),
    k!("F9", 0x43, false, false),
    k!("F10", 0x44, false, false),
    k!("F11", 0x57, false, false),
    k!("F12", 0x58, false, false),
    k!("`", 0x29, false, false),
    k!("1", 0x02, false, false),
    k!("2", 0x03, false, false),
    k!("3", 0x04, false, false),
    k!("4", 0x05, false, false),
    k!("5", 0x06, false, false),
    k!("6", 0x07, false, false),
    k!("7", 0x08, false, false),
    k!("8", 0x09, false, false),
    k!("9", 0x0A, false, false),
    k!("0", 0x0B, false, false),
    k!("-", 0x0C, false, false),
    k!("=", 0x0D, false, false),
    k!("Backspace", 0x0E, false, false),
    k!("Tab", 0x0F, false, false),
    k!("Q", 0x10, false, false),
    k!("W", 0x11, false, false),
    k!("E", 0x12, false, false),
    k!("R", 0x13, false, false),
    k!("T", 0x14, false, false),
    k!("Y", 0x15, false, false),
    k!("U", 0x16, false, false),
    k!("I", 0x17, false, false),
    k!("O", 0x18, false, false),
    k!("P", 0x19, false, false),
    k!("[", 0x1A, false, false),
    k!("]", 0x1B, false, false),
    k!("\\", 0x2B, false, false),
    k!("CapsLock", 0x3A, false, false),
    k!("A", 0x1E, false, false),
    k!("S", 0x1F, false, false),
    k!("D", 0x20, false, false),
    k!("F", 0x21, false, false),
    k!("G", 0x22, false, false),
    k!("H", 0x23, false, false),
    k!("J", 0x24, false, false),
    k!("K", 0x25, false, false),
    k!("L", 0x26, false, false),
    k!(";", 0x27, false, false),
    k!("'", 0x28, false, false),
    k!("Enter", 0x1C, false, false),
    k!("L-Shift", 0x2A, false, false),
    k!("Z", 0x2C, false, false),
    k!("X", 0x2D, false, false),
    k!("C", 0x2E, false, false),
    k!("V", 0x2F, false, false),
    k!("B", 0x30, false, false),
    k!("N", 0x31, false, false),
    k!("M", 0x32, false, false),
    k!(",", 0x33, false, false),
    k!(".", 0x34, false, false),
    k!("/", 0x35, false, false),
    k!("R-Shift", 0x36, false, false),
    k!("L-Ctrl", 0x1D, false, false),
    k!("L-Win", 0x5B, true, false),
    k!("L-Alt", 0x38, false, false),
    k!("Space", 0x39, false, false),
    k!("R-Alt", 0x38, true, false),
    k!("R-Win", 0x5C, true, false),
    k!("Menu", 0x5D, true, false),
    k!("R-Ctrl", 0x1D, true, false),
    k!("Insert", 0x52, true, false),
    k!("Home", 0x47, true, false),
    k!("PgUp", 0x49, true, false),
    k!("Delete", 0x53, true, false),
    k!("End", 0x4F, true, false),
    k!("PgDn", 0x51, true, false),
    k!("↑", 0x48, true, false),
    k!("←", 0x4B, true, false),
    k!("↓", 0x50, true, false),
    k!("→", 0x4D, true, false),
    k!("NumLock", 0x45, false, true),
    k!("Num /", 0x35, true, true),
    k!("Num *", 0x37, false, true),
    k!("Num -", 0x4A, false, true),
    k!("Num +", 0x4E, false, true),
    k!("Num Enter", 0x1C, true, true),
    k!("Num .", 0x53, false, true),
    k!("Num 0", 0x52, false, true),
    k!("Num 1", 0x4F, false, true),
    k!("Num 2", 0x50, false, true),
    k!("Num 3", 0x51, false, true),
    k!("Num 4", 0x4B, false, true),
    k!("Num 5", 0x4C, false, true),
    k!("Num 6", 0x4D, false, true),
    k!("Num 7", 0x47, false, true),
    k!("Num 8", 0x48, false, true),
    k!("Num 9", 0x49, false, true),
];

pub struct InputRuntime {
    pub hook: Option<KeyboardHook>,
    pub start_error: Option<String>,
    pub pressed: HashSet<&'static str>,
    pub tested: HashSet<&'static str>,
    pub warnings: HashSet<&'static str>,
    pub missing: HashSet<&'static str>,
    pub last_up: HashMap<&'static str, Instant>,
    pub double_hits: HashMap<&'static str, u8>,
    pub esc_down_since: Option<Instant>,
    pub numpad: bool,
    pub last_key: Option<&'static str>,
    pub touchpad: [bool; 4],
    pub auto_active: bool,
    pub auto_index: usize,
    pub auto_last_send: Instant,
    pub auto_started: Instant,
    pub auto_failed: usize,
}

impl Default for InputRuntime {
    fn default() -> Self {
        Self {
            hook: None,
            start_error: None,
            pressed: HashSet::new(),
            tested: HashSet::new(),
            warnings: HashSet::new(),
            missing: HashSet::new(),
            last_up: HashMap::new(),
            double_hits: HashMap::new(),
            esc_down_since: None,
            numpad: false,
            last_key: None,
            touchpad: [false; 4],
            auto_active: false,
            auto_index: 0,
            auto_last_send: Instant::now(),
            auto_started: Instant::now(),
            auto_failed: 0,
        }
    }
}

impl InputRuntime {
    pub fn visible_keys(&self) -> impl Iterator<Item = &'static KeyDef> {
        let numpad = self.numpad;
        KEYS.iter().filter(move |key| numpad || !key.numpad)
    }

    pub fn state(&self, label: &str) -> &'static str {
        if self.warnings.contains(label) {
            "warning"
        } else if self.missing.contains(label) {
            "missing"
        } else if self.tested.contains(label) {
            "tested"
        } else {
            "untested"
        }
    }

    pub fn counts(&self) -> (usize, usize, usize, usize) {
        let keys: Vec<&KeyDef> = self.visible_keys().collect();
        let total = keys.len();
        let tested = keys
            .iter()
            .filter(|key| self.tested.contains(key.label) || self.warnings.contains(key.label))
            .count();
        let warnings = keys
            .iter()
            .filter(|key| self.warnings.contains(key.label))
            .count();
        let missing = keys
            .iter()
            .filter(|key| self.missing.contains(key.label))
            .count();
        (tested, total, warnings, missing)
    }

    pub fn rows(&self) -> Vec<Vec<KeyItem>> {
        crate::input_layout::keyboard_rows(self)
    }

    pub fn display_state(&self, label: &str) -> &'static str {
        if self.pressed.contains(label) {
            "pressed"
        } else {
            self.state(label)
        }
    }

    pub fn handle_event(&mut self, event: KeyEvent) -> bool {
        let Some(key) = KEYS.iter().find(|key| {
            (self.numpad || !key.numpad)
                && key.code == event.scan_code
                && (key.extended == event.extended
                    // Một số bản Windows gắn cờ extended cho R-Shift khi gửi giả lập.
                    || key.label == "R-Shift")
        }) else {
            return false;
        };
        let label = key.label;
        self.last_key = Some(label);
        if event.down {
            if self.pressed.contains(label) {
                return false;
            }
            self.pressed.insert(label);
            self.tested.insert(label);
            self.missing.remove(label);
            if label == "Esc" {
                if self.esc_down_since.is_none() {
                    self.esc_down_since = Some(event.at);
                }
                return true;
            }
            if let Some(previous_up) = self.last_up.remove(label) {
                if event.at.duration_since(previous_up) < DOUBLE_TYPE_THRESHOLD {
                    let hits = self.double_hits.entry(label).or_insert(0);
                    *hits += 1;
                    if *hits >= 2 {
                        self.warnings.insert(label);
                    }
                } else {
                    self.double_hits.insert(label, 0);
                }
            }
            true
        } else {
            self.pressed.remove(label);
            if label == "Esc" {
                self.esc_down_since = None;
            } else {
                self.last_up.insert(label, event.at);
            }
            true
        }
    }

    pub fn key_clicked(&mut self, label: &str) -> bool {
        let Some(key) = self.visible_keys().find(|key| key.label == label) else {
            return false;
        };
        let label = key.label;
        if self.warnings.remove(label) {
            self.tested.insert(label);
            self.double_hits.remove(label);
            self.last_up.remove(label);
        } else if self.missing.contains(label) {
            self.missing.remove(label);
        } else if !self.tested.contains(label) {
            self.missing.insert(label);
        } else {
            return false;
        }
        true
    }

    pub fn stop_hook(&mut self) {
        if let Some(hook) = self.hook.take() {
            hook.stop();
        }
    }

    pub fn touchpad_event(&mut self, kind: &str) -> bool {
        let index = match kind {
            "left" => 0,
            "right" => 1,
            "scroll" => 2,
            "drag" => 3,
            _ => return false,
        };
        if self.touchpad[index] {
            false
        } else {
            self.touchpad[index] = true;
            true
        }
    }

    pub fn touchpad_done(&self) -> usize {
        self.touchpad.iter().filter(|done| **done).count()
    }
}

#[cfg(test)]
#[path = "interactive_input_tests.rs"]
mod tests;
