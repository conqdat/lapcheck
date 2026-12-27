use nokhwa::Camera;
use nokhwa::pixel_format::RgbAFormat;
use nokhwa::utils::{ApiBackend, CameraIndex, RequestedFormat, RequestedFormatType};

pub struct CameraFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Mở camera, lấy một khung hình thử rồi đóng stream ngay.
pub fn capture_first_frame() -> Result<CameraFrame, String> {
    let cameras = nokhwa::query(ApiBackend::Auto).map_err(|error| error.to_string())?;
    if cameras.is_empty() {
        return Err("no camera device found".into());
    }
    let requested =
        RequestedFormat::new::<RgbAFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
    let mut camera = Camera::new(CameraIndex::Index(0), requested)
        .map_err(|error| format!("camera open failed: {error}"))?;
    let frame = camera
        .frame()
        .map_err(|error| format!("camera frame failed: {error}"))?;
    let image = frame
        .decode_image::<RgbAFormat>()
        .map_err(|error| format!("camera decode failed: {error}"))?;
    let (width, height) = image.dimensions();
    let rgba = image.into_raw();
    let _ = camera.stop_stream();
    Ok(CameraFrame {
        width,
        height,
        rgba,
    })
}
