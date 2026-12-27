use tiny_skia::Pixmap;

use super::png_canvas::Canvas;

/// Vẽ PNG RGBA (đã premultiply) vào Canvas, resample bilinear để icon sắc nét.
pub fn draw_png(
    canvas: &mut Canvas,
    bytes: &[u8],
    dest_x: i32,
    dest_y: i32,
    dest_w: u32,
    dest_h: u32,
) -> Result<(), String> {
    let source = Pixmap::decode_png(bytes)
        .map_err(|error| format!("không giải mã được icon nhúng: {error}"))?;
    let src_w = source.width() as f32;
    let src_h = source.height() as f32;
    let src = source.data();
    let out_w = canvas.pixmap.width() as i32;
    let out_h = canvas.pixmap.height() as i32;
    let dst = canvas.pixmap.data_mut();
    for y in 0..dest_h as i32 {
        let fy = ((y as f32 + 0.5) * src_h / dest_h as f32 - 0.5).clamp(0.0, src_h - 1.0);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(source.height() as usize - 1);
        let wy = fy - y0 as f32;
        let py = dest_y + y;
        if py < 0 || py >= out_h {
            continue;
        }
        for x in 0..dest_w as i32 {
            let fx = ((x as f32 + 0.5) * src_w / dest_w as f32 - 0.5).clamp(0.0, src_w - 1.0);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(source.width() as usize - 1);
            let wx = fx - x0 as f32;
            let px = dest_x + x;
            if px < 0 || px >= out_w {
                continue;
            }
            let at = |sx: usize, sy: usize, channel: usize| -> f32 {
                src[(sy * source.width() as usize + sx) * 4 + channel] as f32
            };
            let sample = |channel: usize| -> f32 {
                let top = at(x0, y0, channel) * (1.0 - wx) + at(x1, y0, channel) * wx;
                let bottom = at(x0, y1, channel) * (1.0 - wx) + at(x1, y1, channel) * wx;
                top * (1.0 - wy) + bottom * wy
            };
            let alpha = sample(3).round().clamp(0.0, 255.0) as u32;
            if alpha == 0 {
                continue;
            }
            let target = ((py as usize) * out_w as usize + px as usize) * 4;
            let inverse = 255 - alpha;
            for channel in 0..3 {
                let foreground = sample(channel).round().clamp(0.0, 255.0) as u32;
                dst[target + channel] = (foreground
                    + (dst[target + channel] as u32 * inverse + 127) / 255)
                    .min(255) as u8;
            }
            dst[target + 3] = 255;
        }
    }
    Ok(())
}
