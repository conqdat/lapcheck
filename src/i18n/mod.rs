use std::collections::HashMap;

const VI_JSON: &str = include_str!("vi.json");
const EN_JSON: &str = include_str!("en.json");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Vi,
    En,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }

    pub fn from_index(index: i32) -> Option<Self> {
        match index {
            0 => Some(Self::Vi),
            1 => Some(Self::En),
            _ => None,
        }
    }
}

pub struct I18n {
    language: Language,
    strings: HashMap<String, String>,
}

impl I18n {
    pub fn new(language: Language) -> Self {
        let source = match language {
            Language::Vi => VI_JSON,
            Language::En => EN_JSON,
        };
        let strings = serde_json::from_str(source).unwrap_or_default();
        Self { language, strings }
    }

    pub fn t(&self, key: &str) -> String {
        self.strings
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    pub fn format(&self, key: &str, replacements: &[(&str, &str)]) -> String {
        let mut output = self.t(key);
        for (name, value) in replacements {
            output = output.replace(&format!("{{{name}}}"), value);
        }
        output
    }

    pub fn seconds(&self, total: u64) -> String {
        format!("{total} {}", self.seconds_unit(total))
    }

    pub fn seconds_unit(&self, total: u64) -> String {
        let key = if self.language == Language::En && total == 1 {
            "time.unit.second"
        } else {
            "time.unit.seconds"
        };
        self.t(key)
    }

    pub fn minutes(&self, minutes: u8) -> String {
        let key = if self.language == Language::En && minutes == 1 {
            "time.minute"
        } else {
            "time.minutes"
        };
        self.format(key, &[("n", &minutes.to_string())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_catalogues_parse_and_cover_required_keys() {
        let required = [
            "app.title",
            "hero.title",
            "start.label",
            "wizard.back",
            "kind.auto",
            "preset.quick",
        ];
        for language in [Language::Vi, Language::En] {
            let i18n = I18n::new(language);
            for key in required {
                let value = i18n.t(key);
                assert!(
                    i18n.strings.contains_key(key) && !value.is_empty(),
                    "missing or empty {key} for {language:?}"
                );
            }
        }
    }

    #[test]
    fn formats_time_and_placeholders() {
        let vi = I18n::new(Language::Vi);
        let en = I18n::new(Language::En);
        assert_eq!(vi.seconds(121), "121 giây");
        assert_eq!(en.seconds(1), "1 second");
        assert_eq!(en.seconds(5), "5 seconds");
        assert_eq!(vi.minutes(2), "2 phút");
        assert_eq!(en.minutes(1), "1 minute");
        assert_eq!(en.minutes(3), "3 minutes");
        assert_eq!(
            vi.format("summary.selected", &[("selected", "5"), ("total", "9")]),
            "Đã chọn 5/9 mục"
        );
        assert_eq!(
            en.format("card.meta", &[("count", "9"), ("time", "346 seconds")]),
            "9 modules • 346 seconds"
        );
    }

    #[test]
    fn window_title_is_lapcheck_in_both_languages() {
        for language in [Language::Vi, Language::En] {
            assert_eq!(I18n::new(language).t("window.title"), "LapCheck");
        }
    }

    #[test]
    fn visible_branding_is_lapcheck_in_both_languages() {
        for language in [Language::Vi, Language::En] {
            let i18n = I18n::new(language);
            assert_eq!(i18n.t("app.title"), "LapCheck");
            assert_eq!(i18n.t("report.png.brand"), "LapCheck");
            assert!(i18n.t("report.copy.header").starts_with("LapCheck"));
            assert!(i18n.t("report.text.title").starts_with("LAPCHECK"));
            assert!(i18n.t("report.png.footer").starts_with("LapCheck"));
        }
    }

    #[test]
    fn catalogues_have_identical_keys_and_all_module_strings() {
        let vi = I18n::new(Language::Vi);
        let en = I18n::new(Language::En);
        let mut vi_keys: Vec<&String> = vi.strings.keys().collect();
        let mut en_keys: Vec<&String> = en.strings.keys().collect();
        vi_keys.sort();
        en_keys.sort();
        assert_eq!(vi_keys, en_keys);
        assert!(!vi.strings.is_empty());

        for module in crate::app_state::MODULES {
            for suffix in ["title", "subtitle"] {
                let key = format!("modules.{}.{suffix}", module.id);
                assert!(!vi.t(&key).is_empty(), "missing {key}");
            }
            assert!(!vi.t(module.kind.i18n_key()).is_empty());
        }
        for key in ["stress.option.1", "stress.option.2", "stress.option.3"] {
            assert!(!vi.t(key).is_empty());
        }
    }
}
