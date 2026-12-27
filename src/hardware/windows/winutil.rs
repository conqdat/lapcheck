//! Tiện ích Win32 dùng chung. Mọi lời gọi unsafe nằm trong module này hoặc
//! các module phần cứng chuyên biệt.
use std::ffi::c_void;
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

pub fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn is_elevated() -> Result<bool, u32> {
    unsafe {
        let mut token: HANDLE = ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(windows_sys::Win32::Foundation::GetLastError());
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut returned = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut TOKEN_ELEVATION as *mut c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        );
        let error = windows_sys::Win32::Foundation::GetLastError();
        CloseHandle(token);
        if ok == 0 {
            Err(error)
        } else {
            Ok(elevation.TokenIsElevated != 0)
        }
    }
}

pub fn reg_string(root: HKEY, subkey: &str, value: &str) -> Result<Option<String>, u32> {
    let subkey_w = to_wide(subkey);
    let value_w = to_wide(value);
    unsafe {
        let mut size = 0u32;
        let mut kind = 0u32;
        let rc = RegGetValueW(
            root,
            subkey_w.as_ptr(),
            value_w.as_ptr(),
            RRF_RT_REG_SZ,
            &mut kind,
            ptr::null_mut(),
            &mut size,
        );
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if rc != ERROR_SUCCESS {
            return Err(rc);
        }
        let mut buffer = vec![0u16; (size as usize + 1) / 2 + 1];
        let mut size_bytes = (buffer.len() * 2) as u32;
        let rc = RegGetValueW(
            root,
            subkey_w.as_ptr(),
            value_w.as_ptr(),
            RRF_RT_REG_SZ,
            &mut kind,
            buffer.as_mut_ptr() as *mut c_void,
            &mut size_bytes,
        );
        if rc != ERROR_SUCCESS {
            return Err(rc);
        }
        let units = (size_bytes as usize / 2).min(buffer.len());
        let text = String::from_utf16_lossy(&buffer[..units]);
        Ok(Some(text.trim_end_matches('\0').to_string()))
    }
}

pub fn reg_u32(root: HKEY, subkey: &str, value: &str) -> Result<Option<u32>, u32> {
    let subkey_w = to_wide(subkey);
    let value_w = to_wide(value);
    unsafe {
        let mut data = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let mut kind = 0u32;
        let rc = RegGetValueW(
            root,
            subkey_w.as_ptr(),
            value_w.as_ptr(),
            RRF_RT_REG_DWORD,
            &mut kind,
            &mut data as *mut u32 as *mut c_void,
            &mut size,
        );
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if rc != ERROR_SUCCESS {
            return Err(rc);
        }
        Ok(Some(data))
    }
}

pub fn reg_key_exists(root: HKEY, subkey: &str) -> Result<bool, u32> {
    let subkey_w = to_wide(subkey);
    unsafe {
        let mut key: HKEY = ptr::null_mut();
        let rc = RegOpenKeyExW(root, subkey_w.as_ptr(), 0, KEY_READ, &mut key);
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(false);
        }
        if rc != ERROR_SUCCESS {
            return Err(rc);
        }
        RegCloseKey(key);
        Ok(true)
    }
}

pub fn reg_subkeys(root: HKEY, subkey: &str) -> Result<Vec<String>, u32> {
    let subkey_w = to_wide(subkey);
    unsafe {
        let mut parent: HKEY = ptr::null_mut();
        let rc = RegOpenKeyExW(
            root,
            subkey_w.as_ptr(),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &mut parent,
        );
        if rc != ERROR_SUCCESS {
            return Err(rc);
        }
        let mut names = Vec::new();
        let mut index = 0u32;
        loop {
            let mut name = [0u16; 256];
            let mut name_len = name.len() as u32;
            let rc = RegEnumKeyExW(
                parent,
                index,
                name.as_mut_ptr(),
                &mut name_len,
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            index += 1;
            if rc == ERROR_SUCCESS {
                names.push(String::from_utf16_lossy(&name[..name_len as usize]));
            } else if rc == windows_sys::Win32::Foundation::ERROR_NO_MORE_ITEMS {
                break;
            } else {
                RegCloseKey(parent);
                return Err(rc);
            }
        }
        RegCloseKey(parent);
        Ok(names)
    }
}

pub fn system_root() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string())
}

pub fn hklm() -> HKEY {
    HKEY_LOCAL_MACHINE
}

/// Handle sở hữu duy nhất, luôn đóng bằng `CloseHandle` khi rời scope.
pub struct OwnedHandle(pub HANDLE);

impl OwnedHandle {
    pub fn raw(&self) -> HANDLE {
        self.0
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
