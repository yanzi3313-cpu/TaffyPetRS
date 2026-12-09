//! 主循环与状态装配：窗口、定时器、交互、菜单、托盘。

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::assets::Sheet;
use crate::behavior::{Behavior, World};
use crate::constants::*;
use crate::dialogue;
use crate::pause;
use crate::platform::ffi::*;
use crate::platform::gdi::Canvas;
use crate::platform::menu::{self, Item};
use crate::platform::text::TextPainter;
use crate::platform::{autostart, tray, ui, window};
use crate::render;
use crate::rng::Rng;
use crate::scheduler::{self, Scheduler};
use crate::settings::{self, Mode, Settings};
use crate::sprite::Anim;
use crate::stats;
use crate::triggers;

pub struct Bubble {
    pub lines: Vec<String>,
    pub until: Instant,
}

pub struct App {
    pub hwnd: HWND,
    canvas: Canvas,
    painter: TextPainter,
    sheet: Sheet,
    anim: Anim,
    beh: Behavior,
    sched: Scheduler,
    rng: Rng,
    mode: Mode,
    scale: f32,
    cw: i32,
    ch: i32,
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    home_x: i32,
    home_y: i32,
    bubble: Option<Bubble>,
    dragging: bool,
    moved: bool,
    press: Point,
    press_at: Instant,
    win0: Point,
    dirty: bool,
    gdiplus: usize,
    tray_added: bool,
    tray_retry: u8,
    quitting: bool,
}

static APP: OnceLock<Mutex<App>> = OnceLock::new();

fn layout(scale: f32) -> (i32, i32, i32, i32) {
    let cw = (CELL_W as f32 * scale) as i32;
    let ch = (CELL_H as f32 * scale) as i32;
    let w = cw.max(MIN_WINDOW_W) + 8;
    let h = ch + BUBBLE_AREA_H;
    (cw, ch, w, h)
}

impl App {
    fn new(hwnd: HWND, settings: &Settings, gdiplus: usize) -> Option<App> {
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?.to_path_buf();
        let sheet = match Sheet::load(&dir.join("assets").join("skin.rgba")) {
            Ok(s) => s,
            Err(e) => {
                crate::diag::log(&format!("素材加载失败: {e}"));
                return None;
            }
        };
        crate::diag::log(if sheet.embedded {
            "素材来源: 内嵌（单文件模式）"
        } else {
            "素材来源: assets\\skin.rgba"
        });

        let scale = settings.scale;
        let (cw, ch, w, h) = layout(scale);
        let area = window::work_area();
        let x = settings.x.unwrap_or(area.right - w - 40);
        let y = settings.y.unwrap_or(area.bottom - h);

        let mut canvas = Canvas::new(w, h)?;
        let painter = TextPainter::new(canvas.bits, w, h)?;
        // 先画一帧，避免出现空白窗口
        {
            let anim = Anim::new();
            render::compose(&mut canvas, &sheet, &anim, cw, ch, None, &painter);
            canvas.commit(hwnd, x, y);
        }

        Some(App {
            hwnd,
            canvas,
            painter,
            sheet,
            anim: Anim::new(),
            beh: Behavior::new(),
            sched: Scheduler::new(),
            rng: Rng::new(0x2545_F491_4F6C_DD1D),
            mode: settings.mode,
            scale,
            cw,
            ch,
            w,
            h,
            x,
            y,
            home_x: x,
            home_y: y,
            bubble: None,
            dragging: false,
            moved: false,
            press: Point::default(),
            press_at: Instant::now(),
            win0: Point::default(),
            dirty: true,
            gdiplus,
            tray_added: false,
            tray_retry: 0,
            quitting: false,
        })
    }

    fn say(&mut self, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        crate::diag::log(&format!("say: {text}"));
        stats::inc_speak();
        let lines = dialogue::wrap(text, BUBBLE_CHARS_PER_LINE, MAX_BUBBLE_LINES);
        self.bubble = Some(Bubble {
            lines,
            until: Instant::now() + Duration::from_millis(BUBBLE_MS),
        });
        self.dirty = true;
    }

    fn paint(&mut self) {
        if let Some(b) = &self.bubble {
            if Instant::now() >= b.until {
                self.bubble = None;
            }
        }
        let lines = self.bubble.as_ref().map(|b| b.lines.as_slice());
        render::compose(
            &mut self.canvas,
            &self.sheet,
            &self.anim,
            self.cw,
            self.ch,
            lines,
            &self.painter,
        );
        self.canvas.commit(self.hwnd, self.x, self.y);
        self.dirty = false;
    }

    fn cursor_near(&self) -> bool {
        let mut p = Point::default();
        unsafe { GetCursorPos(&mut p) };
        p.x >= self.x - 60
            && p.x <= self.x + self.w + 60
            && p.y >= self.y - 40
            && p.y <= self.y + self.h + 40
    }

    fn anim_tick(&mut self) {
        let screen_w = window::work_area().right;
        let mut world = World {
            x: self.x,
            home_x: self.home_x,
            w: self.w,
            screen_w,
            cursor_near: self.cursor_near(),
        };
        let changed = self.beh.tick(ANIM_TICK_MS as i32, &mut self.anim, &mut world);
        if world.x != self.x {
            self.x = world.x;
            window::move_to(self.hwnd, self.x, self.y);
        }
        if changed {
            self.dirty = true;
        }
        if self.dirty {
            self.paint();
        }
    }

    fn logic_tick(&mut self) {
        let screen_w = window::work_area().right;
        let mut world = World {
            x: self.x,
            home_x: self.home_x,
            w: self.w,
            screen_w,
            cursor_near: self.cursor_near(),
        };
        self.beh
            .logic(&mut self.rng, &mut self.anim, &mut world, self.dragging);
        if world.x != self.x {
            self.x = world.x;
            window::move_to(self.hwnd, self.x, self.y);
            self.dirty = true;
        }

        let busy = self.bubble.is_some();
        if pause::check() {
            // 免打扰：动画照常，但不排任何事件
        } else if let Some(line) = self.sched.tick(self.mode, busy) {
            self.say(&line);
        }
        if self.dirty {
            self.paint();
        }
    }

    fn retry_tray(&mut self) {
        if self.tray_added || self.tray_retry >= 10 {
            return;
        }
        self.tray_retry += 1;
        let ok = tray::add(self.hwnd, APP_TITLE);
        self.tray_added = ok;
        if ok {
            crate::diag::log("托盘图标: 已添加（重试）");
        }
    }

    fn click_react(&mut self) {
        self.beh.reset(&mut self.anim);
        let r = self.rng.range(0, 99);
        let text = if r < 42 {
            self.anim.play(ROW_WAVE, false);
            dialogue::click("click_wave", &mut self.rng)
        } else if r < 66 {
            self.anim.play(ROW_JUMP, false);
            dialogue::click("click_jump", &mut self.rng)
        } else if r < 82 {
            self.anim.play(ROW_INSPECT, false);
            dialogue::click("click_inspect", &mut self.rng)
        } else {
            self.anim.play(ROW_FAIL, false);
            dialogue::click("click_sulk", &mut self.rng)
        };
        self.say(&text);
        self.dirty = true;
    }

    fn recall(&mut self) {
        let area = window::work_area();
        self.x = area.right - self.w - 40;
        self.y = area.bottom - self.h;
        self.home_x = self.x;
        self.home_y = self.y;
        window::move_to(self.hwnd, self.x, self.y);
        window::show(self.hwnd);
        let line = dialogue::line("recall", &mut self.rng);
        self.say(&line);
        self.dirty = true;
        self.save_position();
    }

    fn save_position(&mut self) {
        // 存「家」而不是当前帧位置，否则走动中的临时位移会被当成新家，越重启越偏。
        let s = Settings {
            mode: self.mode,
            scale: self.scale,
            x: Some(self.home_x),
            y: Some(self.home_y),
        };
        s.save();
    }

    fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        crate::diag::log(&format!("mode -> {}", mode.as_str()));
        self.say(&format!("切到{}档喵", mode.label()));
        self.save_position();
    }

    fn set_scale(&mut self, scale: f32) {
        if (self.scale - scale).abs() < 0.01 {
            return;
        }
        self.scale = scale;
        self.rebuild_surface();
        self.save_position();
    }

    fn pause_one_hour(&mut self) {
        let until = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
            + 3600;
        pause::set_until(until, "1 小时后".to_string());
        self.say("塔菲安静一小时喵");
    }

    fn pause_until_morning(&mut self) {
        let p = scheduler::now_parts();
        let now_sec = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let cur = (p.hour as u64) * 3600 + (p.minute as u64) * 60 + p.second as u64;
        let target = 8 * 3600;
        let secs = if cur < target {
            target - cur
        } else {
            86400 - cur + target
        };
        pause::set_until(now_sec + secs, "明早 08:00".to_string());
        self.say("塔菲到明早再说话喵");
    }

    fn resume(&mut self) {
        pause::clear();
        self.say("塔菲回来啦喵");
    }

    fn reset_position(&mut self) {
        let area = window::work_area();
        self.x = area.right - self.w - 40;
        self.y = area.bottom - self.h;
        self.home_x = self.x;
        self.home_y = self.y;
        window::move_to(self.hwnd, self.x, self.y);
        self.say("塔菲回右下角喵");
        self.dirty = true;
        self.save_position();
    }

    fn reset_all(&mut self) {
        self.mode = Mode::Normal;
        self.scale = DEFAULT_SCALE;
        self.rebuild_surface();
        self.reset_position();
        self.say("设置恢复默认喵");
    }

    fn rebuild_surface(&mut self) {
        let (cw, ch, w, h) = layout(self.scale);
        let Some(canvas) = Canvas::new(w, h) else { return };
        let Some(painter) = TextPainter::new(canvas.bits, w, h) else { return };
        self.canvas = canvas;
        self.painter = painter;
        self.cw = cw;
        self.ch = ch;
        self.w = w;
        self.h = h;

        let area = window::work_area();
        if self.x + w > area.right {
            self.x = area.right - w - 40;
        }
        if self.y + h > area.bottom {
            self.y = area.bottom - h;
        }
        self.home_x = self.x;
        self.home_y = self.y;
        window::resize(self.hwnd, self.x, self.y, w, h);
        self.dirty = true;
        self.paint();
    }

    /// 菜单内容：只读状态，必须在锁内取、锁外弹（`TrackPopupMenu` 会转消息循环）。
    fn pet_items(&self) -> Vec<Item> {
        vec![
            Item::action(14, "设置面板…"),
            Item::sep(),
            Item::action(1, "说句话"),
            Item::action(2, "挥挥手"),
            Item::action(3, "跳一下"),
            Item::action(4, "走两步"),
            Item::sep(),
            Item::checked(5, "回到右下角", false),
            Item::action(15, if pause::is_paused() { "取消安静" } else { "安静 1 小时" }),
            Item::sep(),
            Item::checked(6, "安静", self.mode == Mode::Quiet),
            Item::checked(7, "正常", self.mode == Mode::Normal),
            Item::checked(8, "话痨", self.mode == Mode::Chatty),
            Item::sep(),
            Item::checked(9, "0.6x", (self.scale - SCALE_SMALL).abs() < 0.01),
            Item::checked(10, "0.75x", (self.scale - DEFAULT_SCALE).abs() < 0.01),
            Item::checked(11, "1.0x", (self.scale - SCALE_LARGE).abs() < 0.01),
            Item::sep(),
            Item::action(12, "退出"),
        ]
    }

    fn tray_items(&self) -> Vec<Item> {
        vec![
            Item::action(5, "把塔菲叫回来"),
            Item::action(15, if pause::is_paused() { "取消安静" } else { "安静 1 小时" }),
            Item::action(14, "设置面板…"),
            Item::sep(),
            Item::checked(6, "安静", self.mode == Mode::Quiet),
            Item::checked(7, "正常", self.mode == Mode::Normal),
            Item::checked(8, "话痨", self.mode == Mode::Chatty),
            Item::sep(),
            Item::checked(9, "0.6x", (self.scale - SCALE_SMALL).abs() < 0.01),
            Item::checked(10, "0.75x", (self.scale - DEFAULT_SCALE).abs() < 0.01),
            Item::checked(11, "1.0x", (self.scale - SCALE_LARGE).abs() < 0.01),
            Item::sep(),
            Item::checked(13, "开机自启", autostart::is_enabled()),
            Item::sep(),
            Item::action(12, "退出"),
        ]
    }

    fn command(&mut self, cmd: u32) {
        match cmd {
            1 => {
                let line = dialogue::line("chat", &mut self.rng);
                self.say(&line);
            }
            2 => {
                self.beh.reset(&mut self.anim);
                self.anim.play(ROW_WAVE, false);
                self.dirty = true;
            }
            3 => {
                self.beh.reset(&mut self.anim);
                self.anim.play(ROW_JUMP, false);
                self.dirty = true;
            }
            4 => {
                let screen_w = window::work_area().right;
                let mut world = World {
                    x: self.x,
                    home_x: self.home_x,
                    w: self.w,
                    screen_w,
                    cursor_near: self.cursor_near(),
                };
                self.beh.request_walk(&mut self.rng, &mut self.anim, &mut world);
                self.dirty = true;
            }
            5 => self.recall(),
            6 => self.set_mode(Mode::Quiet),
            7 => self.set_mode(Mode::Normal),
            8 => self.set_mode(Mode::Chatty),
            9 => self.set_scale(SCALE_SMALL),
            10 => self.set_scale(DEFAULT_SCALE),
            11 => self.set_scale(SCALE_LARGE),
            12 => {
                // 不能在持锁时 DestroyWindow：WM_DESTROY 会再抢同一把锁，直接死锁。
                self.quitting = true;
                self.save_position();
                unsafe { PostMessageW(self.hwnd, WM_CLOSE, 0, 0) };
            }
            13 => {
                let exe = std::env::current_exe().unwrap_or_default();
                if autostart::is_enabled() {
                    autostart::disable();
                    self.say("开机不自动出来喵");
                } else {
                    autostart::enable(&exe.to_string_lossy());
                    self.say("开机塔菲会来喵");
                }
            }
            14 => {
                // 不在这里建窗口：本函数是在持锁时被调用的，建窗会把消息循环带回锁里。
                unsafe { PostMessageW(self.hwnd, WM_APP + 7, 0, 0) };
            }
            15 => {
                if pause::is_paused() {
                    self.resume();
                } else {
                    self.pause_one_hour();
                }
            }
            16 => self.pause_until_morning(),
            17 => self.resume(),
            18 => self.reset_position(),
            19 => self.reset_all(),
            _ => {}
        }
        if self.dirty {
            self.paint();
        }
        ui::refresh();
    }

    fn on_down(&mut self) {
        let mut p = Point::default();
        unsafe {
            GetCursorPos(&mut p);
            SetCapture(self.hwnd);
        }
        self.dragging = true;
        self.moved = false;
        self.press = p;
        self.press_at = Instant::now();
        self.win0 = Point { x: self.x, y: self.y };
    }

    fn on_move(&mut self) {
        if !self.dragging {
            return;
        }
        let mut p = Point::default();
        unsafe { GetCursorPos(&mut p) };
        let dx = p.x - self.press.x;
        let dy = p.y - self.press.y;
        if dx.abs() > CLICK_DRAG_THRESHOLD || dy.abs() > CLICK_DRAG_THRESHOLD {
            self.moved = true;
        }
        if self.moved {
            self.x = self.win0.x + dx;
            self.y = self.win0.y + dy;
            window::move_to(self.hwnd, self.x, self.y);
        }
    }

    fn on_up(&mut self) {
        unsafe { ReleaseCapture() };
        let was_drag = self.moved;
        self.dragging = false;
        if was_drag {
            self.home_x = self.x;
            self.home_y = self.y;
            self.save_position();
        } else if self.press_at.elapsed().as_millis() < CLICK_MAX_MS {
            self.click_react();
            self.paint();
        }
    }
}

/// Explorer 重启后会广播 TaskbarCreated，收到就补回托盘图标。
static TASKBAR_MSG: OnceLock<u32> = OnceLock::new();

/// 弹宠物右键菜单：取状态时短暂持锁，弹菜单和收命令都在锁外，避免模态循环里抢锁死锁。
fn show_pet_menu(hwnd: HWND) {
    let mut p = Point::default();
    unsafe { GetCursorPos(&mut p) };
    let items = match APP.get() {
        Some(m) => match m.lock() {
            Ok(app) => app.pet_items(),
            Err(_) => return,
        },
        None => return,
    };
    let cmd = menu::popup(hwnd, p.x, p.y, &items);
    if cmd != 0 {
        if let Some(m) = APP.get() {
            if let Ok(mut app) = m.lock() {
                app.command(cmd);
            }
        }
    }
}

fn show_tray_menu(hwnd: HWND) {
    let mut p = Point::default();
    unsafe { GetCursorPos(&mut p) };
    let items = match APP.get() {
        Some(m) => match m.lock() {
            Ok(app) => app.tray_items(),
            Err(_) => return,
        },
        None => return,
    };
    let cmd = menu::popup(hwnd, p.x, p.y, &items);
    if cmd != 0 {
        if let Some(m) = APP.get() {
            if let Ok(mut app) = m.lock() {
                app.command(cmd);
            }
        }
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            // 必须校验，否则 Windows 会不停补发 WM_PAINT，把 WM_TIMER 饿死
            unsafe {
                let mut ps = PaintStruct {
                    hdc: 0,
                    f_erase: 0,
                    rc_paint: Rect::default(),
                    f_restore: 0,
                    f_inc_update: 0,
                    reserved: [0; 32],
                };
                BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTCLIENT,
        WM_TIMER => {
            if let Some(m) = APP.get() {
                if let Ok(mut app) = m.lock() {
                    match wp {
                        1 => app.anim_tick(),
                        2 => app.logic_tick(),
                        3 => app.retry_tray(),
                        _ => {}
                    }
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            if let Some(m) = APP.get() {
                if let Ok(mut app) = m.lock() {
                    app.on_down();
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if let Some(m) = APP.get() {
                if let Ok(mut app) = m.lock() {
                    app.on_move();
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(m) = APP.get() {
                if let Ok(mut app) = m.lock() {
                    app.on_up();
                }
            }
            0
        }
        WM_RBUTTONUP => {
            show_pet_menu(hwnd);
            0
        }
        m if m == WM_APP + 1 => {
            let ev = (lp as usize) & 0xFFFF;
            if ev == WM_RBUTTONUP as usize {
                show_tray_menu(hwnd);
            } else if ev == 0x0203 {
                if let Some(appm) = APP.get() {
                    if let Ok(mut app) = appm.lock() {
                        app.recall();
                        app.paint();
                    }
                }
            }
            0
        }
        m if m == WM_APP + 3 => {
            if let Some(appm) = APP.get() {
                if let Ok(mut app) = appm.lock() {
                    app.recall();
                    app.paint();
                }
            }
            0
        }
        // 设置面板回投的命令
        m if m == WM_APP + 5 => {
            let cmd = wp as u32;
            if let Some(appm) = APP.get() {
                if let Ok(mut app) = appm.lock() {
                    app.command(cmd);
                }
            }
            0
        }
        // 打开设置面板：必须在锁外做，建窗会同步派发一堆消息
        m if m == WM_APP + 7 => {
            ui::open(hwnd);
            0
        }
        WM_CLOSE => {
            if let Some(appm) = APP.get() {
                if let Ok(mut app) = appm.lock() {
                    app.save_position();
                }
            }
            tray::remove(hwnd);
            ui::close();
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_DESTROY => {
            if let Some(appm) = APP.get() {
                if let Ok(app) = appm.lock() {
                    if app.tray_added {
                        tray::remove(app.hwnd);
                    }
                }
            }
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => {
            if let Some(&created) = TASKBAR_MSG.get() {
                if created != 0 && msg == created && APP.get().is_some() {
                    let ok = tray::add(hwnd, APP_TITLE);
                    if let Some(m) = APP.get() {
                        if let Ok(mut app) = m.lock() {
                            app.tray_added = ok;
                        }
                    }
                    return 0;
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
    }
}

pub fn run() {
    crate::diag::init();
    unsafe {
        SetProcessDpiAwarenessContext(-4);
    }

    // 单实例：已经有塔菲就把它叫回来，自己退出
    let mutex_name = wide("Global\\TaffyPetRS");
    unsafe {
        let _mutex = CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let class = wide(WINDOW_CLASS);
            let other = FindWindowW(class.as_ptr(), std::ptr::null());
            if other != 0 {
                PostMessageW(other, WM_APP + 3, 0, 0);
            }
            return;
        }
    }

    let settings = Settings::load();
    dialogue::ensure_file();
    triggers::ensure_file();
    stats::init();
    let (_, _, w, h) = layout(settings.scale);

    let mut token: usize = 0;
    unsafe {
        let input = GdiplusStartupInput {
            version: 1,
            callback: std::ptr::null_mut(),
            suppress_bg: 0,
            suppress_codecs: 0,
        };
        if GdiplusStartup(&mut token, &input, std::ptr::null_mut()) != 0 {
            crate::diag::log("GDI+ 启动失败");
            return;
        }
    }

    let hwnd = unsafe { window::create(WINDOW_CLASS, APP_TITLE, w, h, wnd_proc) };
    if hwnd == 0 {
        crate::diag::log("窗口创建失败");
        return;
    }

    unsafe {
        let created = wide("TaskbarCreated");
        let _ = TASKBAR_MSG.set(RegisterWindowMessageW(created.as_ptr()));
        let icon = tray::app_icon();
        if icon != 0 {
            SendMessageW(hwnd, WM_SETICON, 1, icon); // ICON_BIG
            SendMessageW(hwnd, WM_SETICON, 0, icon); // ICON_SMALL
        }
    }

    let Some(app) = App::new(hwnd, &settings, token) else {
        crate::diag::log("初始化失败（素材或画布）");
        return;
    };

    let tray_ok = tray::add(hwnd, APP_TITLE);
    let mut app = app;
    app.tray_added = tray_ok;

    // SET-01：首次运行就把默认配置落盘，之后所有改动才有基准
    if !settings::file().exists() {
        Settings {
            mode: app.mode,
            scale: app.scale,
            x: Some(app.x),
            y: Some(app.y),
        }
        .save();
    }

    let _ = APP.set(Mutex::new(app));
    crate::diag::log(&format!("托盘图标: {}", if tray_ok { "已添加" } else { "添加失败" }));

    window::show(hwnd);
    unsafe {
        SetTimer(hwnd, 1, ANIM_TICK_MS, std::ptr::null());
        SetTimer(hwnd, 2, LOGIC_MS_PLACEHOLDER, std::ptr::null());
        SetTimer(hwnd, 3, 3000, std::ptr::null());
    }

    // 天气线程：延迟 3 秒拉第一次，之后按 triggers.ini 的间隔拉
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(3));
        loop {
            let cfg = triggers::snapshot();
            if cfg.weather.enabled {
                scheduler::fetch_weather();
            }
            std::thread::sleep(Duration::from_secs(cfg.weather.interval_s.max(60)));
        }
    });

    crate::diag::log(&format!(
        "启动 {} v{} | 素材 {} 字节 | {}",
        APP_NAME,
        env!("CARGO_PKG_VERSION"),
        SHEET_W * SHEET_H * 4,
        settings::file().display()
    ));

    unsafe {
        let mut msg = Msg {
            hwnd: 0,
            message: 0,
            w_param: 0,
            l_param: 0,
            time: 0,
            pt: Point::default(),
            private: 0,
        };
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        GdiplusShutdown(token);
    }
}

const LOGIC_MS_PLACEHOLDER: u32 = LOGIC_TICK_MS;
