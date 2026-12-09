//! 所有 Win32 / GDI+ / WinHTTP / 注册表 FFI 声明集中在这里。
//! 其它模块只准调用本文件导出的封装，不直接写 extern。

#![allow(non_snake_case, non_camel_case_types, dead_code)]

pub use std::ffi::c_void;

pub type HWND = isize;
pub type HDC = isize;
pub type HMENU = isize;
pub type HINSTANCE = isize;
pub type HICON = isize;
pub type HCURSOR = isize;
pub type HBRUSH = isize;
pub type HBITMAP = isize;
pub type LRESULT = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_NULL: u32 = 0x0000;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_NCHITTEST: u32 = 0x0084;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_APP: u32 = 0x8000;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const IDC_HAND: usize = 32649;
pub const TME_LEAVE: u32 = 0x0002;
pub const DI_NORMAL: u32 = 0x0003;
pub const SRCCOPY: u32 = 0x00CC_0020;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;

pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_SHOW: i32 = 5;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_RESTORE: i32 = 9;
pub const CW_USEDEFAULT: i32 = -2147483648;
pub const WS_OVERLAPPED: u32 = 0x0000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_EX_DLGMODALFRAME: u32 = 0x0000_0001;
pub const SW_HIDE: i32 = 0;

pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;

pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SPI_GETWORKAREA: u32 = 0x0030;

pub const MF_STRING: u32 = 0x0000;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const MF_CHECKED: u32 = 0x0008;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;

pub const ULW_ALPHA: u32 = 0x0002;
pub const AC_SRC_OVER: u8 = 0;
pub const AC_SRC_ALPHA: u8 = 1;

pub const NIF_MESSAGE: u32 = 0x0001;
pub const NIF_ICON: u32 = 0x0002;
pub const NIF_TIP: u32 = 0x0004;
pub const NIF_GUID: u32 = 0x0020;
pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;

pub const IDI_APPLICATION: usize = 32512;

pub const HKEY_CURRENT_USER: usize = 0x8000_0001;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const KEY_QUERY_VALUE: u32 = 0x0001;
pub const REG_SZ: u32 = 1;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

pub const GWL_EXSTYLE: i32 = -20;
pub const HTCLIENT: isize = 1;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Size {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[repr(C)]
pub struct Msg {
    pub hwnd: HWND,
    pub message: u32,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: u32,
    pub pt: Point,
    pub private: u32,
}

#[repr(C)]
pub struct WndClassExW {
    pub cb_size: u32,
    pub style: u32,
    pub wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: HINSTANCE,
    pub icon: HICON,
    pub cursor: HCURSOR,
    pub background: HBRUSH,
    pub menu_name: *const u16,
    pub class_name: *const u16,
    pub icon_small: HICON,
}

#[repr(C)]
#[derive(Default)]
pub struct BitmapInfoHeader {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bit_count: u16,
    pub compression: u32,
    pub size_image: u32,
    pub x_pels: i32,
    pub y_pels: i32,
    pub clr_used: u32,
    pub clr_important: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct RgbQuad {
    pub blue: u8,
    pub green: u8,
    pub red: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Default)]
pub struct BitmapInfo {
    pub header: BitmapInfoHeader,
    pub colors: [RgbQuad; 1],
}

#[repr(C)]
pub struct BlendFunction {
    pub blend_op: u8,
    pub blend_flags: u8,
    pub source_constant_alpha: u8,
    pub alpha_format: u8,
}

#[repr(C)]
pub struct PaintStruct {
    pub hdc: HDC,
    pub f_erase: i32,
    pub rc_paint: Rect,
    pub f_restore: i32,
    pub f_inc_update: i32,
    pub reserved: [u8; 32],
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub version: u32,
    pub callback: *mut c_void,
    pub suppress_bg: i32,
    pub suppress_codecs: i32,
}

#[repr(C)]
pub struct Guid {
    pub data: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TrackMouseEventData {
    pub cb_size: u32,
    pub flags: u32,
    pub hwnd: HWND,
    pub hover_time: u32,
}

#[repr(C)]
pub struct NotifyIconDataW {
    pub cb_size: u32,
    pub hwnd: HWND,
    pub uid: u32,
    pub flags: u32,
    pub callback_message: u32,
    pub icon: HICON,
    pub tip: [u16; 128],
    pub state: u32,
    pub state_mask: u32,
    pub info: [u16; 256],
    pub version: u32,
    pub info_title: [u16; 64],
    pub info_flags: u32,
    pub guid_item: Guid,
    pub balloon_icon: HICON,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SystemTime {
    pub year: u16,
    pub month: u16,
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millis: u16,
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(wc: *const WndClassExW) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    pub fn ShowWindow(h: HWND, cmd: i32) -> i32;
    pub fn UpdateLayeredWindow(
        h: HWND,
        dst: HDC,
        pos: *const Point,
        size: *const Size,
        src: HDC,
        src_pos: *const Point,
        color: u32,
        blend: *const BlendFunction,
        flags: u32,
    ) -> i32;
    pub fn SetTimer(h: HWND, id: usize, ms: u32, proc_: *const c_void) -> usize;
    pub fn KillTimer(h: HWND, id: usize) -> i32;
    pub fn GetMessageW(msg: *mut Msg, h: HWND, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(msg: *const Msg) -> i32;
    pub fn DispatchMessageW(msg: *const Msg) -> LRESULT;
    pub fn PostQuitMessage(code: i32);
    pub fn DestroyWindow(h: HWND) -> i32;
    pub fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    pub fn LoadIconW(instance: HINSTANCE, name: *const u16) -> HICON;
    pub fn SetWindowPos(h: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub fn GetCursorPos(p: *mut Point) -> i32;
    pub fn SetCapture(h: HWND) -> HWND;
    pub fn ReleaseCapture() -> i32;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> i32;
    pub fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, h: HWND, rect: *const c_void) -> u32;
    pub fn DestroyMenu(menu: HMENU) -> i32;
    pub fn SetForegroundWindow(h: HWND) -> i32;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, win_ini: u32) -> i32;
    pub fn PostMessageW(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> i32;
    pub fn FindWindowW(class: *const u16, title: *const u16) -> HWND;
    pub fn SendMessageW(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
    pub fn GetWindowRect(h: HWND, r: *mut Rect) -> i32;
    pub fn BeginPaint(h: HWND, ps: *mut PaintStruct) -> HDC;
    pub fn EndPaint(h: HWND, ps: *const PaintStruct) -> i32;
    pub fn GetWindowLongW(h: HWND, index: i32) -> i32;
    pub fn IsWindowVisible(h: HWND) -> i32;
    pub fn IsIconic(h: HWND) -> i32;
    pub fn GetClientRect(h: HWND, r: *mut Rect) -> i32;
    pub fn InvalidateRect(h: HWND, r: *const Rect, erase: i32) -> i32;
    pub fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    pub fn SetCursor(c: HCURSOR) -> HCURSOR;
    pub fn TrackMouseEvent(t: *mut TrackMouseEventData) -> i32;
    pub fn GetDC(h: HWND) -> HDC;
    pub fn ReleaseDC(h: HWND, dc: HDC) -> i32;
    pub fn DrawIconEx(dc: HDC, x: i32, y: i32, icon: HICON, w: i32, h: i32, step: u32, brush: isize, flags: u32) -> i32;
    pub fn AdjustWindowRect(r: *mut Rect, style: u32, menu: i32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(dc: HDC, w: i32, h: i32) -> HBITMAP;
    pub fn CreateDIBSection(dc: HDC, bi: *const BitmapInfo, usage: u32, bits: *mut *mut c_void, section: isize, offset: u32) -> HBITMAP;
    pub fn SelectObject(dc: HDC, obj: isize) -> isize;
    pub fn DeleteObject(obj: isize) -> i32;
    pub fn DeleteDC(dc: HDC) -> i32;
    pub fn BitBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> i32;
}

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    pub fn GdiplusShutdown(token: usize);
    pub fn GdipCreateBitmapFromScan0(w: i32, h: i32, stride: i32, format: i32, scan0: *mut u8, image: *mut *mut c_void) -> i32;
    pub fn GdipGetImageGraphicsContext(image: *mut c_void, g: *mut *mut c_void) -> i32;
    pub fn GdipSetTextRenderingHint(g: *mut c_void, hint: u32) -> i32;
    pub fn GdipSetSmoothingMode(g: *mut c_void, mode: u32) -> i32;
    pub fn GdipCreateFontFamilyFromName(name: *const u16, collection: *mut c_void, family: *mut *mut c_void) -> i32;
    pub fn GdipCreateFont(family: *mut c_void, size: f32, style: i32, unit: i32, font: *mut *mut c_void) -> i32;
    pub fn GdipCreateStringFormat(attrs: i32, lang: u16, fmt: *mut *mut c_void) -> i32;
    pub fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    pub fn GdipFillRectangle(g: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipFillEllipse(g: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    pub fn GdipFlush(g: *mut c_void, intention: i32) -> i32;
    pub fn GdipCreatePath(mode: i32, path: *mut *mut c_void) -> i32;
    pub fn GdipAddPathArc(path: *mut c_void, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    pub fn GdipClosePathFigure(path: *mut c_void) -> i32;
    pub fn GdipFillPath(g: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    pub fn GdipDrawPath(g: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    pub fn GdipDeletePath(path: *mut c_void) -> i32;
    pub fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    pub fn GdipDeletePen(pen: *mut c_void) -> i32;
    pub fn GdipSetStringFormatAlign(fmt: *mut c_void, align: i32) -> i32;
    pub fn GdipSetStringFormatLineAlign(fmt: *mut c_void, align: i32) -> i32;
    pub fn GdipDrawString(
        g: *mut c_void,
        text: *const u16,
        len: i32,
        font: *mut c_void,
        rect: *const RectF,
        fmt: *mut c_void,
        brush: *mut c_void,
    ) -> i32;
    pub fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    pub fn GdipDeleteFont(font: *mut c_void) -> i32;
    pub fn GdipDeleteFontFamily(family: *mut c_void) -> i32;
    pub fn GdipDeleteStringFormat(fmt: *mut c_void) -> i32;
    pub fn GdipDeleteGraphics(g: *mut c_void) -> i32;
    pub fn GdipDisposeImage(image: *mut c_void) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(message: u32, data: *const NotifyIconDataW) -> i32;
    pub fn ShellExecuteW(h: HWND, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn CreateMutexW(attrs: *const c_void, owner: i32, name: *const u16) -> isize;
    pub fn GetLastError() -> u32;
    pub fn GetLocalTime(t: *mut SystemTime);
}

#[link(name = "winhttp")]
extern "system" {
    pub fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut c_void;
    pub fn WinHttpSetTimeouts(session: *mut c_void, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    pub fn WinHttpConnect(session: *mut c_void, host: *const u16, port: u16, reserved: u32) -> *mut c_void;
    pub fn WinHttpOpenRequest(
        conn: *mut c_void,
        verb: *const u16,
        path: *const u16,
        version: *const u16,
        referrer: *const u16,
        accept: *const u16,
        flags: u32,
    ) -> *mut c_void;
    pub fn WinHttpSendRequest(req: *mut c_void, headers: *const u16, len: u32, optional: *mut c_void, opt_len: u32, total: u32, ctx: usize) -> i32;
    pub fn WinHttpReceiveResponse(req: *mut c_void, reserved: *mut c_void) -> i32;
    pub fn WinHttpReadData(req: *mut c_void, buf: *mut c_void, len: u32, read: *mut u32) -> i32;
    pub fn WinHttpCloseHandle(h: *mut c_void) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(key: usize, sub: *const u16, options: u32, sam: u32, out: *mut isize) -> i32;
    pub fn RegSetValueExW(key: isize, name: *const u16, reserved: u32, ty: u32, data: *const u8, cb: u32) -> i32;
    pub fn RegDeleteValueW(key: isize, name: *const u16) -> i32;
    pub fn RegQueryValueExW(key: isize, name: *const u16, reserved: *mut u32, ty: *mut u32, data: *mut u8, cb: *mut u32) -> i32;
    pub fn RegCloseKey(key: isize) -> i32;
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
