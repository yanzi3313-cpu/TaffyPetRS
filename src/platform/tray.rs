//! 系统托盘图标：固定 GUID，重复添加不会多出第二只。

use super::ffi::*;

/// 固定 GUID，保证同一台机器只有一只塔菲图标（旧进程留下的幽灵项也会被顶掉）。
const TRAY_GUID: Guid = Guid {
    data: [
        0x9E, 0x2B, 0x5C, 0x7A, 0x4D, 0x3F, 0x77, 0x4B, 0x9C, 0x3A, 0x5B, 0x1D, 0x2E, 0x6F,
        0x8A, 0x90,
    ],
};

/// 取 exe 里编号 1 的图标（app.rc 编进来的塔菲头像）。
pub fn app_icon() -> HICON {
    unsafe {
        let h = LoadIconW(GetModuleHandleW(std::ptr::null()), 1 as *const u16);
        if h != 0 {
            return h;
        }
        LoadIconW(0, IDI_APPLICATION as *const u16)
    }
}

fn build(hwnd: HWND, tip: &str) -> NotifyIconDataW {
    let mut data = NotifyIconDataW {
        cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
        hwnd,
        uid: 0,
        flags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_GUID,
        callback_message: WM_APP + 1,
        icon: app_icon(),
        tip: [0; 128],
        state: 0,
        state_mask: 0,
        info: [0; 256],
        version: 0,
        info_title: [0; 64],
        info_flags: 0,
        guid_item: TRAY_GUID,
        balloon_icon: 0,
    };
    let t: Vec<u16> = tip.encode_utf16().collect();
    for (i, c) in t.iter().take(127).enumerate() {
        data.tip[i] = *c;
    }
    data
}

pub fn add(hwnd: HWND, tip: &str) -> bool {
    let data = build(hwnd, tip);
    unsafe {
        // 先按 GUID 删一次：上次被强杀/Explorer 重启留下的幽灵项可能挂在旧 hwnd 上，
        // 直接 ADD 会失败，MODIFY 又改不动，于是托盘就空了。
        Shell_NotifyIconW(NIM_DELETE, &data);
        if Shell_NotifyIconW(NIM_ADD, &data) != 0 {
            return true;
        }
        // 同 GUID 的项如果还在，用 MODIFY 顶掉。
        if Shell_NotifyIconW(NIM_MODIFY, &data) != 0 {
            return true;
        }
        // 最后再删一次 + 加一次，覆盖 Explorer 刚重启的竞态。
        Shell_NotifyIconW(NIM_DELETE, &data);
        Shell_NotifyIconW(NIM_ADD, &data) != 0
    }
}

pub fn remove(hwnd: HWND) {
    let data = build(hwnd, "");
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &data);
    }
}
