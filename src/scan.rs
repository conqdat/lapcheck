//! Chạy quét tự động trên thread nền, mỗi module có timeout riêng.

use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

use crate::hardware::probe::Probe;
use crate::hardware::windows::battery::{self, BatteryReport};
use crate::hardware::windows::devices::{self, DevicesReport};
use crate::hardware::windows::enterprise::{self, EnterpriseInfo};
use crate::hardware::windows::storage::{self, StorageReport};
use crate::hardware::windows::system::{self, SystemInfo};

pub const AUTO_MODULE_IDS: [&str; 4] = ["system", "battery", "storage", "devices"];
pub const MODULE_TIMEOUT: Duration = Duration::from_secs(20);
pub const TIMEOUT_ERROR: &str = "timeout";

pub fn is_auto_module(id: &str) -> bool {
    AUTO_MODULE_IDS.contains(&id)
}

#[derive(Debug)]
pub enum AutoScanResult {
    System {
        info: Probe<SystemInfo>,
        enterprise: Probe<EnterpriseInfo>,
    },
    Battery(Probe<BatteryReport>),
    Storage(Probe<StorageReport>),
    Devices(Probe<DevicesReport>),
}

#[derive(Debug)]
pub enum ScanEvent {
    Started(&'static str),
    Finished(&'static str, Result<AutoScanResult, String>),
    AllDone,
}

/// Mỗi module chạy trong thread riêng để COM/WMI được khởi tạo đúng thread
/// sử dụng. Thread điều phối chờ tối đa `MODULE_TIMEOUT` cho từng module.
pub fn spawn_scan(ids: Vec<&'static str>, sender: Sender<ScanEvent>) {
    let _ = thread::Builder::new()
        .name("lapcheck-auto-scan".into())
        .spawn(move || {
            for id in ids {
                let _ = sender.send(ScanEvent::Started(id));
                let result = run_with_timeout(id);
                let _ = sender.send(ScanEvent::Finished(id, result));
            }
            let _ = sender.send(ScanEvent::AllDone);
        });
}

fn run_with_timeout(id: &'static str) -> Result<AutoScanResult, String> {
    let (tx, rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name(format!("lapcheck-scan-{id}"))
        .spawn(move || {
            let outcome = match id {
                "system" => AutoScanResult::System {
                    info: system::collect(),
                    enterprise: enterprise::collect(),
                },
                "battery" => AutoScanResult::Battery(battery::collect()),
                "storage" => AutoScanResult::Storage(storage::collect()),
                "devices" => AutoScanResult::Devices(devices::collect()),
                _ => return,
            };
            let _ = tx.send(outcome);
        });
    if spawned.is_err() {
        return Err("worker thread could not start".into());
    }
    match rx.recv_timeout(MODULE_TIMEOUT) {
        Ok(outcome) => Ok(outcome),
        Err(_) => Err(TIMEOUT_ERROR.into()),
    }
}
