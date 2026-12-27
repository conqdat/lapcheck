//! WH_KEYBOARD_LL chỉ được cài trong lúc mở bài test bàn phím.
//! Hook nằm trên một thread riêng có message loop và được gỡ khi thread thoát.

use std::cell::RefCell;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    SendInput, VK_ESCAPE, VK_LWIN, VK_RWIN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId,
    KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLKHF_LOWER_IL_INJECTED, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub scan_code: u16,
    pub extended: bool,
    pub down: bool,
    pub at: Instant,
}

thread_local! {
    static EVENT_SENDER: RefCell<Option<Sender<KeyEvent>>> = const { RefCell::new(None) };
}

static AUTO_CAPTURE: AtomicBool = AtomicBool::new(false);
static AUTO_BLOCK: AtomicBool = AtomicBool::new(false);

/// Chỉ dùng cho bài tự kiểm tra bàn phím: chấp nhận phím do app tự gửi và
/// chặn toàn bộ phím trong lúc tự kiểm tra để không kích hoạt shortcut hệ thống.
pub fn set_auto_mode(enabled: bool) {
    AUTO_CAPTURE.store(enabled, Ordering::SeqCst);
    AUTO_BLOCK.store(enabled, Ordering::SeqCst);
}

pub fn send_synthetic_key(scan_code: u16, extended: bool) -> bool {
    let make = |flags: u32| {
        let mut input: INPUT = unsafe { std::mem::zeroed() };
        input.r#type = INPUT_KEYBOARD;
        input.Anonymous.ki = KEYBDINPUT {
            wVk: 0,
            wScan: scan_code,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        };
        input
    };
    let mut base = KEYEVENTF_SCANCODE as u32;
    if extended {
        base |= KEYEVENTF_EXTENDEDKEY as u32;
    }
    let inputs = [make(base), make(base | KEYEVENTF_KEYUP as u32)];
    unsafe { SendInput(2, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) == 2 }
}

pub struct KeyboardHook {
    rx: Receiver<KeyEvent>,
    thread: Option<JoinHandle<()>>,
    thread_id: Arc<AtomicU32>,
}

/// Nếu foreground thuộc process khác, bài test phải nhả hook ngay.
pub fn foreground_is_ours() -> bool {
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return false;
        }
        let mut process_id = 0;
        GetWindowThreadProcessId(window, &mut process_id);
        process_id == std::process::id()
    }
}

impl KeyboardHook {
    pub fn start() -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<u32, String>>();
        let thread_id = Arc::new(AtomicU32::new(0));
        let thread_id_for_thread = thread_id.clone();
        let thread = thread::Builder::new()
            .name("lapcheck-keyboard-hook".into())
            .spawn(move || {
                // Tạo message queue trước khi cài hook: nếu chưa có queue, Windows có
                // thể bỏ qua các sự kiện đầu tiên (đặc biệt khi UI thread đang bận vẽ).
                let mut message = unsafe { std::mem::zeroed() };
                unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_NOREMOVE) };
                // SAFETY: module handle chỉ dùng cho hook thuộc process hiện tại.
                let module = unsafe { GetModuleHandleW(ptr::null()) };
                let hook =
                    unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module, 0) };
                if hook.is_null() {
                    let _ = ready_tx.send(Err("SetWindowsHookExW failed".into()));
                    return;
                }
                let id = unsafe { GetCurrentThreadId() };
                thread_id_for_thread.store(id, Ordering::SeqCst);
                EVENT_SENDER.with(|slot| *slot.borrow_mut() = Some(tx));
                let _ = ready_tx.send(Ok(id));

                // SAFETY: message là bộ nhớ hợp lệ cho GetMessageW.
                while unsafe { GetMessageW(&mut message, ptr::null_mut(), 0, 0) } > 0 {
                    unsafe { TranslateMessage(&message) };
                    unsafe { DispatchMessageW(&message) };
                }
                EVENT_SENDER.with(|slot| slot.borrow_mut().take());
                unsafe { UnhookWindowsHookEx(hook) };
            })
            .map_err(|error| error.to_string())?;

        let id = match ready_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(id)) => id,
            Ok(Err(error)) => return Err(error),
            Err(_) => return Err("keyboard hook startup timed out".into()),
        };
        thread_id.store(id, Ordering::SeqCst);
        Ok(Self {
            rx,
            thread: Some(thread),
            thread_id,
        })
    }

    pub fn try_recv(&self) -> Option<KeyEvent> {
        self.rx.try_recv().ok()
    }

    pub fn stop(mut self) {
        let id = self.thread_id.load(Ordering::SeqCst);
        if id != 0 {
            unsafe { PostThreadMessageW(id, WM_QUIT, 0, 0) };
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: usize, lparam: isize) -> isize {
    if code >= 0 {
        let keyboard = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let injected = keyboard.flags & (LLKHF_INJECTED | LLKHF_LOWER_IL_INJECTED) != 0;
        if !injected || AUTO_CAPTURE.load(Ordering::Relaxed) {
            let message = wparam as u32;
            let down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
            let up = message == WM_KEYUP || message == WM_SYSKEYUP;
            if down || up {
                let extended = keyboard.flags & 0x01 != 0;
                let event = KeyEvent {
                    scan_code: keyboard.scanCode as u16,
                    extended,
                    down,
                    at: Instant::now(),
                };
                EVENT_SENDER.with(|slot| {
                    if let Some(sender) = slot.borrow().as_ref() {
                        let _ = sender.send(event);
                    }
                });
                // Chặn Win trong lúc test và chặn Esc để controller tự đo thời gian giữ 2 giây.
                if AUTO_BLOCK.load(Ordering::Relaxed)
                    || matches!(keyboard.vkCode as u16, VK_LWIN | VK_RWIN | VK_ESCAPE)
                {
                    return 1;
                }
            }
        }
    }
    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}
