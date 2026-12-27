use windows_sys::Win32::UI::WindowsAndMessaging::GetSystemMetrics;

/// SM_MAXIMUMTOUCHES. Trả về số điểm chạm tối đa Windows báo cho máy.
pub fn max_touch_points() -> i32 {
    // SAFETY: GetSystemMetrics là truy vấn chỉ đọc, không cần tài nguyên.
    unsafe { GetSystemMetrics(95) }
}
