//! 设置面板：一只正常的 Windows 小窗，管档位、大小、自启和常用动作。
//! 和桌宠解耦：面板只读 settings.ini，改动用 WM_APP+5 回投给桌宠，桌宠改完再叫面板重画。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use super::ffi::*;
use super::gdi::Canvas;
use super::tray;
use crate::constants::*;
use crate::settings::{Mode, Settings};

pub const UI_CLASS: &str = "TaffyPetSettings";
const WM_UI_REFRESH: u32 = WM_APP + 6;
const WM_PET_CMD: u32 = WM_APP + 5;

const W: i32 = 400;
const H: i32 = 372;

fn slot() -> &'static Mutex<isize> {
    static S: OnceLock<Mutex<isize>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0))
}
fn hover_slot() -> &'static Mutex<i32> {
    static S: OnceLock<Mutex<i32>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0))
}
fn pet_slot() -> &'static Mutex<isize> {
    static S: OnceLock<Mutex<isize>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0))
}

/// 面板当前是不是「关于」页。
static ABOUT: AtomicBool = AtomicBool::new(false);

fn about_open() -> bool {
    ABOUT.load(Ordering::Relaxed)
}

fn hand_cursor() -> HCURSOR {
    static C: OnceLock<isize> = OnceLock::new();
    *C.get_or_init(|| unsafe { LoadCursorW(0, IDC_HAND as *const u16) })
}

// ---------- 主题 ----------

struct Theme {
    title: *mut c_void,
    body: *mut c_void,
    small: *mut c_void,
    pill: *mut c_void,
    left: *mut c_void,
    center: *mut c_void,
    text: *mut c_void,
    sub: *mut c_void,
    accent: *mut c_void,
    white: *mut c_void,
    bg: *mut c_void,
    border: *mut c_void,
    soft: *mut c_void,
    danger: *mut c_void,
    danger_bg: *mut c_void,
    track: *mut c_void,
    pen_border: *mut c_void,
}
unsafe impl Send for Theme {}
unsafe impl Sync for Theme {}

const C_BG: u32 = 0xFFFD_F8FA;
const C_TEXT: u32 = 0xFF3A_3036;
const C_SUB: u32 = 0xFF9C_9099;
const C_ACCENT: u32 = 0xFFF0_6A9B;
const C_WHITE: u32 = 0xFFFF_FFFF;
const C_BORDER: u32 = 0xFFF0_E3E9;
const C_SOFT: u32 = 0xFFFF_F2F7;
const C_DANGER: u32 = 0xFFD4_556F;
const C_DANGER_BG: u32 = 0xFFFF_F0F4;
const C_TRACK: u32 = 0xFFE9_DFE5;

fn font(family: *mut c_void, size: f32, bold: bool) -> *mut c_void {
    let mut f: *mut c_void = std::ptr::null_mut();
    unsafe {
        GdipCreateFont(family, size, if bold { 1 } else { 0 }, 2, &mut f);
    }
    f
}

fn theme() -> &'static Theme {
    static T: OnceLock<Theme> = OnceLock::new();
    T.get_or_init(|| unsafe {
        let name = wide("Microsoft YaHei UI");
        let mut family: *mut c_void = std::ptr::null_mut();
        GdipCreateFontFamilyFromName(name.as_ptr(), std::ptr::null_mut(), &mut family);

        let mk = |c: u32| {
            let mut b: *mut c_void = std::ptr::null_mut();
            GdipCreateSolidFill(c, &mut b);
            b
        };
        let fmt = |align: i32| {
            let mut f: *mut c_void = std::ptr::null_mut();
            GdipCreateStringFormat(0x1000, 0, &mut f);
            GdipSetStringFormatAlign(f, align);
            GdipSetStringFormatLineAlign(f, 1);
            f
        };
        let mut pen: *mut c_void = std::ptr::null_mut();
        GdipCreatePen1(C_BORDER, 1.0, 2, &mut pen);

        Theme {
            title: font(family, 19.0, true),
            body: font(family, 13.0, false),
            small: font(family, 11.0, false),
            pill: font(family, 12.5, false),
            left: fmt(0),
            center: fmt(1),
            text: mk(C_TEXT),
            sub: mk(C_SUB),
            accent: mk(C_ACCENT),
            white: mk(C_WHITE),
            bg: mk(C_BG),
            border: mk(C_BORDER),
            soft: mk(C_SOFT),
            danger: mk(C_DANGER),
            danger_bg: mk(C_DANGER_BG),
            track: mk(C_TRACK),
            pen_border: pen,
        }
    })
}

// ---------- 基元 ----------

#[derive(Clone, Copy)]
struct R {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn freq_rect(i: i32) -> R {
    R { x: 20 + i * 122, y: 104, w: 116, h: 36 }
}
fn scale_rect(i: i32) -> R {
    R { x: 20 + i * 122, y: 174, w: 116, h: 36 }
}
const TOGGLE: R = R { x: 336, y: 226, w: 44, h: 24 };
const BTN_SAY: R = R { x: 20, y: 286, w: 100, h: 38 };
const BTN_RECALL: R = R { x: 130, y: 286, w: 110, h: 38 };
const BTN_ABOUT: R = R { x: 250, y: 286, w: 50, h: 38 };
const BTN_QUIT: R = R { x: 310, y: 286, w: 70, h: 38 };

const A_REPO: R = R { x: 20, y: 286, w: 120, h: 38 };
const A_LOGS: R = R { x: 150, y: 286, w: 100, h: 38 };
const A_BACK: R = R { x: 260, y: 286, w: 120, h: 38 };

unsafe fn round_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    let mut p: *mut c_void = std::ptr::null_mut();
    GdipCreatePath(0, &mut p);
    let d = r * 2.0;
    GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(p);
    p
}

unsafe fn fill_round(g: *mut c_void, brush: *mut c_void, r: R, radius: f32) {
    let p = round_path(r.x as f32, r.y as f32, r.w as f32, r.h as f32, radius);
    if !p.is_null() {
        GdipFillPath(g, brush, p);
        GdipDeletePath(p);
    }
}

unsafe fn stroke_round(g: *mut c_void, pen: *mut c_void, r: R, radius: f32) {
    let p = round_path(r.x as f32, r.y as f32, r.w as f32, r.h as f32, radius);
    if !p.is_null() {
        GdipDrawPath(g, pen, p);
        GdipDeletePath(p);
    }
}

unsafe fn text(g: *mut c_void, f: *mut c_void, b: *mut c_void, fmt: *mut c_void, s: &str, r: R) {
    let t: Vec<u16> = s.encode_utf16().collect();
    let rf = RectF { x: r.x as f32, y: r.y as f32, w: r.w as f32, h: r.h as f32 };
    GdipDrawString(g, t.as_ptr(), t.len() as i32, f, &rf, fmt, b);
}

// ---------- 布局与交互 ----------

fn hit(x: i32, y: i32) -> i32 {
    let inside = |r: R| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
    for i in 0..3 {
        if inside(freq_rect(i)) {
            return 1 + i;
        }
        if inside(scale_rect(i)) {
            return 4 + i;
        }
    }
    if inside(TOGGLE) {
        return 7;
    }
    if inside(BTN_SAY) {
        return 8;
    }
    if inside(BTN_RECALL) {
        return 9;
    }
    if inside(BTN_ABOUT) {
        return 11;
    }
    if inside(BTN_QUIT) {
        return 10;
    }
    0
}

/// 关于页的命中：1 打开仓库 / 2 打开日志目录 / 3 返回。
fn about_hit(x: i32, y: i32) -> i32 {
    let inside = |r: R| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
    if inside(A_REPO) {
        return 1;
    }
    if inside(A_LOGS) {
        return 2;
    }
    if inside(A_BACK) {
        return 3;
    }
    0
}

fn command_of(id: i32) -> u32 {
    match id {
        1..=3 => 6 + id as u32 - 1,   // 安静/正常/话痨
        4..=6 => 9 + id as u32 - 4,   // 0.6/0.75/1.0
        7 => 13,                      // 开机自启
        8 => 1,                       // 说句话
        9 => 5,                       // 回到右下角
        10 => 12,                     // 退出
        _ => 0,
    }
}

// ---------- 绘制 ----------

unsafe fn about_button(g: *mut c_void, t: &Theme, r: R, label: &str, hovered: bool, primary: bool) {
    fill_round(
        g,
        if primary {
            t.accent
        } else if hovered {
            t.soft
        } else {
            t.white
        },
        r,
        10.0,
    );
    if !primary {
        stroke_round(g, t.pen_border, r, 10.0);
    }
    text(
        g,
        t.body,
        if primary { t.white } else { t.text },
        t.center,
        label,
        r,
    );
}

unsafe fn paint_about(g: *mut c_void, t: &Theme, hv: i32, canvas: &Canvas) {
    let icon = tray::app_icon();
    if icon != 0 {
        GdipFlush(g, 1);
        DrawIconEx(canvas.memdc, 24, 24, icon, 56, 56, 0, 0, DI_NORMAL);
    }
    text(g, t.title, t.text, t.left, "TaffyPetRS", R { x: 96, y: 20, w: 260, h: 30 });
    text(
        g,
        t.small,
        t.sub,
        t.left,
        &format!("桌面陪伴 · v{}", env!("CARGO_PKG_VERSION")),
        R { x: 96, y: 52, w: 260, h: 16 },
    );

    GdipFillRectangle(g, t.border, 20.0, 96.0, 360.0, 1.0);

    text(g, t.small, t.sub, t.left, "代码许可", R { x: 20, y: 110, w: 200, h: 16 });
    text(g, t.body, t.text, t.left, "MIT OR Apache-2.0", R { x: 20, y: 128, w: 300, h: 20 });

    text(g, t.small, t.sub, t.left, "仓库", R { x: 20, y: 158, w: 200, h: 16 });
    text(
        g,
        t.body,
        t.text,
        t.left,
        "github.com/yanzi3313-cpu/TaffyPetRS",
        R { x: 20, y: 176, w: 360, h: 20 },
    );

    text(g, t.small, t.sub, t.left, "素材", R { x: 20, y: 206, w: 200, h: 16 });
    text(
        g,
        t.small,
        t.text,
        t.left,
        "塔菲角色与图集版权归原作者，不在代码许可内",
        R { x: 20, y: 224, w: 360, h: 18 },
    );
    text(
        g,
        t.small,
        t.sub,
        t.left,
        "非官方同人作品，与权利方无关",
        R { x: 20, y: 248, w: 360, h: 16 },
    );

    about_button(g, t, A_REPO, "打开仓库", hv == 1, true);
    about_button(g, t, A_LOGS, "打开日志", hv == 2, false);
    about_button(g, t, A_BACK, "返回", hv == 3, false);

    text(
        g,
        t.small,
        t.sub,
        t.center,
        "TaffyPetRS · Rust · 零第三方依赖",
        R { x: 0, y: 342, w: W, h: 16 },
    );
}

fn paint(hwnd: HWND) {
    unsafe {
        let mut ps = PaintStruct {
            hdc: 0,
            f_erase: 0,
            rc_paint: Rect::default(),
            f_restore: 0,
            f_inc_update: 0,
            reserved: [0; 32],
        };
        let hdc = BeginPaint(hwnd, &mut ps);
        let Some(canvas) = Canvas::new(W, H) else {
            EndPaint(hwnd, &ps);
            return;
        };

        let mut image: *mut c_void = std::ptr::null_mut();
        if GdipCreateBitmapFromScan0(W, H, W * 4, 0x0026_200A, canvas.bits, &mut image) != 0 {
            EndPaint(hwnd, &ps);
            return;
        }
        let mut g: *mut c_void = std::ptr::null_mut();
        GdipGetImageGraphicsContext(image, &mut g);
        GdipSetTextRenderingHint(g, 3);
        GdipSetSmoothingMode(g, 4);

        let t = theme();
        let s = Settings::load();
        let auto = super::autostart::is_enabled();
        let hv = *hover_slot().lock().unwrap();

        // 背景
        GdipFillRectangle(g, t.bg, 0.0, 0.0, W as f32, H as f32);

        if about_open() {
            paint_about(g, t, hv, &canvas);
            GdipFlush(g, 1);
            BitBlt(hdc, 0, 0, W, H, canvas.memdc, 0, 0, SRCCOPY);
            GdipDeleteGraphics(g);
            GdipDisposeImage(image);
            EndPaint(hwnd, &ps);
            return;
        }

        // 头部
        let icon = tray::app_icon();
        if icon != 0 {
            GdipFlush(g, 1);
            DrawIconEx(canvas.memdc, 20, 14, icon, 40, 40, 0, 0, DI_NORMAL);
        }
        text(g, t.title, t.text, t.left, "塔菲桌宠", R { x: 72, y: 15, w: 200, h: 26 });
        text(
            g,
            t.small,
            t.sub,
            t.left,
            &format!("桌面陪伴 · v{}", env!("CARGO_PKG_VERSION")),
            R { x: 72, y: 43, w: 220, h: 16 },
        );

        // 说话频率
        text(g, t.small, t.sub, t.left, "说话频率", R { x: 20, y: 82, w: 160, h: 16 });
        let modes = ["安静", "正常", "话痨"];
        for i in 0..3 {
            let r = freq_rect(i);
            let on = matches!(
                (i, s.mode),
                (0, Mode::Quiet) | (1, Mode::Normal) | (2, Mode::Chatty)
            );
            let selected = on;
            if selected {
                fill_round(g, t.accent, r, 10.0);
            } else {
                fill_round(g, if hv == 1 + i { t.soft } else { t.white }, r, 10.0);
                stroke_round(g, t.pen_border, r, 10.0);
            }
            text(
                g,
                t.pill,
                if selected { t.white } else { t.text },
                t.center,
                modes[i as usize],
                r,
            );
        }

        // 大小
        text(g, t.small, t.sub, t.left, "大小", R { x: 20, y: 152, w: 160, h: 16 });
        let scales = ["小 0.6x", "中 0.75x", "大 1.0x"];
        let vals = [SCALE_SMALL, DEFAULT_SCALE, SCALE_LARGE];
        for i in 0..3 {
            let r = scale_rect(i);
            let on = (s.scale - vals[i as usize]).abs() < 0.01;
            if on {
                fill_round(g, t.accent, r, 10.0);
            } else {
                fill_round(g, if hv == 4 + i { t.soft } else { t.white }, r, 10.0);
                stroke_round(g, t.pen_border, r, 10.0);
            }
            text(
                g,
                t.pill,
                if on { t.white } else { t.text },
                t.center,
                scales[i as usize],
                r,
            );
        }

        // 开机自启
        text(g, t.body, t.text, t.left, "开机自启", R { x: 20, y: 222, w: 200, h: 20 });
        text(
            g,
            t.small,
            t.sub,
            t.left,
            "开机后塔菲自己出来，不用手动点",
            R { x: 20, y: 242, w: 300, h: 16 },
        );
        fill_round(g, if auto { t.accent } else { t.track }, TOGGLE, 12.0);
        let knob_x = if auto { TOGGLE.x + 22 } else { TOGGLE.x + 2 };
        GdipFillEllipse(g, t.white, knob_x as f32, (TOGGLE.y + 2) as f32, 20.0, 20.0);

        // 分隔线
        GdipFillRectangle(g, t.border, 20.0, 272.0, 360.0, 1.0);

        // 按钮
        let btn = |r: R, label: &str, id: i32, danger: bool| {
            let hovered = hv == id;
            fill_round(
                g,
                if danger {
                    t.danger_bg
                } else if hovered {
                    t.soft
                } else {
                    t.white
                },
                r,
                10.0,
            );
            stroke_round(g, t.pen_border, r, 10.0);
            text(
                g,
                t.body,
                if danger { t.danger } else { t.text },
                t.center,
                label,
                r,
            );
        };
        btn(BTN_SAY, "说句话", 8, false);
        btn(BTN_RECALL, "回到右下角", 9, false);
        btn(BTN_ABOUT, "关于", 11, false);
        btn(BTN_QUIT, "退出桌宠", 10, true);

        text(
            g,
            t.small,
            t.sub,
            t.center,
            "右键塔菲或托盘图标也能改 · 关掉这扇窗不影响桌宠",
            R { x: 0, y: 342, w: W, h: 16 },
        );

        GdipFlush(g, 1);
        BitBlt(hdc, 0, 0, W, H, canvas.memdc, 0, 0, SRCCOPY);
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        EndPaint(hwnd, &ps);
    }
}

// ---------- 窗口过程 ----------

/// 用系统默认程序打开网址或目录（不经过 cmd，不会闪黑框）。
unsafe fn shell_open(target: &str) {
    let op = wide("open");
    let file = wide(target);
    ShellExecuteW(
        0,
        op.as_ptr(),
        file.as_ptr(),
        std::ptr::null(),
        std::ptr::null(),
        SW_SHOWNORMAL,
    );
}

fn logs_dir() -> String {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    format!("{base}\\TaffyPetRS")
}

unsafe extern "system" fn ui_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let id = if about_open() { about_hit(x, y) } else { hit(x, y) };
            let mut h = hover_slot().lock().unwrap();
            if *h != id {
                *h = id;
                drop(h);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            let mut t = TrackMouseEventData {
                cb_size: std::mem::size_of::<TrackMouseEventData>() as u32,
                flags: TME_LEAVE,
                hwnd,
                hover_time: 0,
            };
            TrackMouseEvent(&mut t);
            0
        }
        WM_MOUSELEAVE => {
            *hover_slot().lock().unwrap() = 0;
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }
        WM_SETCURSOR => {
            let mut p = Point::default();
            GetCursorPos(&mut p);
            let mut rc = Rect::default();
            GetWindowRect(hwnd, &mut rc);
            let id = if about_open() {
                about_hit(p.x - rc.left, p.y - rc.top)
            } else {
                hit(p.x - rc.left, p.y - rc.top)
            };
            if id > 0 {
                SetCursor(hand_cursor());
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_LBUTTONUP => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            if about_open() {
                match about_hit(x, y) {
                    1 => shell_open("https://github.com/yanzi3313-cpu/TaffyPetRS"),
                    2 => shell_open(&logs_dir()),
                    3 => {
                        ABOUT.store(false, Ordering::Relaxed);
                        *hover_slot().lock().unwrap() = 0;
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    _ => {}
                }
                return 0;
            }
            let id = hit(x, y);
            if id == 11 {
                ABOUT.store(true, Ordering::Relaxed);
                *hover_slot().lock().unwrap() = 0;
                InvalidateRect(hwnd, std::ptr::null(), 0);
                crate::diag::log("UI: 关于页");
                return 0;
            }
            if id > 0 {
                let cmd = command_of(id);
                let pet = *pet_slot().lock().unwrap();
                if cmd != 0 && pet != 0 {
                    PostMessageW(pet, WM_PET_CMD, cmd as WPARAM, 0);
                }
            }
            0
        }
        m if m == WM_UI_REFRESH => {
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            *slot().lock().unwrap() = 0;
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ---------- 对外 ----------

/// 把面板摆回工作区正中（还原后位置可能被系统挪走）。
unsafe fn center(hwnd: HWND) {
    let mut rc = Rect::default();
    GetWindowRect(hwnd, &mut rc);
    let ww = rc.right - rc.left;
    let wh = rc.bottom - rc.top;
    let area = super::window::work_area();
    let x = area.left + ((area.right - area.left) - ww) / 2;
    let y = area.top + ((area.bottom - area.top) - wh) / 2;
    SetWindowPos(
        hwnd,
        0,
        x,
        y,
        0,
        0,
        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
}

/// 打开（或唤到前面）设置面板；`pet` 是桌宠窗口，用于回投命令。
pub fn open(pet: HWND) {
    *pet_slot().lock().unwrap() = pet;
    ABOUT.store(false, Ordering::Relaxed);

    let existing = *slot().lock().unwrap();
    if existing != 0 {
        unsafe {
            if IsIconic(existing) != 0 {
                ShowWindow(existing, SW_RESTORE);
                center(existing);
            } else {
                ShowWindow(existing, SW_SHOWNORMAL);
            }
            SetForegroundWindow(existing);
        }
        return;
    }

    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let class = wide(UI_CLASS);
        let title = wide("塔菲桌宠 · 设置");
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0,
            wnd_proc: Some(ui_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance: hinst,
            icon: tray::app_icon(),
            cursor: 0,
            background: 0,
            menu_name: std::ptr::null(),
            class_name: class.as_ptr(),
            icon_small: tray::app_icon(),
        };
        RegisterClassExW(&wc);

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let mut rc = Rect { left: 0, top: 0, right: W, bottom: H };
        AdjustWindowRect(&mut rc, style, 0);
        let ww = rc.right - rc.left;
        let wh = rc.bottom - rc.top;

        let area = super::window::work_area();
        let x = area.left + ((area.right - area.left) - ww) / 2;
        let y = area.top + ((area.bottom - area.top) - wh) / 2;

        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            ww,
            wh,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            crate::diag::log(&format!(
                "UI 创建失败 err={} 尺寸={}x{} 位置={},{}",
                GetLastError(),
                ww,
                wh,
                x,
                y
            ));
            return;
        }
        *slot().lock().unwrap() = hwnd;
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

/// 桌宠退出时顺手把面板也关掉。
pub fn close() {
    let h = *slot().lock().unwrap();
    if h != 0 {
        unsafe {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
    }
}

/// 桌宠状态变了，叫面板重画。
pub fn refresh() {
    let h = *slot().lock().unwrap();
    if h != 0 {
        unsafe {
            PostMessageW(h, WM_UI_REFRESH, 0, 0);
        }
    }
}
