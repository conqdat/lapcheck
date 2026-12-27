//! Bố cục bàn phím theo unit vật lý: mỗi phím rộng 4 đơn vị = 1u;
//! Space 6.25u, Backspace 2u, Shift trái 2.25u, Enter 2.25u...

use crate::KeyItem;
use crate::interactive_input::InputRuntime;

type Spec = &'static [(&'static str, i32)];

const FUNCTION_ROW: Spec = &[
    ("Esc", 4),
    ("F1", 4),
    ("F2", 4),
    ("F3", 4),
    ("F4", 4),
    ("F5", 4),
    ("F6", 4),
    ("F7", 4),
    ("F8", 4),
    ("F9", 4),
    ("F10", 4),
    ("F11", 4),
    ("F12", 4),
];
const MAIN_ROWS: &[Spec] = &[
    &[
        ("`", 4),
        ("1", 4),
        ("2", 4),
        ("3", 4),
        ("4", 4),
        ("5", 4),
        ("6", 4),
        ("7", 4),
        ("8", 4),
        ("9", 4),
        ("0", 4),
        ("-", 4),
        ("=", 4),
        ("Backspace", 8),
    ],
    &[
        ("Tab", 6),
        ("Q", 4),
        ("W", 4),
        ("E", 4),
        ("R", 4),
        ("T", 4),
        ("Y", 4),
        ("U", 4),
        ("I", 4),
        ("O", 4),
        ("P", 4),
        ("[", 4),
        ("]", 4),
        ("\\", 6),
    ],
    &[
        ("CapsLock", 7),
        ("A", 4),
        ("S", 4),
        ("D", 4),
        ("F", 4),
        ("G", 4),
        ("H", 4),
        ("J", 4),
        ("K", 4),
        ("L", 4),
        (";", 4),
        ("'", 4),
        ("Enter", 9),
    ],
    &[
        ("L-Shift", 9),
        ("Z", 4),
        ("X", 4),
        ("C", 4),
        ("V", 4),
        ("B", 4),
        ("N", 4),
        ("M", 4),
        (",", 4),
        (".", 4),
        ("/", 4),
        ("R-Shift", 11),
    ],
    &[
        ("L-Ctrl", 5),
        ("L-Win", 5),
        ("L-Alt", 5),
        ("Space", 25),
        ("R-Alt", 5),
        ("R-Win", 5),
        ("Menu", 5),
        ("R-Ctrl", 5),
    ],
];
const NAV_ROWS: &[Spec] = &[
    &[("Insert", 4), ("Home", 4), ("PgUp", 4)],
    &[("Delete", 4), ("End", 4), ("PgDn", 4)],
    &[("←", 4), ("↑", 4), ("↓", 4), ("→", 4)],
];
const NUMPAD_ROWS: &[Spec] = &[
    &[("NumLock", 4), ("Num /", 4), ("Num *", 4), ("Num -", 4)],
    &[("Num 7", 4), ("Num 8", 4), ("Num 9", 4), ("Num +", 4)],
    &[("Num 4", 4), ("Num 5", 4), ("Num 6", 4)],
    &[("Num 1", 4), ("Num 2", 4), ("Num 3", 4), ("Num Enter", 4)],
    &[("Num 0", 8), ("Num .", 4)],
];

fn row(runtime: &InputRuntime, spec: Spec) -> Vec<KeyItem> {
    spec.iter()
        .map(|(label, span)| KeyItem {
            id: (*label).into(),
            label: (*label).into(),
            state: runtime.display_state(label).into(),
            span: *span,
        })
        .collect()
}

pub fn keyboard_rows(runtime: &InputRuntime) -> Vec<Vec<KeyItem>> {
    let mut rows = vec![row(runtime, FUNCTION_ROW)];
    rows.extend(MAIN_ROWS.iter().map(|spec| row(runtime, spec)));
    rows.extend(NAV_ROWS.iter().map(|spec| row(runtime, spec)));
    if runtime.numpad {
        rows.extend(NUMPAD_ROWS.iter().map(|spec| row(runtime, spec)));
    }
    rows
}
