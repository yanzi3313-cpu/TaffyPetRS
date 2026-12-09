//! 窗口创建与位置。

use super::ffi::*;

pub fn work_area() -> Rect {
    let mut r = Rect::default();
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as *mut c_void, 0);
    }
    if r.right == 0 || r.bottom == 0 {
        unsafe {
            r.right = GetSystemMetrics(SM_CXSCREEN);
            r.bottom = GetSystemMetrics(SM_CYSCREEN);
        }
    }
    r
}

pub unsafe fn create(
    class: &str,
    title: &str,
    w: i32,
    h: i32,
    proc_: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
) -> HWND {
    let hinst = GetModuleHandleW(std::ptr::null());
    let class_w = wide(class);
    let title_w = wide(title);
    let wc = WndClassExW {
        cb_size: std::mem::size_of::<WndClassExW>() as u32,
        style: 0,
        wnd_proc: Some(proc_),
        cls_extra: 0,
        wnd_extra: 0,
        instance: hinst,
        icon: 0,
        cursor: 0,
        background: 0,
        menu_name: std::ptr::null(),
        class_name: class_w.as_ptr(),
        icon_small: 0,
    };
    RegisterClassExW(&wc);

    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class_w.as_ptr(),
        title_w.as_ptr(),
        WS_POPUP,
        0,
        0,
        w,
        h,
        0,
        0,
        hinst,
        std::ptr::null_mut(),
    );
    hwnd
}

pub fn move_to(hwnd: HWND, x: i32, y: i32) {
    unsafe {
        SetWindowPos(hwnd, 0, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn resize(hwnd: HWND, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        SetWindowPos(hwnd, 0, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn show(hwnd: HWND) {
    unsafe {
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

pub fn hide(hwnd: HWND) {
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
}

pub fn rect_of(hwnd: HWND) -> Rect {
    let mut r = Rect::default();
    unsafe {
        GetWindowRect(hwnd, &mut r);
    }
    r
}
