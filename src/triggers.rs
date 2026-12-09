//! 提醒触发条件：`%APPDATA%\TaffyPetRS\triggers.ini`。
//!
//! 每个事件一段，`enabled=1/0` 开关，`start`/`end` 是 `HH:MM`，
//! `interval_min` 是间隔分钟。改完保存后下一次 tick 自动生效。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

#[derive(Clone, Copy)]
pub struct Event {
    pub enabled: bool,
    pub start_min: i32,
    pub end_min: i32,
    pub interval_s: u64,
}

impl Event {
    pub fn in_window(&self, now_min: i32) -> bool {
        if self.start_min <= self.end_min {
            now_min >= self.start_min && now_min <= self.end_min
        } else {
            now_min >= self.start_min || now_min <= self.end_min
        }
    }
}

#[derive(Clone)]
pub struct Triggers {
    pub greet: bool,
    pub water: Event,
    pub rest: Event,
    pub lunch: Event,
    pub dinner: Event,
    pub offwork: Event,
    pub chat: bool,
    pub chat_min_s: u64,
    pub chat_max_s: u64,
    pub weather: Event,
}

impl Default for Triggers {
    fn default() -> Self {
        Self {
            greet: true,
            water: Event { enabled: true, start_min: 9 * 60, end_min: 22 * 60, interval_s: 3600 },
            rest: Event { enabled: true, start_min: 9 * 60, end_min: 21 * 60, interval_s: 4200 },
            lunch: Event { enabled: true, start_min: 11 * 60 + 30, end_min: 12 * 60 + 30, interval_s: 0 },
            dinner: Event { enabled: true, start_min: 17 * 60 + 30, end_min: 18 * 60 + 30, interval_s: 0 },
            offwork: Event { enabled: true, start_min: 17 * 60 + 30, end_min: 18 * 60 + 30, interval_s: 0 },
            chat: true,
            chat_min_s: 180,
            chat_max_s: 360,
            weather: Event { enabled: true, start_min: 0, end_min: 24 * 60 - 1, interval_s: 1800 },
        }
    }
}

struct Data {
    cfg: Triggers,
    mtime: Option<SystemTime>,
    loaded: bool,
}

static DATA: OnceLock<Mutex<Data>> = OnceLock::new();

fn data() -> &'static Mutex<Data> {
    DATA.get_or_init(|| {
        Mutex::new(Data {
            cfg: Triggers::default(),
            mtime: None,
            loaded: false,
        })
    })
}

pub fn path() -> PathBuf {
    crate::settings::dir().join("triggers.ini")
}

fn mtime() -> Option<SystemTime> {
    std::fs::metadata(path()).ok().and_then(|m| m.modified().ok())
}

fn parse_time(s: &str) -> Option<i32> {
    let (h, m) = s.trim().split_once(':')?;
    let h: i32 = h.trim().parse().ok()?;
    let m: i32 = m.trim().parse().ok()?;
    if (0..=23).contains(&h) && (0..=59).contains(&m) {
        Some(h * 60 + m)
    } else {
        None
    }
}

fn bool_of(s: &str) -> bool {
    matches!(s.trim(), "1" | "true" | "yes" | "on")
}

fn parse(text: &str) -> Triggers {
    let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut current = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if current.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            sections
                .entry(current.clone())
                .or_default()
                .insert(k.trim().to_string(), v.trim().to_string());
        }
    }

    let mut t = Triggers::default();
    if let Some(s) = sections.get("greet") {
        if let Some(v) = s.get("enabled") {
            t.greet = bool_of(v);
        }
    }
    if let Some(s) = sections.get("water") {
        apply_event(&mut t.water, s);
    }
    if let Some(s) = sections.get("rest") {
        apply_event(&mut t.rest, s);
    }
    if let Some(s) = sections.get("lunch") {
        apply_event(&mut t.lunch, s);
    }
    if let Some(s) = sections.get("dinner") {
        apply_event(&mut t.dinner, s);
    }
    if let Some(s) = sections.get("offwork") {
        apply_event(&mut t.offwork, s);
    }
    if let Some(s) = sections.get("chat") {
        if let Some(v) = s.get("enabled") {
            t.chat = bool_of(v);
        }
        if let Some(v) = s.get("min_min").and_then(|x| x.parse::<u64>().ok()) {
            t.chat_min_s = v.max(1) * 60;
        }
        if let Some(v) = s.get("max_min").and_then(|x| x.parse::<u64>().ok()) {
            t.chat_max_s = v.max(1) * 60;
        }
        if t.chat_max_s < t.chat_min_s {
            t.chat_max_s = t.chat_min_s;
        }
    }
    if let Some(s) = sections.get("weather") {
        apply_event(&mut t.weather, s);
    }
    t
}

fn apply_event(e: &mut Event, s: &HashMap<String, String>) {
    if let Some(v) = s.get("enabled") {
        e.enabled = bool_of(v);
    }
    if let Some(v) = s.get("start").and_then(|x| parse_time(x)) {
        e.start_min = v;
    }
    if let Some(v) = s.get("end").and_then(|x| parse_time(x)) {
        e.end_min = v;
    }
    if let Some(v) = s.get("interval_min").and_then(|x| x.parse::<u64>().ok()) {
        e.interval_s = v.max(1) * 60;
    }
}

fn load_locked(d: &mut Data) {
    let now = mtime();
    if d.loaded && d.mtime == now {
        return;
    }
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    if text.trim().is_empty() {
        d.cfg = Triggers::default();
    } else {
        d.cfg = parse(&text);
    }
    d.mtime = now;
    d.loaded = true;
}

pub fn reload() {
    if let Ok(mut d) = data().lock() {
        d.loaded = false;
        d.mtime = None;
        load_locked(&mut d);
    }
}

pub fn snapshot() -> Triggers {
    if let Ok(mut d) = data().lock() {
        load_locked(&mut d);
        d.cfg.clone()
    } else {
        Triggers::default()
    }
}

pub fn ensure_file() {
    let p = path();
    if p.exists() {
        return;
    }
    let _ = std::fs::create_dir_all(crate::settings::dir());
    let _ = std::fs::write(&p, template());
}

pub fn reset_file() {
    let _ = std::fs::remove_file(path());
    ensure_file();
    reload();
}

fn template() -> String {
    let mut s = String::new();
    s.push_str("# 塔菲提醒设置 v0.4\n");
    s.push_str("# enabled=1 开启，0 关闭；start/end 用 HH:MM；interval_min 是分钟。\n");
    s.push_str("# 改完保存，下一分钟自动生效。\n\n");

    s.push_str("[greet]\n# 时段问候\nenabled=1\n\n");
    s.push_str("[water]\n# 喝水提醒\nenabled=1\nstart=09:00\nend=22:00\ninterval_min=60\n\n");
    s.push_str("[rest]\n# 久坐提醒\nenabled=1\nstart=09:00\nend=21:00\ninterval_min=70\n\n");
    s.push_str("[lunch]\n# 午饭提醒\nenabled=1\nstart=11:30\nend=12:30\n\n");
    s.push_str("[dinner]\n# 晚饭提醒\nenabled=1\nstart=17:30\nend=18:30\n\n");
    s.push_str("[offwork]\n# 下班提醒\nenabled=1\nstart=17:30\nend=18:30\n\n");
    s.push_str("[chat]\n# 话痨档闲聊间隔（分钟，随机取 min–max）\nenabled=1\nmin_min=3\nmax_min=6\n\n");
    s.push_str("[weather]\n# 天气提醒（每 interval_min 分钟拉一次）\nenabled=1\ninterval_min=30\n");
    s
}
