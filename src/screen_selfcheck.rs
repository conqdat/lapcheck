//! Tự kiểm tra 6 màu: chụp frame app, phân tích pixel giữa màn hình và lưu PNG.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use slint::{Rgba8Pixel, SharedPixelBuffer};

pub const COLORS: [(&str, u8, u8, u8); 6] = [
    ("black", 0, 0, 0),
    ("white", 255, 255, 255),
    ("red", 255, 0, 0),
    ("green", 0, 255, 0),
    ("blue", 0, 0, 255),
    ("gray", 128, 128, 128),
];

#[derive(Clone, Debug, Serialize)]
pub struct ColorMetric {
    pub file: String,
    pub expected_rgb: [u8; 3],
    pub width: u32,
    pub height: u32,
    pub sample_pixels: u64,
    pub mismatch_pixels: u64,
    pub unique_colors: usize,
    pub match_percent: f64,
}

pub fn output_dir() -> Result<PathBuf, String> {
    let mut candidates = vec![std::env::temp_dir().join("lapcheck-screen-selfcheck")];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.insert(
            0,
            PathBuf::from(local)
                .join("LapCheck")
                .join("screen-selfcheck"),
        );
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("lapcheck-screen-selfcheck"));
        }
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    for base in candidates {
        let candidate = base.join(format!("run-{stamp}"));
        if fs::create_dir_all(&candidate).is_err() {
            continue;
        }
        let probe = candidate.join(".write-test");
        if fs::write(&probe, b"").is_err() {
            continue;
        }
        let _ = fs::remove_file(&probe);
        return Ok(candidate);
    }
    Err("no writable directory for screen screenshots".into())
}

pub fn analyze_and_save(
    buffer: &SharedPixelBuffer<Rgba8Pixel>,
    name: &str,
    index: usize,
    expected: (u8, u8, u8),
    dir: &Path,
) -> Result<ColorMetric, String> {
    let width = buffer.width();
    let height = buffer.height();
    if width < 100 || height < 100 {
        return Err("snapshot is too small".into());
    }
    let bytes = buffer.as_bytes();
    let stride = width as usize * 4;
    let x0 = width as usize * 10 / 100;
    let x1 = width as usize * 90 / 100;
    let y0 = height as usize * 15 / 100;
    let y1 = height as usize * 80 / 100;
    let wanted = [expected.0, expected.1, expected.2];
    let mut unique = HashSet::new();
    let mut mismatches = 0u64;
    let mut samples = 0u64;
    for y in y0..y1 {
        for x in x0..x1 {
            let offset = y * stride + x * 4;
            let rgb = [bytes[offset], bytes[offset + 1], bytes[offset + 2]];
            unique.insert((rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32);
            if rgb != wanted {
                mismatches += 1;
            }
            samples += 1;
        }
    }
    let file_name = format!("{:02}-{name}.png", index + 1);
    let path = dir.join(&file_name);
    let image = image::RgbaImage::from_raw(width, height, bytes.to_vec())
        .ok_or("could not build image from snapshot")?;
    image
        .save(&path)
        .map_err(|error| format!("screenshot save failed: {error}"))?;
    Ok(ColorMetric {
        file: file_name,
        expected_rgb: wanted,
        width,
        height,
        sample_pixels: samples,
        mismatch_pixels: mismatches,
        unique_colors: unique.len(),
        match_percent: if samples > 0 {
            100.0 * (samples - mismatches) as f64 / samples as f64
        } else {
            0.0
        },
    })
}

pub fn write_metrics(dir: &Path, metrics: &[ColorMetric]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(metrics).map_err(|error| error.to_string())?;
    fs::write(dir.join("metrics.json"), json + "\n").map_err(|error| error.to_string())
}

pub fn save_png(
    buffer: &SharedPixelBuffer<Rgba8Pixel>,
    file_name: &str,
    dir: &Path,
) -> Result<String, String> {
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let path = dir.join(file_name);
    let image =
        image::RgbaImage::from_raw(buffer.width(), buffer.height(), buffer.as_bytes().to_vec())
            .ok_or("could not build image from snapshot")?;
    image
        .save(&path)
        .map_err(|error| format!("screenshot save failed: {error}"))?;
    Ok(path.to_string_lossy().into_owned())
}
