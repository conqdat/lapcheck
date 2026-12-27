use std::sync::Arc;

use cosmic_text::fontdb::Source;
use cosmic_text::{
    Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent, Weight,
};
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

const FAMILY: &str = "Be Vietnam Pro";
pub const FONT_REGULAR: &[u8] = include_bytes!("../../assets/fonts/BeVietnamPro-Regular.ttf");
pub const FONT_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/BeVietnamPro-SemiBold.ttf");
pub const FONT_BOLD: &[u8] = include_bytes!("../../assets/fonts/BeVietnamPro-Bold.ttf");

const VIETNAMESE_SAMPLE: &str = "AÁÀẢÃẠĂẮẰẲẴẶÂẤẦẨẪẬBCDĐEÉÈẺẼẸÊẾỀỂỄỆGHIÍÌỈĨỊKLMNOÓÒỎÕỌÔỐỒỔỖỘƠỚỜỞỠỢPQRSTUÚÙỦŨỤƯỨỪỬỮỰVXYÝỲỶỸỴaáàảãạăắằẳẵặâấầẩẫậbcdđeéèẻẽẹêếềểễệghiíìỉĩịklmnoóòỏõọôốồổỗộơớờởỡợpqrstuúùủũụưứừửữựvxyýỳỷỹỵ0123456789 .,:;!?()[]{}%+-–—/•×";

#[derive(Clone, Copy)]
pub struct TextStyle {
    pub size: f32,
    pub line_height: f32,
    pub weight: u16,
    pub color: Color,
}

impl TextStyle {
    pub fn new(size: f32, weight: u16, color: Color) -> Self {
        Self {
            size,
            line_height: size * 1.36,
            weight,
            color,
        }
    }

    pub fn with_line_height(mut self, line_height: f32) -> Self {
        self.line_height = line_height;
        self
    }
}

pub fn validate_vietnamese_glyphs() -> Result<(), String> {
    for (name, data) in [
        ("Regular", FONT_REGULAR),
        ("SemiBold", FONT_SEMIBOLD),
        ("Bold", FONT_BOLD),
    ] {
        let face =
            ttf_parser::Face::parse(data, 0).map_err(|error| format!("font {name}: {error:?}"))?;
        for character in VIETNAMESE_SAMPLE.chars() {
            if face.glyph_index(character).is_none() {
                return Err(format!(
                    "font {name} thiếu glyph U+{:04X} ({character})",
                    character as u32
                ));
            }
        }
    }
    Ok(())
}

pub struct Canvas {
    pub pixmap: Pixmap,
    font_system: FontSystem,
    swash: SwashCache,
}

impl Canvas {
    pub fn new(width: u32, height: u32, background: Color) -> Result<Self, String> {
        validate_vietnamese_glyphs()?;
        let mut pixmap = Pixmap::new(width, height).ok_or("không tạo được pixmap báo cáo")?;
        pixmap.fill(background);
        let fonts: Vec<Source> = [FONT_REGULAR, FONT_SEMIBOLD, FONT_BOLD]
            .into_iter()
            .map(|data| {
                let source: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(data);
                Source::Binary(source)
            })
            .collect();
        Ok(Self {
            pixmap,
            font_system: FontSystem::new_with_fonts(fonts),
            swash: SwashCache::new(),
        })
    }

    pub fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        if let Some(rect) = Rect::from_xywh(x, y, width, height) {
            let mut paint = Paint::default();
            paint.set_color(color);
            self.pixmap
                .fill_rect(rect, &paint, Transform::identity(), None);
        }
    }

    pub fn rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        color: Color,
    ) {
        if let Some(path) = rounded_path(x, y, width, height, radius) {
            let mut paint = Paint::default();
            paint.set_color(color);
            self.pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    pub fn rounded_outline(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        color: Color,
        stroke_width: f32,
    ) {
        if let Some(path) = rounded_path(x, y, width, height, radius) {
            let mut paint = Paint::default();
            paint.set_color(color);
            paint.anti_alias = true;
            let stroke = Stroke {
                width: stroke_width,
                ..Stroke::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    /// Vẽ chữ đã shaping; trả về chiều cao thực tế đã dùng.
    pub fn text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        width: f32,
        style: TextStyle,
        max_lines: usize,
    ) -> f32 {
        if text.is_empty() || width <= 0.0 || max_lines == 0 {
            return 0.0;
        }
        let attrs = Attrs::new()
            .family(Family::Name(FAMILY))
            .weight(Weight(style.weight));
        let mut buffer = Buffer::new(
            &mut self.font_system,
            Metrics::new(style.size, style.line_height),
        );
        buffer.set_size(Some(width), None);
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.font_system, false);
        let mut used_lines = 0usize;
        let pixmap_width = self.pixmap.width() as i32;
        let pixmap_height = self.pixmap.height() as i32;
        let color = style.color;
        for run in buffer.layout_runs() {
            if used_lines >= max_lines {
                break;
            }
            used_lines += 1;
            for glyph in run.glyphs.iter() {
                // LayoutGlyph.y is relative to the baseline; line_y moves it
                // to the correct line inside this wrapped buffer.
                let physical = glyph.physical((x, y + run.line_y), 1.0);
                let Self {
                    pixmap,
                    font_system,
                    swash,
                } = self;
                if let Some(image) = swash.get_image(font_system, physical.cache_key).as_ref() {
                    if image.content != SwashContent::Mask {
                        continue;
                    }
                    let gx = physical.x + image.placement.left;
                    let gy = physical.y - image.placement.top;
                    let gw = image.placement.width as i32;
                    let gh = image.placement.height as i32;
                    for row in 0..gh {
                        let py = gy + row;
                        if py < 0 || py >= pixmap_height {
                            continue;
                        }
                        for col in 0..gw {
                            let px = gx + col;
                            if px < 0 || px >= pixmap_width {
                                continue;
                            }
                            let alpha = image.data[(row * gw + col) as usize];
                            blend_pixel(
                                pixmap.data_mut(),
                                pixmap_width as usize,
                                px as usize,
                                py as usize,
                                color,
                                alpha,
                            );
                        }
                    }
                }
            }
        }
        used_lines as f32 * style.line_height
    }

    pub fn measure(&mut self, text: &str, size: f32, weight: u16) -> f32 {
        let attrs = Attrs::new()
            .family(Family::Name(FAMILY))
            .weight(Weight(weight));
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(size, size * 1.36));
        buffer.set_size(None, None);
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.font_system, false);
        buffer
            .layout_runs()
            .map(|run| run.line_w)
            .fold(0.0f32, f32::max)
    }

    pub fn into_png(self) -> Result<Vec<u8>, String> {
        self.pixmap
            .encode_png()
            .map_err(|error| format!("không mã hoá được PNG: {error}"))
    }
}

fn rounded_path(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Option<Path> {
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let radius = radius.min(width / 2.0).min(height / 2.0).max(0.0);
    let mut builder = PathBuilder::new();
    builder.move_to(x + radius, y);
    builder.line_to(x + width - radius, y);
    builder.quad_to(x + width, y, x + width, y + radius);
    builder.line_to(x + width, y + height - radius);
    builder.quad_to(x + width, y + height, x + width - radius, y + height);
    builder.line_to(x + radius, y + height);
    builder.quad_to(x, y + height, x, y + height - radius);
    builder.line_to(x, y + radius);
    builder.quad_to(x, y, x + radius, y);
    builder.close();
    builder.finish()
}

fn blend_pixel(data: &mut [u8], width: usize, x: usize, y: usize, color: Color, alpha: u8) {
    let index = (y * width + x) * 4;
    if index + 3 >= data.len() || alpha == 0 {
        return;
    }
    let foreground = [
        (color.red() * 255.0).round() as u32,
        (color.green() * 255.0).round() as u32,
        (color.blue() * 255.0).round() as u32,
    ];
    let a = u32::from(alpha);
    let inverse = 255 - a;
    for channel in 0..3 {
        let blended =
            (foreground[channel] * a + u32::from(data[index + channel]) * inverse + 127) / 255;
        data[index + channel] = blended as u8;
    }
    data[index + 3] = 255;
}
