use crate::i18n::I18n;
use crate::phase4::{PHYSICAL_COUNT, PhysicalAnswer, PhysicalResult};

use super::ScanDisplay;

pub const PHYSICAL_KEYS: [&str; PHYSICAL_COUNT] = [
    "hinge", "shell", "screws", "fan", "ports", "charger", "wireless",
];

pub fn format_physical(result: &PhysicalResult, i18n: &I18n) -> ScanDisplay {
    let names = |answer: PhysicalAnswer| -> Vec<String> {
        result
            .answers
            .iter()
            .enumerate()
            .filter(|(_, value)| **value == answer)
            .map(|(index, _)| i18n.t(&format!("physical.items.{}", PHYSICAL_KEYS[index])))
            .collect()
    };
    let passed = result
        .answers
        .iter()
        .filter(|answer| **answer == PhysicalAnswer::Pass)
        .count();
    let failed = names(PhysicalAnswer::Fail);
    let skipped = names(PhysicalAnswer::Skip);
    let complete = passed == PHYSICAL_COUNT;
    let kind = if !failed.is_empty() {
        "warning"
    } else if complete {
        "ok"
    } else {
        "na"
    };
    let text_key = if !failed.is_empty() {
        "scan.physical.status.fail"
    } else if complete {
        "scan.physical.status.pass"
    } else {
        "scan.physical.status.incomplete"
    };
    let mut detail = i18n.format(
        "scan.physical.detail",
        &[
            ("passed", &passed.to_string()),
            ("total", &PHYSICAL_COUNT.to_string()),
        ],
    );
    if !failed.is_empty() {
        detail.push('\n');
        detail.push_str(&i18n.format("scan.physical.failed", &[("names", &failed.join(", "))]));
    }
    if !skipped.is_empty() {
        detail.push('\n');
        detail.push_str(&i18n.format("scan.physical.skipped", &[("names", &skipped.join(", "))]));
    }
    ScanDisplay {
        status_kind: kind,
        status_text: i18n.t(text_key),
        detail,
    }
}
