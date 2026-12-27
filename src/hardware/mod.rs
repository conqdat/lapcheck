//! Hardware access behind a hardware-specific module.
//!
//! The Windows implementation is compiled only on Windows. All unsafe Win32
//! calls live below `windows/`; UI and scoring code only sees `Probe<T>`.

pub mod probe;

#[cfg(windows)]
pub mod windows;
