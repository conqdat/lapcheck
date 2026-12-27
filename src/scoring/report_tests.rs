use super::*;
use crate::report::model::{ModuleView, ReportBundle, ReportMeta};
use crate::report::png::render_png;
use crate::report::png_canvas::validate_vietnamese_glyphs;
use crate::report::text::{full_text, summary_compact};

fn sample_bundle(i18n: &I18n, serial: &str) -> ReportBundle {
    let statuses = [
        Status::Info,
        Status::Critical,
        Status::Pass,
        Status::Warning,
        Status::Pass,
        Status::Pass,
        Status::NeedsAdmin,
        Status::Warning,
        Status::Skipped,
    ];
    let config = ScoringConfig::embedded();
    let modules = IDS
        .iter()
        .zip(statuses)
        .map(|(id, status)| {
            let assessment = assessed(id, status);
            let short = match *id {
                "battery" => "Pin 1: sức khỏe 55%".to_string(),
                "storage" => "Ổ NVMe: sức khỏe 92% • lỗi media 0".to_string(),
                "stress" => {
                    "Hiệu năng TB 60 giây cuối: 77,5% • Nhiệt ACPI: Cần quyền Admin".to_string()
                }
                "av" => "Loa: Đạt • Mic: Đạt • Camera: Chưa thử".to_string(),
                "system" => "Không phát hiện MDM/Autopilot/Absolute • S/N PF4X12345678".to_string(),
                _ => "Đã kiểm tra đầy đủ dữ liệu trên máy.".to_string(),
            };
            ModuleView {
                assessment,
                title: i18n.t(&format!("modules.{id}.title")),
                short,
                detail: format!(
                    "Chi tiết kiểm tra cho {id}: S/N PF4X12345678 — dữ liệu mẫu có dấu tiếng Việt."
                ),
                todo: i18n.t("report.todo.item.warning.generic"),
                weight_note: crate::report::model::weight_note(
                    config.weight(id),
                    status.is_measured(),
                    i18n,
                ),
            }
        })
        .collect();
    let meta = ReportMeta {
        model: "LENOVO 21VR ThinkBook 14 G8+ AHP".into(),
        os: "Windows 11 Pro".into(),
        serial: Some(serial.into()),
        checked_at: "25/12/2026 15:00".into(),
    };
    ReportBundle::from_parts(meta, modules, &config, i18n, "25/12/2026 15:05".into())
}

#[test]
fn sample_grade_has_critical_cap_coverage_and_unscored_needs_admin() {
    let i18n = I18n::new(Language::Vi);
    let bundle = sample_bundle(&i18n, "PF4X12345678");
    assert_eq!(bundle.grade.scored_count, 6);
    assert_eq!(bundle.grade.covered_count, 7);
    assert_eq!(bundle.grade.total_count, 9);
    assert_eq!(bundle.grade.score, Some(4.0));
    assert!(bundle.grade.capped_by_critical);
    assert!(bundle.has_critical());
    assert!(bundle.needs_admin());
    let av = bundle
        .modules
        .iter()
        .find(|m| m.assessment.id == "av")
        .unwrap();
    assert_eq!(av.assessment.status, Status::NeedsAdmin);
    assert!(!av.assessment.included);
    assert!(
        !bundle
            .unchecked_modules()
            .iter()
            .any(|m| m.assessment.id == "battery")
    );
    assert!(
        bundle
            .unchecked_modules()
            .iter()
            .any(|m| m.assessment.id == "av")
    );
    assert!(bundle.next_steps.iter().any(|step| step.contains("Admin")));
    assert!(bundle.next_steps.iter().any(|step| step.contains("BIOS")));
    assert!(
        bundle
            .next_steps
            .iter()
            .any(|step| step.contains("reset Windows"))
    );
}

#[test]
fn serial_mask_is_applied_to_txt_and_copy_but_can_be_turned_off() {
    let i18n = I18n::new(Language::Vi);
    let bundle = sample_bundle(&i18n, "PF4X12345678");
    let masked_full = full_text(&bundle, &i18n, true);
    let masked_copy = summary_compact(&bundle, &i18n, true);
    assert!(masked_full.contains("••••••5678"));
    assert!(masked_full.contains("Đã kiểm 7/9 mục"));
    assert!(masked_full.contains("Cần quyền Admin"));
    assert!(masked_full.contains("Chưa kiểm tra"));
    assert!(masked_full.contains("MỤC CHƯA KIỂM TRA"));
    assert!(masked_full.contains("VIỆC CẦN LÀM TIẾP"));
    assert!(masked_full.contains("Nghiêm trọng"));
    assert!(masked_copy.contains("4.0/10"));
    assert!(masked_copy.contains("Đã kiểm 7/9 mục"));
    assert!(masked_copy.contains("Chưa kiểm đủ"));
    assert!(masked_copy.len() < masked_full.len());
    assert!(!masked_full.contains("PF4X12345678"));
    assert!(!masked_copy.contains("PF4X12345678"));
    assert!(full_text(&bundle, &i18n, false).contains("PF4X12345678"));
    assert!(summary_compact(&bundle, &i18n, false).contains("PF4X12345678"));
    assert_eq!(crate::report::model::mask_serial("AB12"), "••••");
    assert_eq!(crate::report::model::mask_serial("AB123"), "••••••B123");
}

#[test]
fn embedded_fonts_cover_all_vietnamese_glyphs_used_in_report() {
    validate_vietnamese_glyphs().expect("Be Vietnam Pro phải có đủ glyph tiếng Việt");
    assert!(super::super::super::report::png_canvas::FONT_REGULAR.len() > 100_000);
}

#[test]
fn png_is_exactly_1200_by_1600_for_vietnamese_and_english() {
    for language in [Language::Vi, Language::En] {
        let i18n = I18n::new(language);
        let bundle = sample_bundle(&i18n, "PF4X12345678");
        let bytes = render_png(&bundle, &i18n, true).expect("render PNG");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let image = image::load_from_memory(&bytes).expect("decode PNG");
        assert_eq!(image.width(), 1200);
        assert_eq!(image.height(), 1600);
        let rgb = image.to_rgb8();
        let mut distinct = std::collections::BTreeSet::new();
        for y in (0..1600).step_by(13) {
            for x in (0..1200).step_by(13) {
                let pixel = rgb.get_pixel(x, y);
                distinct.insert((pixel[0], pixel[1], pixel[2]));
            }
        }
        assert!(
            distinct.len() > 20,
            "PNG {language:?} looks blank: {} colours",
            distinct.len()
        );
    }
}

#[test]
fn png_changes_when_serial_masking_changes() {
    let i18n = I18n::new(Language::Vi);
    let bundle = sample_bundle(&i18n, "PF4X12345678");
    let masked = render_png(&bundle, &i18n, true).expect("masked PNG");
    let plain = render_png(&bundle, &i18n, false).expect("plain PNG");
    assert_ne!(masked, plain);
}

#[test]
fn insufficient_bundle_uses_no_numeric_score_and_lists_next_steps() {
    let i18n = I18n::new(Language::Vi);
    let bundle = evaluate(
        None,
        &ManualResults::default(),
        &ScoringConfig::embedded(),
        &i18n,
        "25/12/2026 15:00".into(),
        "25/12/2026 15:00".into(),
    );
    let text = full_text(&bundle, &i18n, true);
    assert!(text.contains("Chưa đủ dữ liệu"));
    assert!(text.contains("Đã kiểm 0/9 mục"));
    assert!(!text.contains("Điểm: 0.0/10"));
    assert!(text.contains("Cần tối thiểu 3 mục có điểm"));
    let bytes = render_png(&bundle, &i18n, true).expect("insufficient PNG");
    let image = image::load_from_memory(&bytes).expect("decode PNG");
    assert_eq!((image.width(), image.height()), (1200, 1600));
}
