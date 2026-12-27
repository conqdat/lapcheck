use super::*;

fn event(code: u16, extended: bool, down: bool, at: Instant) -> KeyEvent {
    KeyEvent {
        scan_code: code,
        extended,
        down,
        at,
    }
}

#[test]
fn auto_repeat_is_ignored_and_double_type_warns_from_second_time() {
    let mut runtime = InputRuntime::default();
    let start = Instant::now();
    assert!(runtime.handle_event(event(0x10, false, true, start)));
    assert!(!runtime.handle_event(event(0x10, false, true, start)));
    runtime.handle_event(event(0x10, false, false, start + Duration::from_millis(10)));
    runtime.handle_event(event(0x10, false, true, start + Duration::from_millis(80)));
    runtime.handle_event(event(0x10, false, false, start + Duration::from_millis(90)));
    runtime.handle_event(event(0x10, false, true, start + Duration::from_millis(100)));
    runtime.handle_event(event(
        0x10,
        false,
        false,
        start + Duration::from_millis(110),
    ));
    runtime.handle_event(event(0x10, false, true, start + Duration::from_millis(120)));
    assert_eq!(runtime.state("Q"), "warning");
    assert!(runtime.warnings.contains("Q"));
}

#[test]
fn missing_key_mark_is_cleared_when_key_actually_presses() {
    let mut runtime = InputRuntime::default();
    assert!(runtime.key_clicked("Q"));
    assert_eq!(runtime.state("Q"), "missing");
    runtime.handle_event(event(0x10, false, true, Instant::now()));
    assert_eq!(runtime.state("Q"), "tested");
    assert!(!runtime.missing.contains("Q"));
}

#[test]
fn numpad_changes_the_visible_layout() {
    let mut runtime = InputRuntime::default();
    let regular = runtime.visible_keys().count();
    runtime.numpad = true;
    let with_numpad = runtime.visible_keys().count();
    assert!(with_numpad > regular);
    assert_eq!(runtime.touchpad_done(), 0);
    assert!(runtime.touchpad_event("left"));
    assert!(!runtime.touchpad_event("left"));
    assert_eq!(runtime.touchpad_done(), 1);
}
