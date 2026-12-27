pub const MODULE_COUNT: usize = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleKind {
    Auto,
    Interactive,
    Timed,
    Manual,
}

impl ModuleKind {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Auto => "kind.auto",
            Self::Interactive => "kind.interactive",
            Self::Timed => "kind.timed",
            Self::Manual => "kind.manual",
        }
    }
}

pub struct ModuleDef {
    pub id: &'static str,
    pub seconds: u64,
    pub quick: bool,
    pub monogram: &'static str,
    pub kind: ModuleKind,
}

pub const MODULES: [ModuleDef; MODULE_COUNT] = [
    ModuleDef {
        id: "system",
        seconds: 5,
        quick: true,
        monogram: "OS",
        kind: ModuleKind::Auto,
    },
    ModuleDef {
        id: "battery",
        seconds: 3,
        quick: true,
        monogram: "PIN",
        kind: ModuleKind::Auto,
    },
    ModuleDef {
        id: "storage",
        seconds: 5,
        quick: true,
        monogram: "SSD",
        kind: ModuleKind::Auto,
    },
    ModuleDef {
        id: "devices",
        seconds: 3,
        quick: true,
        monogram: "P&P",
        kind: ModuleKind::Auto,
    },
    ModuleDef {
        id: "screen",
        seconds: 45,
        quick: true,
        monogram: "LCD",
        kind: ModuleKind::Interactive,
    },
    ModuleDef {
        id: "input",
        seconds: 60,
        quick: true,
        monogram: "KEY",
        kind: ModuleKind::Interactive,
    },
    ModuleDef {
        id: "av",
        seconds: 45,
        quick: false,
        monogram: "AV",
        kind: ModuleKind::Interactive,
    },
    ModuleDef {
        id: "stress",
        seconds: 120,
        quick: false,
        monogram: "CPU",
        kind: ModuleKind::Timed,
    },
    ModuleDef {
        id: "ports",
        seconds: 4,
        quick: false,
        monogram: "USB",
        kind: ModuleKind::Auto,
    },
];

const STRESS_INDEX: usize = 7;
pub const STRESS_MIN_MINUTES: u8 = 1;
pub const STRESS_MAX_MINUTES: u8 = 3;
pub const STRESS_DEFAULT_MINUTES: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Quick,
    Full,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppState {
    selected: [bool; MODULE_COUNT],
    pub stress_minutes: u8,
    pub language: crate::i18n::Language,
    pub dark: bool,
}

impl Default for AppState {
    fn default() -> Self {
        let mut state = Self {
            selected: [false; MODULE_COUNT],
            stress_minutes: STRESS_DEFAULT_MINUTES,
            language: crate::i18n::Language::Vi,
            dark: false,
        };
        state.select_preset(Preset::Quick);
        state
    }
}

impl AppState {
    pub fn select_preset(&mut self, preset: Preset) {
        for (index, module) in MODULES.iter().enumerate() {
            self.selected[index] = match preset {
                Preset::Quick => module.quick,
                Preset::Full => true,
            };
        }
    }

    pub fn preset_from_index(index: i32) -> Option<Preset> {
        match index {
            0 => Some(Preset::Quick),
            1 => Some(Preset::Full),
            _ => None,
        }
    }

    pub fn toggle(&mut self, id: &str) -> bool {
        if let Some(index) = MODULES.iter().position(|module| module.id == id) {
            self.selected[index] = !self.selected[index];
            true
        } else {
            false
        }
    }

    pub fn set_stress_minutes(&mut self, minutes: i32) -> bool {
        if (STRESS_MIN_MINUTES as i32..=STRESS_MAX_MINUTES as i32).contains(&minutes) {
            self.stress_minutes = minutes as u8;
            true
        } else {
            false
        }
    }

    #[cfg(test)]
    pub fn is_selected(&self, id: &str) -> bool {
        MODULES
            .iter()
            .position(|module| module.id == id)
            .is_some_and(|index| self.selected[index])
    }

    pub fn is_selected_at(&self, index: usize) -> bool {
        self.selected.get(index).copied().unwrap_or(false)
    }

    pub fn effective_seconds(&self, index: usize) -> u64 {
        match MODULES.get(index) {
            Some(_) if index == STRESS_INDEX => u64::from(self.stress_minutes) * 60,
            Some(module) => module.seconds,
            None => 0,
        }
    }

    pub fn selected_count(&self) -> usize {
        self.selected.iter().filter(|selected| **selected).count()
    }

    pub fn total_seconds(&self) -> u64 {
        (0..MODULE_COUNT)
            .filter(|index| self.selected[*index])
            .map(|index| self.effective_seconds(index))
            .sum()
    }

    pub fn quick_seconds(&self) -> u64 {
        MODULES
            .iter()
            .filter(|module| module.quick)
            .map(|module| module.seconds)
            .sum()
    }

    pub fn full_seconds(&self) -> u64 {
        MODULES
            .iter()
            .enumerate()
            .map(|(index, _)| self.effective_seconds(index))
            .sum()
    }

    pub fn active_preset(&self) -> &'static str {
        if self.selected == quick_selection() {
            "quick"
        } else if self.selected == [true; MODULE_COUNT] {
            "full"
        } else {
            "custom"
        }
    }

    pub fn set_theme(&mut self, index: i32) -> bool {
        match index {
            0 => {
                self.dark = false;
                true
            }
            1 => {
                self.dark = true;
                true
            }
            _ => false,
        }
    }
}

fn quick_selection() -> [bool; MODULE_COUNT] {
    let mut selected = [false; MODULE_COUNT];
    for (index, module) in MODULES.iter().enumerate() {
        selected[index] = module.quick;
    }
    selected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_is_default_and_totals_121_seconds() {
        let state = AppState::default();
        assert_eq!(state.selected_count(), 6);
        assert_eq!(state.total_seconds(), 121);
        assert_eq!(state.quick_seconds(), 121);
        assert_eq!(state.active_preset(), "quick");
        assert!(!state.is_selected("stress"));
        assert!(state.is_selected("input"));
    }

    #[test]
    fn full_with_default_stress_totals_290_seconds() {
        let mut state = AppState::default();
        state.select_preset(Preset::Full);
        assert_eq!(state.selected_count(), MODULE_COUNT);
        assert_eq!(state.total_seconds(), 290);
        assert_eq!(state.active_preset(), "full");
    }

    #[test]
    fn stress_duration_changes_total_and_preserves_modules() {
        let mut state = AppState::default();
        state.select_preset(Preset::Full);
        assert!(state.set_stress_minutes(1));
        assert_eq!(state.total_seconds(), 230);
        assert!(state.set_stress_minutes(3));
        assert_eq!(state.total_seconds(), 350);
        assert_eq!(state.active_preset(), "full");
        assert!(!state.set_stress_minutes(0));
        assert!(!state.set_stress_minutes(4));
        assert_eq!(state.stress_minutes, 3);
    }

    #[test]
    fn manual_toggle_becomes_custom_and_quick_restores() {
        let mut state = AppState::default();
        assert!(state.toggle("screen"));
        assert_eq!(state.selected_count(), 5);
        assert_eq!(state.total_seconds(), 76);
        assert_eq!(state.active_preset(), "custom");
        assert!(state.toggle("stress"));
        assert_eq!(state.selected_count(), 6);
        assert_eq!(state.active_preset(), "custom");
        state.select_preset(Preset::Quick);
        assert_eq!(state.total_seconds(), 121);
        assert_eq!(state.active_preset(), "quick");
    }

    #[test]
    fn invalid_module_id_and_preset_index_are_ignored() {
        let mut state = AppState::default();
        assert!(!state.toggle("does-not-exist"));
        assert_eq!(AppState::preset_from_index(2), None);
        assert_eq!(AppState::preset_from_index(1), Some(Preset::Full));
        assert_eq!(state.total_seconds(), 121);
    }

    #[test]
    fn selecting_no_modules_totals_zero_and_is_custom() {
        let mut state = AppState::default();
        for module in MODULES.iter().filter(|module| module.quick) {
            assert!(state.toggle(module.id));
        }
        assert_eq!(state.selected_count(), 0);
        assert_eq!(state.total_seconds(), 0);
        assert_eq!(state.active_preset(), "custom");
    }
}
