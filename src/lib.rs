slint::include_modules!();

pub mod admin;
pub mod app_state;
pub mod av_refresh;
pub mod controller;
pub mod hardware;
pub mod i18n;
pub mod input_layout;
pub mod interactive;
pub mod interactive_av;
pub mod interactive_av_controller;
pub mod interactive_controller;
pub mod interactive_input;
pub mod interactive_input_controller;
pub mod media_audio;
pub mod phase4;
pub mod physical_controller;
pub mod ports_controller;
pub mod report;
mod report_actions;
pub mod report_controller;
pub mod scan;
pub mod scan_controller;
pub mod scan_format;
pub mod scan_view;
pub mod scoring;
pub mod screen_auto;
pub mod screen_selfcheck;
pub mod stress_controller;
pub mod stress_test;
pub mod ui_text;

pub fn run_app() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let _controller = controller::attach(&app);
    app.run()
}
