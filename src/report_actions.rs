//! Hành động trên màn hình báo cáo: quay lại, đổi che serial, Copy, lưu PNG/TXT, mở AV.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Weak;

use crate::AppWindow;
use crate::controller::{Controller, update};
use crate::report::png::render_png;
use crate::report::text::{full_text, summary_compact};

impl Controller {
    fn report_back_results(&mut self) {
        if let Some(app) = self.app.upgrade() {
            app.set_view(1);
        }
        self.refresh();
    }

    fn report_toggle_mask(&mut self, value: bool) {
        if let Some(runtime) = &mut self.report {
            runtime.mask_serial = value;
            runtime.feedback.clear();
        }
        self.refresh();
    }

    fn report_copy(&mut self) {
        let outcome = self.report.as_ref().map(|runtime| {
            let text = summary_compact(&runtime.bundle, &self.i18n, runtime.mask_serial);
            arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(text))
        });
        let feedback = match outcome {
            Some(Ok(())) => self.i18n.t("report.feedback.copied"),
            Some(Err(error)) => self.i18n.format(
                "report.feedback.copy_error",
                &[("message", &error.to_string())],
            ),
            None => return,
        };
        if let Some(runtime) = &mut self.report {
            runtime.feedback = feedback;
        }
        self.refresh();
    }

    fn report_export(&mut self, kind: i32) {
        let Some(runtime) = &self.report else {
            return;
        };
        let (ext, bytes, dialog_title) = match kind {
            0 => match render_png(&runtime.bundle, &self.i18n, runtime.mask_serial) {
                Ok(bytes) => ("png", bytes, self.i18n.t("report.dialog.png")),
                Err(error) => {
                    if let Some(runtime) = &mut self.report {
                        runtime.feedback = self
                            .i18n
                            .format("report.feedback.render_error", &[("message", &error)]);
                    }
                    self.refresh();
                    return;
                }
            },
            _ => (
                "txt",
                full_text(&runtime.bundle, &self.i18n, runtime.mask_serial).into_bytes(),
                self.i18n.t("report.dialog.txt"),
            ),
        };
        let timestamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
        let file_name = format!("LapCheck-{timestamp}.{ext}");
        let Some(path) = rfd::FileDialog::new()
            .set_title(dialog_title)
            .set_file_name(&file_name)
            .add_filter(ext.to_ascii_uppercase(), &[ext])
            .save_file()
        else {
            return;
        };
        let path = ensure_extension(path, ext);
        let feedback = match fs::write(&path, bytes) {
            Ok(()) => self.i18n.format(
                "report.feedback.saved",
                &[("path", &path.to_string_lossy())],
            ),
            Err(error) => self.i18n.format(
                "report.feedback.save_error",
                &[("message", &error.to_string())],
            ),
        };
        if let Some(runtime) = &mut self.report {
            runtime.feedback = feedback;
        }
        self.refresh();
    }

    fn report_check_av(&mut self) {
        self.start_manual_item("av".into());
    }
}

fn ensure_extension(path: PathBuf, ext: &str) -> PathBuf {
    let matches = Path::new(&path)
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(ext));
    if matches {
        path
    } else {
        PathBuf::from(format!("{}.{}", path.display(), ext))
    }
}

pub(crate) fn register_report_callbacks(weak: &Weak<RefCell<Controller>>, app: &AppWindow) {
    let w = weak.clone();
    app.on_open_report(move || update(&w, |controller| controller.show_report()));
    let w = weak.clone();
    app.on_report_back_results(move || update(&w, |controller| controller.report_back_results()));
    let w = weak.clone();
    app.on_report_toggle_mask(move |value| {
        update(&w, |controller| controller.report_toggle_mask(value));
    });
    let w = weak.clone();
    app.on_report_copy(move || update(&w, |controller| controller.report_copy()));
    let w = weak.clone();
    app.on_report_export(move |kind| {
        update(&w, |controller| controller.report_export(kind));
    });
    let w = weak.clone();
    app.on_report_check_av(move || update(&w, |controller| controller.report_check_av()));
}

#[cfg(test)]
mod tests {
    use super::ensure_extension;

    #[test]
    fn export_extension_is_appended_only_when_missing_or_different() {
        assert_eq!(
            ensure_extension("report".into(), "png"),
            std::path::PathBuf::from("report.png")
        );
        assert_eq!(
            ensure_extension("report.PNG".into(), "png"),
            std::path::PathBuf::from("report.PNG")
        );
        assert_eq!(
            ensure_extension("report.txt".into(), "png"),
            std::path::PathBuf::from("report.txt.png")
        );
    }
}
