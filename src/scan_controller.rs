//! Cầu nối giữa worker quét nền và Controller/UI Slint.

use std::sync::mpsc::{self, TryRecvError};

use slint::{ModelRc, VecModel};

use crate::AppWindow;
use crate::controller::Controller;
use crate::scan::spawn_scan;
use crate::scan_view::ScanView;

impl Controller {
    pub(crate) fn start_scan(&mut self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        if self.scan_rx.is_some() {
            // Một lần quét đang chạy: quay lại màn hình tiến trình thay vì mở trùng.
            app.set_view(1);
            return;
        }

        self.interactive.manual = crate::interactive::ManualResults::default();
        self.interactive.queue.clear();
        self.interactive.active = None;
        self.interactive.auto_after_scan = true;
        let scan = ScanView::for_selection(&self.state);
        let ids = scan.auto_ids();
        if ids.is_empty() {
            self.scan = Some(scan);
            self.scan_rx = None;
            app.set_view(1);
            self.maybe_start_auto_after_scan();
            return;
        }

        let (tx, rx) = mpsc::channel();
        spawn_scan(ids, tx);
        self.scan = Some(scan);
        self.scan_rx = Some(rx);
        app.set_view(1);
    }

    pub fn drain_scan_events(&mut self) {
        let mut events = Vec::new();
        let mut disconnected = false;
        if let Some(rx) = &self.scan_rx {
            loop {
                match rx.try_recv() {
                    Ok(event) => events.push(event),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if events.is_empty() && !disconnected {
            self.maybe_start_auto_after_scan();
            return;
        }

        if let Some(scan) = &mut self.scan {
            for event in events {
                scan.handle_event(event);
            }
            if disconnected && scan.running {
                scan.fail_unfinished("worker stopped");
            }
            if !scan.running {
                self.scan_rx = None;
            }
        }
        self.refresh();
        self.maybe_start_auto_after_scan();
    }

    pub fn is_scan_running(&self) -> bool {
        self.scan.as_ref().is_some_and(|scan| scan.running)
    }

    pub(crate) fn refresh_scan_ui(&self, app: &AppWindow) {
        let (left, right, percent, label) = match &self.scan {
            Some(scan) => {
                let (left, right) = scan.to_slint_items(&self.i18n, &self.interactive.manual);
                (
                    left,
                    right,
                    scan.progress_percent(),
                    scan.progress_label(&self.i18n),
                )
            }
            None => (Vec::new(), Vec::new(), 0, String::new()),
        };
        let needs_admin = left
            .iter()
            .chain(right.iter())
            .any(|item| item.status_kind == "needs_admin");
        app.set_scan_left_items(ModelRc::new(VecModel::from(left)));
        app.set_scan_right_items(ModelRc::new(VecModel::from(right)));
        app.set_scan_progress_percent(percent);
        app.set_scan_progress_label(label.into());
        app.set_scan_needs_admin(needs_admin);
    }
}
