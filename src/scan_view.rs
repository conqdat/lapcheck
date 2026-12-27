use crate::ScanItem;
use crate::app_state::{AppState, MODULES};
use crate::i18n::I18n;
use crate::interactive::ManualResults;
use crate::scan::{AutoScanResult, ScanEvent, is_auto_module};
use crate::scan_format::{format_manual, format_result};

#[derive(Debug)]
pub enum EntryState {
    Queued,
    Running,
    Done(Result<AutoScanResult, String>),
    Unavailable,
}

#[derive(Debug)]
pub struct ScanEntry {
    pub id: &'static str,
    pub state: EntryState,
}

#[derive(Debug)]
pub struct ScanView {
    pub entries: Vec<ScanEntry>,
    pub total_auto: usize,
    pub done_auto: usize,
    pub running: bool,
}

impl ScanView {
    pub fn for_selection(state: &AppState) -> Self {
        let mut entries = Vec::new();
        let mut total_auto = 0;
        for (index, module) in MODULES.iter().enumerate() {
            if !state.is_selected_at(index) {
                continue;
            }
            let auto = is_auto_module(module.id);
            if auto {
                total_auto += 1;
            }
            entries.push(ScanEntry {
                id: module.id,
                state: if auto {
                    EntryState::Queued
                } else {
                    EntryState::Unavailable
                },
            });
        }
        Self {
            entries,
            total_auto,
            done_auto: 0,
            running: total_auto > 0,
        }
    }

    pub fn auto_ids(&self) -> Vec<&'static str> {
        self.entries
            .iter()
            .filter(|entry| is_auto_module(entry.id))
            .map(|entry| entry.id)
            .collect()
    }

    pub fn handle_event(&mut self, event: ScanEvent) {
        match event {
            ScanEvent::Started(id) => {
                if let Some(entry) = self.entry_mut(id) {
                    if matches!(entry.state, EntryState::Queued) {
                        entry.state = EntryState::Running;
                    }
                }
            }
            ScanEvent::Finished(id, result) => {
                if let Some(entry) = self.entry_mut(id) {
                    let was_finished = matches!(entry.state, EntryState::Done(_));
                    entry.state = EntryState::Done(result);
                    if !was_finished {
                        self.done_auto += 1;
                    }
                }
            }
            ScanEvent::AllDone => self.running = false,
        }
    }

    fn entry_mut(&mut self, id: &str) -> Option<&mut ScanEntry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }

    pub fn fail_unfinished(&mut self, message: &str) {
        for entry in &mut self.entries {
            if is_auto_module(entry.id)
                && matches!(entry.state, EntryState::Queued | EntryState::Running)
            {
                entry.state = EntryState::Done(Err(message.to_string()));
                self.done_auto += 1;
            }
        }
        self.running = false;
    }

    pub fn progress_percent(&self) -> i32 {
        if self.total_auto == 0 {
            0
        } else {
            (self.done_auto as i32 * 100) / self.total_auto as i32
        }
    }

    pub fn progress_label(&self, i18n: &I18n) -> String {
        if self.total_auto == 0 {
            return i18n.t("scan.progress.none");
        }
        let key = if self.running {
            "scan.progress.running"
        } else {
            "scan.progress.done"
        };
        i18n.format(
            key,
            &[
                ("done", &self.done_auto.to_string()),
                ("total", &self.total_auto.to_string()),
            ],
        )
    }

    pub fn to_slint_items(
        &self,
        i18n: &I18n,
        manual: &ManualResults,
    ) -> (Vec<ScanItem>, Vec<ScanItem>) {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for (index, entry) in self.entries.iter().enumerate() {
            let title = i18n.t(&format!("modules.{}.title", entry.id));
            let mut actionable = false;
            let (status_kind, status_text, detail) = match &entry.state {
                EntryState::Queued => (
                    "queued",
                    i18n.t("scan.status.queued"),
                    i18n.t("scan.queued.detail"),
                ),
                EntryState::Running => (
                    "running",
                    i18n.t("scan.status.running"),
                    i18n.t("scan.running.detail"),
                ),
                EntryState::Unavailable => {
                    if let Some(display) = format_manual(entry.id, manual, i18n) {
                        (display.status_kind, display.status_text, display.detail)
                    } else if matches!(
                        entry.id,
                        "screen" | "input" | "av" | "stress" | "physical" | "ports"
                    ) {
                        actionable = entry.id == "av";
                        let detail_key = match entry.id {
                            "screen" => "scan.interactive.screen.detail",
                            "input" => "scan.interactive.input.detail",
                            "stress" => "scan.interactive.stress.detail",
                            "physical" => "scan.interactive.physical.detail",
                            "ports" => "scan.interactive.ports.detail",
                            _ => "scan.interactive.av.detail",
                        };
                        (
                            "unavailable",
                            i18n.t("scan.status.unavailable"),
                            i18n.t(detail_key),
                        )
                    } else {
                        (
                            "unavailable",
                            i18n.t("scan.status.unavailable"),
                            i18n.t("scan.unavailable.detail"),
                        )
                    }
                }
                EntryState::Done(result) => {
                    let display = format_result(entry.id, result, i18n);
                    (display.status_kind, display.status_text, display.detail)
                }
            };
            let action_label = if actionable {
                let action_key = match entry.id {
                    "screen" => "scan.interactive.screen.action",
                    "input" => "scan.interactive.input.action",
                    "stress" => "scan.interactive.stress.action",
                    "physical" => "scan.interactive.physical.action",
                    _ => "scan.interactive.av.action",
                };
                i18n.t(action_key)
            } else {
                String::new()
            };
            let item = ScanItem {
                id: entry.id.into(),
                title: title.into(),
                status_text: status_text.into(),
                status_kind: status_kind.into(),
                detail: detail.into(),
                actionable,
                action_label: action_label.into(),
            };
            if index % 2 == 0 {
                left.push(item);
            } else {
                right.push(item);
            }
        }
        (left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;

    #[test]
    fn default_quick_has_four_auto_and_two_unavailable() {
        let state = AppState::default();
        let scan = ScanView::for_selection(&state);
        assert_eq!(scan.total_auto, 4);
        assert_eq!(scan.done_auto, 0);
        assert!(scan.running);
        assert_eq!(scan.entries.len(), 6);
        assert_eq!(
            scan.auto_ids(),
            vec!["system", "battery", "storage", "devices"]
        );
        let i18n = I18n::new(Language::Vi);
        let (left, right) = scan.to_slint_items(&i18n, &ManualResults::default());
        assert_eq!(left.len() + right.len(), 6);
        assert!(
            left.iter()
                .chain(right.iter())
                .any(|item| item.status_kind == "unavailable")
        );
        assert!(
            left.iter()
                .chain(right.iter())
                .all(|item| item.status_text != "Pass")
        );
    }

    #[test]
    fn closed_worker_marks_unfinished_modules_as_error_and_complete() {
        let mut scan = ScanView::for_selection(&AppState::default());
        scan.fail_unfinished("worker stopped");
        assert!(!scan.running);
        assert_eq!(scan.done_auto, scan.total_auto);
        assert_eq!(scan.progress_percent(), 100);
        assert!(scan.entries.iter().filter(|e| is_auto_module(e.id)).all(|entry| {
            matches!(&entry.state, EntryState::Done(Err(message)) if message == "worker stopped")
        }));
    }
}
