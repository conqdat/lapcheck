//! Chạy probe cổng kết nối ở thread nền và trả kết quả tự động.

use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::controller::Controller;
use crate::phase4::PortsResult;

pub(crate) struct PortsRuntime {
    pub rx: Receiver<Result<PortsResult, String>>,
}

impl Controller {
    pub(crate) fn enter_ports(&mut self) {
        let (tx, rx) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("lapcheck-ports".into())
            .spawn(move || {
                let _ = tx.send(crate::hardware::windows::ports::scan_ports());
            });
        self.ports = Some(PortsRuntime { rx });
        self.interactive.active = Some("ports");
        if let Some(app) = self.app.upgrade() {
            app.set_view(1);
        }
        self.refresh();
    }

    pub fn poll_ports(&mut self) {
        let outcome = if let Some(runtime) = &self.ports {
            match runtime.rx.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Disconnected) => Some(Err("ports probe stopped".to_string())),
                Err(TryRecvError::Empty) => None,
            }
        } else {
            None
        };
        if let Some(result) = outcome {
            self.ports = None;
            self.interactive.manual.ports = Some(result.unwrap_or_else(PortsResult::from_error));
            self.finish_interactive_test();
        }
    }
}
