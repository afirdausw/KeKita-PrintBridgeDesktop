//! Helper kecil untuk Win32 API (string UTF-16), dipakai bersama spooler dan cek WebView2.

/// String Rust → UTF-16 berakhiran nol untuk parameter `PCWSTR`.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// `PWSTR` berakhiran nol → String. Pointer null menjadi string kosong.
///
/// # Safety
/// `ptr` harus null atau menunjuk string UTF-16 berakhiran nol yang masih valid.
pub unsafe fn from_wide(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0;
    while unsafe { *ptr.add(len) } != 0 {
        len += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) })
}
