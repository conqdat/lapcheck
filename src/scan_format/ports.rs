use crate::i18n::I18n;
use crate::phase4::PortsResult;

use super::ScanDisplay;

pub fn format_ports(result: &PortsResult, i18n: &I18n) -> ScanDisplay {
    if let Some(error) = &result.error {
        return ScanDisplay {
            status_kind: "error",
            status_text: i18n.t("scan.status.error"),
            detail: i18n.format("scan.ports.error", &[("message", error)]),
        };
    }
    let ac = match result.ac_online {
        Some(true) => i18n.t("scan.ports.ac_online"),
        Some(false) => i18n.t("scan.ports.ac_offline"),
        None => i18n.t("common.na"),
    };
    let charging = match result.charging {
        Some(true) => i18n.t("scan.ports.charging_yes"),
        Some(false) => i18n.t("scan.ports.charging_no"),
        None => i18n.t("common.na"),
    };
    let usb_c = i18n.format(
        "scan.ports.usb_c",
        &[
            ("routers", &result.usb4_host_routers.to_string()),
            (
                "ucsi",
                &i18n.t(if result.ucsi_present {
                    "scan.ports.present"
                } else {
                    "scan.ports.absent"
                }),
            ),
        ],
    );
    let detail = i18n.format(
        "scan.ports.detail",
        &[
            ("ac", &ac),
            ("charging", &charging),
            ("nodes", &result.usb_nodes.to_string()),
            ("hubs", &result.usb_root_hubs.to_string()),
            ("errors", &result.usb_errors.to_string()),
            ("usb_c", &usb_c),
        ],
    );
    let (kind, text) = if result.ac_online == Some(false) {
        ("warning", "scan.ports.status.no_ac")
    } else if result.usb_errors > 0 || result.usb_nodes == 0 || result.usb_root_hubs == 0 {
        ("warning", "scan.ports.status.usb_issue")
    } else {
        ("ok", "scan.ports.status.ok")
    };
    ScanDisplay {
        status_kind: kind,
        status_text: i18n.t(text),
        detail,
    }
}
