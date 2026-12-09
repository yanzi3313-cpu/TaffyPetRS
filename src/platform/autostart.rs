//! 开机自启（HKCU\...\Run），不弹黑框、不调用 reg.exe。

use super::ffi::*;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE: &str = "TaffyPetRS";

fn open(sam: u32) -> Option<isize> {
    let sub = wide(RUN_KEY);
    let mut hkey: isize = 0;
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, sam, &mut hkey) };
    if rc == 0 && hkey != 0 {
        Some(hkey)
    } else {
        None
    }
}

pub fn enable(exe: &str) {
    if let Some(hkey) = open(KEY_SET_VALUE) {
        let name = wide(VALUE);
        let quoted = format!("\"{}\"", exe);
        let data = wide(&quoted);
        unsafe {
            RegSetValueExW(
                hkey,
                name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            );
            RegCloseKey(hkey);
        }
    }
}

pub fn disable() {
    if let Some(hkey) = open(KEY_SET_VALUE) {
        let name = wide(VALUE);
        unsafe {
            RegDeleteValueW(hkey, name.as_ptr());
            RegCloseKey(hkey);
        }
    }
}

pub fn is_enabled() -> bool {
    if let Some(hkey) = open(KEY_QUERY_VALUE) {
        let name = wide(VALUE);
        let mut ty: u32 = 0;
        let mut buf = [0u8; 1024];
        let mut cb: u32 = buf.len() as u32;
        let rc = unsafe {
            RegQueryValueExW(hkey, name.as_ptr(), std::ptr::null_mut(), &mut ty, buf.as_mut_ptr(), &mut cb)
        };
        unsafe { RegCloseKey(hkey) };
        rc == 0 && cb > 2
    } else {
        false
    }
}
