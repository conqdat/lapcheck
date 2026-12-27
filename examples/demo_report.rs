//! Render a fully synthetic sample report without touching real hardware.
//!
//! Usage:
//!   cargo run --example demo_report -- docs/assets/screenshots

use std::fs;
use std::path::PathBuf;

use lapcheck::i18n::{I18n, Language};
use lapcheck::report::model::{ModuleView, ReportBundle, ReportMeta, mask_serial, weight_note};
use lapcheck::report::png::render_png;
use lapcheck::report::text::full_text;
use lapcheck::scoring::{Indicator, ModuleAssessment, ScoringConfig, Status};

const IDS: [&str; 9] = [
    "system", "battery", "storage", "devices", "screen", "input", "av", "stress", "ports",
];

fn assessed(id: &'static str, status: Status) -> ModuleAssessment {
    if matches!(status, Status::Skipped) {
        ModuleAssessment::unchecked(id, status)
    } else {
        ModuleAssessment::from_indicators(id, vec![Indicator::new("sample", status, "sample")])
    }
}

fn sample_bundle(i18n: &I18n, language: Language) -> ReportBundle {
    let config = ScoringConfig::embedded();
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
    let modules = IDS
        .iter()
        .zip(statuses)
        .map(|(id, status)| {
            let vi_short = match *id {
                "system" => "Không phát hiện MDM/Autopilot/Absolute",
                "battery" => "Pin 1: sức khỏe 55%",
                "storage" => "Ổ NVMe: sức khỏe 92% • lỗi media 0",
                "devices" => "42 thiết bị • 2 lỗi",
                "screen" => "Tự kiểm 6/6 màu đạt • 0 pixel lệch",
                "input" => "Đã thử 84/84 phím • 0 cảnh báo • 0 phím lỗi",
                "av" => "Loa: Đạt • Mic: Đạt • Camera: Chưa thử",
                "stress" => "Hiệu năng TB 60 giây cuối: 77.5% • Nhiệt ACPI: Cần quyền Admin",
                _ => "Không chọn kiểm tra trong lượt này.",
            };
            let en_short = match *id {
                "system" => "No MDM/Autopilot/Absolute detected",
                "battery" => "Battery 1: health 55%",
                "storage" => "NVMe drive: health 92% • media errors 0",
                "devices" => "42 devices • 2 errors",
                "screen" => "Self-check passed 6/6 colors • 0 mismatched pixels",
                "input" => "Tried 84/84 keys • 0 warnings • 0 failed keys",
                "av" => "Speaker: Pass • Mic: Pass • Camera: Not tested",
                "stress" => "Average performance, last 60s: 77.5% • ACPI: Admin required",
                _ => "Not selected for this run.",
            };
            let short = if language == Language::Vi { vi_short } else { en_short };
            let detail = if language == Language::Vi {
                format!("Dữ liệu mẫu cho {id} — dùng để kiểm tra bố cục báo cáo, không phải kết quả máy thật.")
            } else {
                format!("Sample data for {id} — report layout check only, not a real machine result.")
            };
            ModuleView {
                assessment: assessed(id, status),
                title: i18n.t(&format!("modules.{id}.title")),
                short: short.into(),
                detail,
                todo: if status == Status::Pass || status == Status::Info {
                    String::new()
                } else {
                    i18n.t("report.todo.item.warning.generic")
                },
                weight_note: weight_note(config.weight(id), status.is_measured(), i18n),
            }
        })
        .collect();
    ReportBundle::from_parts(
        ReportMeta {
            model: "DemoBook 14 (sample data)".into(),
            os: "Windows 11 Pro (sample)".into(),
            serial: Some("DEMO12345678".into()),
            checked_at: "01/01/2026 09:00".into(),
        },
        modules,
        &config,
        i18n,
        "01/01/2026 09:05".into(),
    )
}

fn main() {
    let out_dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    fs::create_dir_all(&out_dir).expect("create output directory");
    for (language, suffix) in [(Language::Vi, "vi"), (Language::En, "en")] {
        let i18n = I18n::new(language);
        let bundle = sample_bundle(&i18n, language);
        assert_eq!(bundle.grade.scored_count, 6);
        assert_eq!(bundle.grade.covered_count, 7);
        assert_eq!(bundle.grade.score, Some(4.0));
        let png = render_png(&bundle, &i18n, true).expect("render sample PNG");
        let image = image::load_from_memory(&png).expect("decode sample PNG");
        assert_eq!((image.width(), image.height()), (1200, 1600));
        let png_path = out_dir.join(format!("report-sample-{suffix}.png"));
        fs::write(&png_path, &png).expect("write sample PNG");
        let text = full_text(&bundle, &i18n, true);
        assert!(!text.contains("DEMO12345678"));
        assert!(text.contains("••••••5678"));
        let txt_path = out_dir.join(format!("report-sample-{suffix}.txt"));
        fs::write(&txt_path, &text).expect("write sample TXT");
        println!("wrote {} ({} bytes)", png_path.display(), png.len());
        assert_eq!(mask_serial("DEMO12345678"), "••••••5678");
    }
}
