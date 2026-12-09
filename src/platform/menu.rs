//! 右键菜单：只负责弹菜单、返回命令 id。

use super::ffi::*;

pub struct Item {
    pub id: u32,
    pub label: &'static str,
    pub checked: bool,
    pub separator: bool,
}

impl Item {
    pub fn action(id: u32, label: &'static str) -> Self {
        Self { id, label, checked: false, separator: false }
    }
    pub fn checked(id: u32, label: &'static str, on: bool) -> Self {
        Self { id, label, checked: on, separator: false }
    }
    pub fn sep() -> Self {
        Self { id: 0, label: "", checked: false, separator: true }
    }
}

pub fn popup(hwnd: HWND, x: i32, y: i32, items: &[Item]) -> u32 {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return 0;
        }
        for it in items {
            if it.separator {
                AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            } else {
                let w = wide(it.label);
                let mut flags = MF_STRING;
                if it.checked {
                    flags |= MF_CHECKED;
                }
                AppendMenuW(menu, flags, it.id as usize, w.as_ptr());
            }
        }
        SetForegroundWindow(hwnd);
        // 官方建议：先投递一个空消息，避免菜单在非前台线程里一弹出就消失。
        PostMessageW(hwnd, WM_NULL, 0, 0);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            x,
            y,
            0,
            hwnd,
            std::ptr::null(),
        );
        DestroyMenu(menu);
        cmd
    }
}
