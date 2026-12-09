//! 设置面板 v0.4：首页 / 设置 / 内容 / 关于 四页。
//! 面板只读配置，改动用 WM_APP+5 回投给桌宠；台词/提醒文件由面板直接打开。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use super::ffi::*;
use super::gdi::Canvas;
use super::tray;
use crate::constants::*;
use crate::settings::{Mode, Settings};
use crate::{dialogue, pause, stats, triggers, update};

pub const UI_CLASS: &str = "TaffyPetSettings";
const WM_UI_REFRESH: u32 = WM_APP + 6;
const WM_PET_CMD: u32 = WM_APP + 5;

const W: i32 = 460;
const H: i32 = 580;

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

/// 0 首页 / 1 设置 / 2 内容 / 3 关于
static PAGE: AtomicUsize = AtomicUsize::new(0);

fn page() -> usize {
    PAGE.load(Ordering::Relaxed).min(3)
}

fn hand_cursor() -> HCURSOR {
    static C: OnceLock<isize> = OnceLock::new();
    *C.get_or_init(|| unsafe { LoadCursorW(0, IDC_HAND as *const u16) })
}

// ---------- 主题 ----------

struct Theme {
    title: *mut c_void,
    big: *mut c_void,
    huge: *mut c_void,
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
            big: font(family, 16.0, true),
            huge: font(family, 23.0, true),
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

fn tab_rect(i: i32) -> R {
    R { x: 20 + i * 105, y: 74, w: 100, h: 34 }
}

const B_SAY: R = R { x: 20, y: 304, w: 200, h: 48 };
const B_PAUSE: R = R { x: 240, y: 304, w: 200, h: 48 };
const B_RECALL: R = R { x: 20, y: 366, w: 200, h: 44 };
const B_QUIT: R = R { x: 240, y: 366, w: 200, h: 44 };

fn freq_rect(i: i32) -> R {
    R { x: 20 + i * 140, y: 150, w: 128, h: 40 }
}
fn scale_rect(i: i32) -> R {
    R { x: 20 + i * 140, y: 230, w: 128, h: 40 }
}
const TOGGLE: R = R { x: 396, y: 302, w: 44, h: 24 };
const B_RESET_POS: R = R { x: 20, y: 360, w: 200, h: 44 };
const B_RESET_ALL: R = R { x: 240, y: 360, w: 200, h: 44 };
const B_CONFIG: R = R { x: 20, y: 420, w: 420, h: 44 };

const B_DIALOG_OPEN: R = R { x: 20, y: 196, w: 200, h: 44 };
const B_DIALOG_RELOAD: R = R { x: 240, y: 196, w: 200, h: 44 };
const B_TRIG_OPEN: R = R { x: 20, y: 334, w: 200, h: 44 };
const B_TRIG_RESET: R = R { x: 240, y: 334, w: 200, h: 44 };
const B_DIALOG_RESET: R = R { x: 20, y: 384, w: 420, h: 44 };

const A_REPO: R = R { x: 20, y: 348, w: 200, h: 44 };
const A_LOGS: R = R { x: 240, y: 348, w: 200, h: 44 };
const A_UPDATE: R = R { x: 20, y: 408, w: 180, h: 44 };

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

unsafe fn button(
    g: *mut c_void,
    t: &Theme,
    r: R,
    label: &str,
    hovered: bool,
    primary: bool,
    danger: bool,
) {
    if primary {
        fill_round(g, t.accent, r, 12.0);
    } else if danger {
        fill_round(g, if hovered { t.danger_bg } else { t.white }, r, 12.0);
        stroke_round(g, t.pen_border, r, 12.0);
    } else {
        fill_round(g, if hovered { t.soft } else { t.white }, r, 12.0);
        stroke_round(g, t.pen_border, r, 12.0);
    }
    text(
        g,
        t.body,
        if primary {
            t.white
        } else if danger {
            t.danger
        } else {
            t.text
        },
        t.center,
        label,
        r,
    );
}

unsafe fn pill(
    g: *mut c_void,
    t: &Theme,
    r: R,
    label: &str,
    selected: bool,
    hovered: bool,
) {
    if selected {
        fill_round(g, t.accent, r, 11.0);
    } else {
        fill_round(g, if hovered { t.soft } else { t.white }, r, 11.0);
        stroke_round(g, t.pen_border, r, 11.0);
    }
    text(
        g,
        t.pill,
        if selected { t.white } else { t.text },
        t.center,
        label,
        r,
    );
}

unsafe fn tab(g: *mut c_void, t: &Theme, i: i32, label: &str, selected: bool, hovered: bool) {
    let r = tab_rect(i);
    if selected {
        fill_round(g, t.accent, r, 10.0);
    } else {
        fill_round(g, if hovered { t.soft } else { t.white }, r, 10.0);
        stroke_round(g, t.pen_border, r, 10.0);
    }
    text(
        g,
        t.pill,
        if selected { t.white } else { t.text },
        t.center,
        label,
        r,
    );
}

// ---------- 交互 ----------

fn hit(x: i32, y: i32) -> i32 {
    let inside = |r: R| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;

    for i in 0..4 {
        if inside(tab_rect(i)) {
            return 1 + i;
        }
    }

    match page() {
        0 => {
            if inside(B_SAY) { return 10; }
            if inside(B_PAUSE) { return 11; }
            if inside(B_RECALL) { return 12; }
            if inside(B_QUIT) { return 13; }
        }
        1 => {
            for i in 0..3 {
                if inside(freq_rect(i)) { return 20 + i; }
                if inside(scale_rect(i)) { return 23 + i; }
            }
            if inside(TOGGLE) { return 26; }
            if inside(B_RESET_POS) { return 27; }
            if inside(B_RESET_ALL) { return 28; }
            if inside(B_CONFIG) { return 29; }
        }
        2 => {
            if inside(B_DIALOG_OPEN) { return 31; }
            if inside(B_DIALOG_RELOAD) { return 32; }
            if inside(B_TRIG_OPEN) { return 33; }
            if inside(B_TRIG_RESET) { return 34; }
            if inside(B_DIALOG_RESET) { return 35; }
        }
        _ => {
            if inside(A_REPO) { return 36; }
            if inside(A_LOGS) { return 37; }
            if inside(A_UPDATE) { return 38; }
        }
    }
    0
}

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
    crate::settings::dir().to_string_lossy().to_string()
}

// ---------- 绘制 ----------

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
        let paused = pause::is_paused();

        GdipFillRectangle(g, t.bg, 0.0, 0.0, W as f32, H as f32);

        // 头部
        let icon = tray::app_icon();
        if icon != 0 {
            GdipFlush(g, 1);
            DrawIconEx(canvas.memdc, 20, 12, icon, 36, 36, 0, 0, DI_NORMAL);
        }
        text(g, t.title, t.text, t.left, "塔菲桌宠", R { x: 66, y: 10, w: 220, h: 28 });
        text(
            g,
            t.small,
            t.sub,
            t.left,
            &format!("桌面陪伴 · v{}", env!("CARGO_PKG_VERSION")),
            R { x: 66, y: 38, w: 240, h: 16 },
        );

        let tabs = ["首页", "设置", "内容", "关于"];
        for i in 0..4 {
            tab(g, t, i, tabs[i as usize], page() == i as usize, hv == 1 + i);
        }

        match page() {
            0 => paint_home(g, t, hv, &s, paused),
            1 => paint_settings(g, t, hv, &s, auto),
            2 => paint_content(g, t, hv),
            _ => paint_about(g, t, hv, &canvas),
        }

        text(
            g,
            t.small,
            t.sub,
            t.center,
            "右键塔菲或托盘图标也能打开这里 · 关掉面板不影响桌宠",
            R { x: 0, y: 550, w: W, h: 16 },
        );

        GdipFlush(g, 1);
        BitBlt(hdc, 0, 0, W, H, canvas.memdc, 0, 0, SRCCOPY);
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        EndPaint(hwnd, &ps);
    }
}

unsafe fn paint_home(
    g: *mut c_void,
    t: &Theme,
    hv: i32,
    s: &Settings,
    paused: bool,
) {
    text(g, t.huge, t.text, t.left, "今天也一起加油喵", R { x: 24, y: 122, w: 412, h: 36 });
    text(
        g,
        t.small,
        t.sub,
        t.left,
        "塔菲会记得你，也会提醒你喝水、吃饭、下班",
        R { x: 24, y: 158, w: 412, h: 16 },
    );

    fill_round(g, t.white, R { x: 20, y: 186, w: 420, h: 96 }, 14.0);
    stroke_round(g, t.pen_border, R { x: 20, y: 186, w: 420, h: 96 }, 14.0);
    text(g, t.body, t.text, t.left, &stats::line(), R { x: 36, y: 200, w: 390, h: 22 });
    text(
        g,
        t.small,
        t.sub,
        t.left,
        &format!("当前：{}档 · {:.2}x", s.mode.label(), s.scale),
        R { x: 36, y: 226, w: 260, h: 16 },
    );
    let note = if paused {
        pause::label()
    } else {
        "点塔菲可以互动，拖动可以换位置".to_string()
    };
    text(
        g,
        t.small,
        if paused { t.accent } else { t.sub },
        t.left,
        &note,
        R { x: 36, y: 250, w: 390, h: 16 },
    );

    button(g, t, B_SAY, "说句话", hv == 10, true, false);
    button(
        g,
        t,
        B_PAUSE,
        if paused { "取消安静" } else { "安静 1 小时" },
        hv == 11,
        false,
        false,
    );
    button(g, t, B_RECALL, "回到右下角", hv == 12, false, false);
    button(g, t, B_QUIT, "退出桌宠", hv == 13, false, true);

    fill_round(g, t.soft, R { x: 20, y: 438, w: 420, h: 78 }, 12.0);
    text(g, t.small, t.accent, t.left, "右键塔菲", R { x: 36, y: 452, w: 120, h: 16 });
    text(
        g,
        t.small,
        t.text,
        t.left,
        "挥挥手 / 跳一下 / 走两步 / 回右下角 / 安静 / 缩放 / 退出",
        R { x: 108, y: 452, w: 316, h: 16 },
    );
    text(g, t.small, t.accent, t.left, "托盘图标", R { x: 36, y: 478, w: 120, h: 16 });
    text(
        g,
        t.small,
        t.text,
        t.left,
        "双击叫回 · 右键设置面板 / 安静 1 小时 / 开机自启",
        R { x: 108, y: 478, w: 316, h: 16 },
    );
}

unsafe fn paint_settings(
    g: *mut c_void,
    t: &Theme,
    hv: i32,
    s: &Settings,
    auto: bool,
) {
    text(g, t.small, t.sub, t.left, "说话频率", R { x: 24, y: 126, w: 200, h: 16 });
    let modes = ["安静", "正常", "话痨"];
    for i in 0..3 {
        let on = matches!(
            (i, s.mode),
            (0, Mode::Quiet) | (1, Mode::Normal) | (2, Mode::Chatty)
        );
        pill(g, t, freq_rect(i), modes[i as usize], on, hv == 20 + i);
    }

    text(g, t.small, t.sub, t.left, "大小", R { x: 24, y: 206, w: 200, h: 16 });
    let scales = ["小 0.6x", "中 0.75x", "大 1.0x"];
    let vals = [SCALE_SMALL, DEFAULT_SCALE, SCALE_LARGE];
    for i in 0..3 {
        let on = (s.scale - vals[i as usize]).abs() < 0.01;
        pill(g, t, scale_rect(i), scales[i as usize], on, hv == 23 + i);
    }

    GdipFillRectangle(g, t.border, 20.0, 292.0, 420.0, 1.0);

    text(g, t.body, t.text, t.left, "开机自启", R { x: 20, y: 306, w: 200, h: 20 });
    text(
        g,
        t.small,
        t.sub,
        t.left,
        "开机后塔菲自己出来，不用手动点",
        R { x: 20, y: 328, w: 330, h: 16 },
    );
    fill_round(g, if auto { t.accent } else { t.track }, TOGGLE, 12.0);
    let knob_x = if auto { TOGGLE.x + 22 } else { TOGGLE.x + 2 };
    GdipFillEllipse(g, t.white, knob_x as f32, (TOGGLE.y + 2) as f32, 20.0, 20.0);

    button(g, t, B_RESET_POS, "重置位置", hv == 27, false, false);
    button(g, t, B_RESET_ALL, "恢复默认", hv == 28, false, false);
    button(g, t, B_CONFIG, "打开配置文件夹", hv == 29, false, false);

    text(
        g,
        t.small,
        t.sub,
        t.left,
        "配置、台词、提醒都在 %APPDATA%\\TaffyPetRS",
        R { x: 24, y: 480, w: 412, h: 16 },
    );
}

unsafe fn paint_content(g: *mut c_void, t: &Theme, hv: i32) {
    text(g, t.small, t.sub, t.left, "台词文件", R { x: 24, y: 126, w: 200, h: 16 });
    text(
        g,
        t.body,
        t.text,
        t.left,
        "%APPDATA%\\TaffyPetRS\\dialog.txt",
        R { x: 24, y: 146, w: 412, h: 20 },
    );
    let (n, lines) = dialogue::counts();
    text(
        g,
        t.small,
        t.sub,
        t.left,
        &format!("已加载 {n} 个分类 / {lines} 句"),
        R { x: 24, y: 170, w: 412, h: 16 },
    );
    button(g, t, B_DIALOG_OPEN, "打开台词", hv == 31, false, false);
    button(g, t, B_DIALOG_RELOAD, "重新加载", hv == 32, false, false);

    GdipFillRectangle(g, t.border, 20.0, 258.0, 420.0, 1.0);

    text(g, t.small, t.sub, t.left, "提醒设置", R { x: 24, y: 272, w: 200, h: 16 });
    text(
        g,
        t.body,
        t.text,
        t.left,
        "%APPDATA%\\TaffyPetRS\\triggers.ini",
        R { x: 24, y: 288, w: 412, h: 20 },
    );
    let tr = triggers::snapshot();
    text(
        g,
        t.small,
        t.sub,
        t.left,
        &format!(
            "喝水 {} 分钟 · 久坐 {} 分钟 · 闲聊 {}-{} 分钟",
            tr.water.interval_s / 60,
            tr.rest.interval_s / 60,
            tr.chat_min_s / 60,
            tr.chat_max_s / 60
        ),
        R { x: 24, y: 312, w: 412, h: 16 },
    );
    button(g, t, B_TRIG_OPEN, "打开提醒", hv == 33, false, false);
    button(g, t, B_TRIG_RESET, "恢复默认提醒", hv == 34, false, false);
    button(g, t, B_DIALOG_RESET, "恢复默认台词", hv == 35, false, true);

    text(
        g,
        t.small,
        t.sub,
        t.left,
        "台词一行一句：[分类] 替换默认，[分类+] 追加；保存后下一句生效。",
        R { x: 24, y: 444, w: 412, h: 32 },
    );
}

unsafe fn paint_about(g: *mut c_void, t: &Theme, hv: i32, _canvas: &Canvas) {
    text(g, t.big, t.text, t.left, "TaffyPetRS", R { x: 24, y: 126, w: 300, h: 26 });
    text(
        g,
        t.small,
        t.sub,
        t.left,
        &format!("Rust 桌面宠物 · v{}", env!("CARGO_PKG_VERSION")),
        R { x: 24, y: 154, w: 300, h: 16 },
    );

    GdipFillRectangle(g, t.border, 20.0, 184.0, 420.0, 1.0);

    text(g, t.small, t.sub, t.left, "代码许可", R { x: 24, y: 196, w: 200, h: 16 });
    text(g, t.body, t.text, t.left, "MIT OR Apache-2.0", R { x: 24, y: 214, w: 300, h: 20 });
    text(g, t.small, t.sub, t.left, "仓库", R { x: 24, y: 242, w: 200, h: 16 });
    text(
        g,
        t.body,
        t.text,
        t.left,
        "github.com/yanzi3313-cpu/TaffyPetRS",
        R { x: 24, y: 260, w: 412, h: 20 },
    );
    text(g, t.small, t.sub, t.left, "素材", R { x: 24, y: 288, w: 200, h: 16 });
    text(
        g,
        t.small,
        t.text,
        t.left,
        "塔菲角色与图集版权归原作者，不在代码许可内",
        R { x: 24, y: 306, w: 412, h: 16 },
    );

    button(g, t, A_REPO, "打开仓库", hv == 36, true, false);
    button(g, t, A_LOGS, "打开日志", hv == 37, false, false);
    button(g, t, A_UPDATE, "检查更新", hv == 38, false, false);
    text(
        g,
        t.small,
        t.sub,
        t.left,
        &update::text(),
        R { x: 212, y: 424, w: 228, h: 16 },
    );

    fill_round(g, t.soft, R { x: 20, y: 470, w: 420, h: 56 }, 12.0);
    text(g, t.small, t.accent, t.left, "v0.4.0 新增", R { x: 36, y: 480, w: 120, h: 16 });
    text(
        g,
        t.small,
        t.text,
        t.left,
        "自定义台词/提醒 · 免打扰 · 统计",
        R { x: 156, y: 480, w: 268, h: 16 },
    );
    text(
        g,
        t.small,
        t.sub,
        t.left,
        "台词和提醒都可以自己改，改坏了大不了恢复默认喵。",
        R { x: 36, y: 502, w: 388, h: 16 },
    );
}

// ---------- 窗口过程 ----------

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
            let id = hit(x, y);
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
            if hit(p.x - rc.left, p.y - rc.top) > 0 {
                SetCursor(hand_cursor());
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_LBUTTONUP => {
            let x = (lp & 0xFFFF) as i16 as i32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
            let id = hit(x, y);
            if id == 0 {
                return 0;
            }

            if (1..=4).contains(&id) {
                PAGE.store((id - 1) as usize, Ordering::Relaxed);
                *hover_slot().lock().unwrap() = id;
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }

            if id == 29 {
                shell_open(&logs_dir());
                return 0;
            }
            if id == 31 {
                shell_open(&dialogue::path().to_string_lossy());
                return 0;
            }
            if id == 33 {
                shell_open(&triggers::path().to_string_lossy());
                return 0;
            }
            if id == 32 {
                dialogue::reload();
                triggers::reload();
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }
            if id == 34 {
                triggers::reset_file();
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }
            if id == 35 {
                dialogue::reset_file();
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }
            if id == 36 {
                shell_open("https://github.com/yanzi3313-cpu/TaffyPetRS");
                return 0;
            }
            if id == 37 {
                shell_open(&logs_dir());
                return 0;
            }
            if id == 38 {
                update::check_async(hwnd);
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }

            let cmd = match id {
                10 => 1,
                11 => 15,
                12 => 5,
                13 => 12,
                20..=22 => 6 + id as u32 - 20,
                23..=25 => 9 + id as u32 - 23,
                26 => 13,
                27 => 18,
                28 => 19,
                _ => 0,
            };
            if cmd != 0 {
                let pet = *pet_slot().lock().unwrap();
                if pet != 0 {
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
    PAGE.store(0, Ordering::Relaxed);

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
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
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

/// 让面板重画（配置改了以后由桌宠调用）。
pub fn refresh() {
    let h = *slot().lock().unwrap();
    if h != 0 {
        unsafe {
            PostMessageW(h, WM_UI_REFRESH, 0, 0);
        }
    }
}
