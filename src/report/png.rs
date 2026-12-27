use tiny_skia::Color;

use crate::i18n::I18n;
use crate::scoring::Status;

use super::model::{ReportBundle, redact_serial, serial_display, status_text};
use super::png_canvas::{Canvas, TextStyle};
use super::png_image::draw_png;
use super::text::{coverage_text, score_text, worst_text};
use super::{REPORT_HEIGHT, REPORT_WIDTH};

const MARGIN: f32 = 64.0;
const INNER: f32 = 1072.0;
const COL_GAP: f32 = 20.0;
const COL_W: f32 = (INNER - COL_GAP) / 2.0;
const BRAND_ICON: &[u8] = include_bytes!("../../ui/assets/brand/lapcheck-icon.png");

fn rgb(value: u32) -> Color {
    Color::from_rgba8(
        ((value >> 16) & 0xFF) as u8,
        ((value >> 8) & 0xFF) as u8,
        (value & 0xFF) as u8,
        255,
    )
}

fn ink() -> Color {
    rgb(0x142B27)
}
fn muted() -> Color {
    rgb(0x5E7088)
}
fn teal() -> Color {
    rgb(0x0C8E78)
}
fn border() -> Color {
    rgb(0xD8E4E0)
}
fn mint() -> Color {
    rgb(0xB8E4DB)
}
fn dark_card() -> Color {
    rgb(0x0B3B35)
}

fn status_colors(status: Status) -> (Color, Color) {
    match status {
        Status::Pass | Status::Info => (rgb(0x0C7A5F), rgb(0xD8F3EC)),
        Status::Warning | Status::NeedsAdmin => (rgb(0x9A5B00), rgb(0xFFF0CC)),
        Status::Critical => (rgb(0xA52217), rgb(0xFDE2E1)),
        Status::Na => (rgb(0x53657B), rgb(0xE9EEF4)),
        Status::Skipped => (rgb(0x67788C), rgb(0xEEF2F6)),
    }
}

fn text(
    canvas: &mut Canvas,
    value: &str,
    x: f32,
    y: f32,
    width: f32,
    size: f32,
    weight: u16,
    color: Color,
    max_lines: usize,
) -> f32 {
    canvas.text(
        value,
        x,
        y,
        width,
        TextStyle::new(size, weight, color),
        max_lines,
    )
}

fn pill(canvas: &mut Canvas, value: &str, x: f32, y: f32, fill: Color, color: Color) -> f32 {
    let width = (canvas.measure(value, 12.0, 700) + 26.0).max(76.0);
    canvas.rounded_rect(x, y, width, 28.0, 14.0, fill);
    text(
        canvas,
        value,
        x + 13.0,
        y + 4.0,
        width - 20.0,
        12.0,
        700,
        color,
        1,
    );
    width
}

fn status_pill(canvas: &mut Canvas, status: Status, value: &str, x: f32, y: f32) -> f32 {
    let (color, fill) = status_colors(status);
    pill(canvas, value, x, y, fill, color)
}

pub fn render_png(bundle: &ReportBundle, i18n: &I18n, masked: bool) -> Result<Vec<u8>, String> {
    // Bản sao đã khử serial thô trong mọi chuỗi được vẽ (kể cả short lẫn model).
    let mut sanitized;
    let bundle = if masked {
        sanitized = bundle.clone();
        let serial = sanitized.meta.serial.clone();
        let clean = |value: &mut String| {
            *value = redact_serial(value, serial.as_deref(), true);
        };
        clean(&mut sanitized.meta.model);
        clean(&mut sanitized.meta.os);
        for module in &mut sanitized.modules {
            clean(&mut module.title);
            clean(&mut module.short);
        }
        for step in &mut sanitized.next_steps {
            clean(step);
        }
        &sanitized
    } else {
        bundle
    };
    let mut canvas = Canvas::new(REPORT_WIDTH, REPORT_HEIGHT, rgb(0xF1F6F4))?;
    draw_header(&mut canvas, bundle, i18n);
    draw_identity(&mut canvas, bundle, i18n, masked);
    draw_score(&mut canvas, bundle, i18n);
    draw_modules(&mut canvas, bundle, i18n);
    draw_bottom(&mut canvas, bundle, i18n);
    draw_footer(&mut canvas, i18n);
    if canvas.pixmap.width() != REPORT_WIDTH || canvas.pixmap.height() != REPORT_HEIGHT {
        return Err("kích thước pixmap báo cáo không đúng 1200×1600".into());
    }
    canvas.into_png()
}

fn draw_header(canvas: &mut Canvas, bundle: &ReportBundle, i18n: &I18n) {
    canvas.rect(0.0, 0.0, 1200.0, 10.0, teal());
    let _ = draw_png(canvas, BRAND_ICON, 60, 44, 64, 64);
    let brand = i18n.t("report.png.brand");
    if let Some(accent) = brand.strip_prefix("Lap") {
        text(canvas, "Lap", 140.0, 43.0, 460.0, 29.0, 700, ink(), 1);
        let lap_width = canvas.measure("Lap", 29.0, 700);
        text(
            canvas,
            accent,
            140.0 + lap_width,
            43.0,
            460.0,
            29.0,
            700,
            teal(),
            1,
        );
    } else {
        text(canvas, &brand, 140.0, 43.0, 460.0, 29.0, 700, ink(), 1);
    }
    text(
        canvas,
        &i18n.t("report.png.headline"),
        140.0,
        82.0,
        520.0,
        16.0,
        600,
        muted(),
        1,
    );
    let generated = i18n.format("report.text.generated", &[("time", &bundle.generated_at)]);
    let width = canvas.measure(&generated, 14.0, 500);
    text(
        canvas,
        &generated,
        1136.0 - width,
        64.0,
        width + 6.0,
        14.0,
        500,
        muted(),
        1,
    );
}

fn draw_identity(canvas: &mut Canvas, bundle: &ReportBundle, i18n: &I18n, masked: bool) {
    let x = MARGIN;
    let y = 138.0;
    canvas.rounded_rect(x, y, INNER, 168.0, 22.0, Color::WHITE);
    canvas.rounded_outline(x, y, INNER, 168.0, 22.0, border(), 1.3);
    text(
        canvas,
        &i18n.t("report.png.device_label"),
        x + 32.0,
        y + 16.0,
        620.0,
        12.0,
        700,
        muted(),
        1,
    );
    text(
        canvas,
        &bundle.meta.model,
        x + 32.0,
        y + 37.0,
        650.0,
        25.0,
        700,
        ink(),
        1,
    );
    let os_line = i18n.format("report.png.os_line", &[("os", &bundle.meta.os)]);
    text(
        canvas,
        &os_line,
        x + 32.0,
        y + 81.0,
        660.0,
        15.5,
        500,
        muted(),
        1,
    );
    canvas.rect(x + 714.0, y + 22.0, 1.0, 124.0, border());
    let serial_x = x + 746.0;
    text(
        canvas,
        &i18n.t("report.png.serial_label"),
        serial_x,
        y + 16.0,
        300.0,
        12.0,
        700,
        muted(),
        1,
    );
    let serial = serial_display(bundle.meta.serial.as_deref(), masked);
    text(
        canvas,
        &serial,
        serial_x,
        y + 38.0,
        300.0,
        22.0,
        700,
        ink(),
        1,
    );
    if masked
        && bundle
            .meta
            .serial
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    {
        text(
            canvas,
            &i18n.t("report.png.masked"),
            serial_x,
            y + 78.0,
            290.0,
            13.0,
            500,
            muted(),
            1,
        );
    }
}

fn draw_score(canvas: &mut Canvas, bundle: &ReportBundle, i18n: &I18n) {
    let x = MARGIN;
    let y = 326.0;
    let height = 210.0;
    canvas.rounded_rect(x, y, INNER, height, 24.0, dark_card());
    text(
        canvas,
        &i18n.t("report.png.score_label"),
        x + 32.0,
        y + 22.0,
        360.0,
        12.5,
        700,
        mint(),
        1,
    );
    if let Some(score) = bundle.grade.score {
        let number = format!("{score:.1}");
        let number_width = canvas.measure(&number, 72.0, 700);
        text(
            canvas,
            &number,
            x + 32.0,
            y + 40.0,
            number_width + 12.0,
            72.0,
            700,
            Color::WHITE,
            1,
        );
        text(
            canvas,
            "/10",
            x + 42.0 + number_width,
            y + 76.0,
            100.0,
            25.0,
            600,
            mint(),
            1,
        );
    } else {
        text(
            canvas,
            &score_text(bundle, i18n),
            x + 32.0,
            y + 62.0,
            360.0,
            31.0,
            700,
            Color::WHITE,
            2,
        );
    }
    let worst_label = i18n.t("report.png.worst_label");
    text(
        canvas,
        &worst_label,
        x + 32.0,
        y + 148.0,
        240.0,
        13.5,
        500,
        mint(),
        1,
    );
    let label_width = canvas.measure(&worst_label, 13.5, 500);
    if let Some(worst) = bundle.grade.worst {
        status_pill(
            canvas,
            worst,
            &status_text(worst, i18n),
            x + 44.0 + label_width,
            y + 139.0,
        );
    } else {
        text(
            canvas,
            &worst_text(bundle, i18n),
            x + 44.0 + label_width,
            y + 143.0,
            200.0,
            14.0,
            600,
            Color::WHITE,
            1,
        );
    }
    canvas.rect(x + 422.0, y + 26.0, 1.0, height - 50.0, rgb(0x285950));
    let right = x + 456.0;
    let right_width = INNER - 488.0;
    text(
        canvas,
        &coverage_text(bundle, i18n),
        right,
        y + 30.0,
        right_width,
        26.0,
        700,
        Color::WHITE,
        1,
    );
    canvas.rounded_rect(right, y + 86.0, right_width, 12.0, 6.0, rgb(0x235046));
    let ratio = if bundle.grade.total_count == 0 {
        0.0
    } else {
        bundle.grade.covered_count as f32 / bundle.grade.total_count as f32
    };
    let filled = (right_width * ratio).max(if ratio > 0.0 { 12.0 } else { 0.0 });
    if filled > 0.0 {
        canvas.rounded_rect(right, y + 86.0, filled, 12.0, 6.0, rgb(0x43D3B0));
    }
    let scored_line = i18n.format(
        "report.png.scored_line",
        &[
            ("scored", &bundle.grade.scored_count.to_string()),
            ("total", &bundle.grade.total_count.to_string()),
        ],
    );
    text(
        canvas,
        &scored_line,
        right,
        y + 112.0,
        right_width,
        14.5,
        500,
        mint(),
        1,
    );
    if bundle.has_critical() {
        text(
            canvas,
            &i18n.t("report.png.critical_cap"),
            right,
            y + 148.0,
            right_width,
            15.5,
            700,
            rgb(0xFFB8AC),
            1,
        );
    } else if bundle.grade.score.is_none() {
        let hint = i18n.format(
            "report.png.insufficient_hint",
            &[(
                "minimum",
                &crate::scoring::ScoringConfig::embedded()
                    .min_scored_modules
                    .to_string(),
            )],
        );
        text(
            canvas,
            &hint,
            right,
            y + 148.0,
            right_width,
            14.5,
            600,
            rgb(0xF4D486),
            1,
        );
    } else if bundle.needs_admin() {
        text(
            canvas,
            &i18n.t("report.png.unscored_hint"),
            right,
            y + 148.0,
            right_width,
            14.5,
            500,
            mint(),
            1,
        );
    } else {
        text(
            canvas,
            &i18n.t("report.png.formula"),
            right,
            y + 148.0,
            right_width,
            13.5,
            500,
            mint(),
            1,
        );
    }
}

fn draw_modules(canvas: &mut Canvas, bundle: &ReportBundle, i18n: &I18n) {
    text(
        canvas,
        &i18n.t("report.png.modules_label"),
        MARGIN,
        551.0,
        500.0,
        16.0,
        700,
        ink(),
        1,
    );
    let hint = i18n.t("report.png.modules_hint");
    let width = canvas.measure(&hint, 13.0, 500);
    text(
        canvas,
        &hint,
        1136.0 - width,
        554.0,
        width + 4.0,
        13.0,
        500,
        muted(),
        1,
    );
    for (index, module) in bundle.modules.iter().take(9).enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = MARGIN + col as f32 * (COL_W + COL_GAP);
        let y = 584.0 + row as f32 * 96.0;
        canvas.rounded_rect(x, y, COL_W, 86.0, 16.0, Color::WHITE);
        canvas.rounded_outline(x, y, COL_W, 86.0, 16.0, border(), 1.2);
        let (status_color, _) = status_colors(module.assessment.status);
        canvas.rounded_rect(x + 1.0, y + 16.0, 5.0, 54.0, 2.5, status_color);
        let status_label = status_text(module.assessment.status, i18n);
        let pill_width = (canvas.measure(&status_label, 12.0, 700) + 26.0).max(76.0);
        status_pill(
            canvas,
            module.assessment.status,
            &status_label,
            x + COL_W - 16.0 - pill_width,
            y + 10.0,
        );
        text(
            canvas,
            &module.title,
            x + 22.0,
            y + 10.0,
            COL_W - 42.0 - pill_width,
            15.3,
            700,
            ink(),
            1,
        );
        text(
            canvas,
            &module.short,
            x + 22.0,
            y + 40.0,
            COL_W - 42.0,
            12.7,
            400,
            muted(),
            2,
        );
    }
    // Ô chú thích lấp khoảng trống còn lại của lưới 9 mục (cột phải, hàng cuối).
    let x = MARGIN + COL_W + COL_GAP;
    let y = 584.0 + 4.0 * 96.0;
    canvas.rounded_rect(x, y, COL_W, 86.0, 16.0, rgb(0xE3F1ED));
    let legend = i18n.format(
        "report.png.legend",
        &[(
            "minimum",
            &crate::scoring::ScoringConfig::embedded()
                .min_scored_modules
                .to_string(),
        )],
    );
    canvas.text(
        &legend,
        x + 22.0,
        y + 17.0,
        COL_W - 44.0,
        TextStyle::new(13.2, 600, ink()).with_line_height(19.0),
        2,
    );
}

fn draw_bottom(canvas: &mut Canvas, bundle: &ReportBundle, i18n: &I18n) {
    let y = 1074.0;
    let height = 412.0;
    for col in 0..2 {
        let x = MARGIN + col as f32 * (COL_W + COL_GAP);
        canvas.rounded_rect(x, y, COL_W, height, 20.0, Color::WHITE);
        canvas.rounded_outline(x, y, COL_W, height, 20.0, border(), 1.2);
    }
    let left = MARGIN;
    text(
        canvas,
        &i18n.t("report.png.unchecked_label"),
        left + 24.0,
        y + 19.0,
        COL_W - 48.0,
        15.5,
        700,
        ink(),
        1,
    );
    let unchecked = bundle.unchecked_modules();
    if unchecked.is_empty() {
        let all_done = i18n.format(
            "report.png.all_covered",
            &[("total", &bundle.grade.total_count.to_string())],
        );
        text(
            canvas,
            &all_done,
            left + 24.0,
            y + 70.0,
            COL_W - 48.0,
            18.0,
            700,
            teal(),
            2,
        );
    } else {
        let mut line_y = y + 54.0;
        for module in unchecked.iter().take(10) {
            let (status_color, _) = status_colors(module.assessment.status);
            canvas.rounded_rect(left + 25.0, line_y + 8.0, 8.0, 8.0, 4.0, status_color);
            let label = format!(
                "{} — {}",
                module.title,
                status_text(module.assessment.status, i18n)
            );
            text(
                canvas,
                &label,
                left + 42.0,
                line_y,
                COL_W - 62.0,
                13.5,
                500,
                ink(),
                1,
            );
            line_y += 26.0;
        }
        text(
            canvas,
            &i18n.t("report.png.unchecked_note"),
            left + 24.0,
            y + height - 36.0,
            COL_W - 48.0,
            12.5,
            500,
            muted(),
            1,
        );
    }
    let right = MARGIN + COL_W + COL_GAP;
    text(
        canvas,
        &i18n.t("report.png.next_label"),
        right + 24.0,
        y + 19.0,
        COL_W - 48.0,
        15.5,
        700,
        ink(),
        1,
    );
    let mut step_y = y + 55.0;
    let bottom_limit = y + height - 18.0;
    for (index, step) in bundle.next_steps.iter().enumerate() {
        let number = format!("{}.", index + 1);
        text(
            canvas,
            &number,
            right + 24.0,
            step_y,
            26.0,
            14.0,
            700,
            teal(),
            1,
        );
        let style = TextStyle::new(13.6, 400, ink()).with_line_height(18.5);
        let needed_lines = (step.chars().count() as f32 / 61.0)
            .ceil()
            .max(1.0)
            .min(3.0) as usize;
        if step_y + needed_lines as f32 * 18.5 > bottom_limit {
            break;
        }
        let used = canvas.text(step, right + 49.0, step_y, COL_W - 72.0, style, 3);
        step_y += used.max(18.5) + 7.0;
    }
}

fn draw_footer(canvas: &mut Canvas, i18n: &I18n) {
    text(
        canvas,
        &i18n.t("report.png.footer"),
        MARGIN,
        1508.0,
        INNER,
        12.8,
        600,
        muted(),
        1,
    );
    text(
        canvas,
        &i18n.t("report.png.footer2"),
        MARGIN,
        1533.0,
        INNER,
        12.2,
        400,
        muted(),
        1,
    );
    canvas.rect(0.0, 1590.0, 1200.0, 10.0, teal());
}
