//! Báo cáo Phase 5: model dùng chung cho UI, TXT, clipboard và PNG.

pub mod model;
pub mod png;
pub mod png_canvas;
pub mod png_image;
pub mod text;

pub use model::{ModuleView, ReportBundle, ReportMeta};

pub const REPORT_WIDTH: u32 = 1200;
pub const REPORT_HEIGHT: u32 = 1600;
