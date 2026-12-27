use crate::AppWindow;
use crate::i18n::I18n;

pub fn apply_static_texts(app: &AppWindow, i18n: &I18n) {
    app.set_app_name(i18n.t("app.title").into());
    app.set_app_tagline(i18n.t("app.tagline").into());
    app.set_window_title(i18n.t("window.title").into());
    app.set_hero_title(i18n.t("hero.title").into());
    app.set_hero_subtitle(i18n.t("hero.subtitle").into());
    app.set_quick_title(i18n.t("quick.title").into());
    app.set_quick_desc(i18n.t("quick.desc").into());
    app.set_full_title(i18n.t("full.title").into());
    app.set_full_desc(i18n.t("full.desc").into());
    app.set_section_modules_title(i18n.t("section.modules.title").into());
    app.set_section_modules_hint(i18n.t("section.modules.hint").into());
    app.set_summary_title(i18n.t("summary.title").into());
    app.set_summary_time_caption(i18n.t("summary.time-caption").into());
    app.set_stress_title(i18n.t("stress.title").into());
    app.set_stress_hint(i18n.t("stress.hint").into());
    app.set_stress_option_1(i18n.t("stress.option.1").into());
    app.set_stress_option_2(i18n.t("stress.option.2").into());
    app.set_stress_option_3(i18n.t("stress.option.3").into());
    app.set_start_label(i18n.t("start.label").into());
    app.set_start_note(i18n.t("start.note").into());
    app.set_footer_text(i18n.t("footer.text").into());
    app.set_theme_light(i18n.t("theme.light").into());
    app.set_theme_dark(i18n.t("theme.dark").into());
    app.set_lang_vi(i18n.t("lang.vi").into());
    app.set_lang_en(i18n.t("lang.en").into());
    app.set_fullscreen_label(i18n.t("window.fullscreen").into());
    app.set_exit_fullscreen_label(i18n.t("window.exit-fullscreen").into());
    app.set_wizard_title(i18n.t("wizard.title").into());
    app.set_wizard_subtitle(i18n.t("wizard.subtitle").into());
    app.set_wizard_back(i18n.t("wizard.back").into());
    app.set_admin_relaunch_label(i18n.t("scan.admin.relaunch").into());
}

pub fn friendly_time(total: u64, i18n: &I18n) -> String {
    if total == 0 {
        return i18n.t("time.zero");
    }
    if total < 60 {
        return i18n.t("time.under-minute");
    }
    let minutes = ((total + 30) / 60).max(1);
    if minutes == 1 {
        i18n.t("time.about-minute")
    } else {
        i18n.format("time.about-minutes", &[("n", &minutes.to_string())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;

    #[test]
    fn friendly_time_is_rounded_and_localized() {
        let vi = I18n::new(Language::Vi);
        let en = I18n::new(Language::En);
        assert_eq!(friendly_time(0, &vi), "Chưa chọn mục nào");
        assert_eq!(friendly_time(45, &vi), "Dưới 1 phút");
        assert_eq!(friendly_time(121, &vi), "Khoảng 2 phút");
        assert_eq!(friendly_time(286, &en), "About 5 minutes");
        assert_eq!(friendly_time(346, &en), "About 6 minutes");
        assert_eq!(friendly_time(60, &en), "About 1 minute");
    }
}
