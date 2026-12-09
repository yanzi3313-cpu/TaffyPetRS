//! 事件调度：什么时候开口。只产出文本，不碰渲染。

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::dialogue;
use crate::platform::ffi::{GetLocalTime, SystemTime};
use crate::rng::Rng;
use crate::settings::Mode;
use crate::triggers;

#[derive(Clone, Copy, Default)]
pub struct Parts {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
}

pub fn now_parts() -> Parts {
    let mut t = SystemTime::default();
    unsafe { GetLocalTime(&mut t) };
    Parts {
        year: t.year,
        month: t.month,
        day: t.day,
        hour: t.hour,
        minute: t.minute,
        second: t.second,
    }
}

#[derive(Clone, Copy)]
pub struct Weather {
    pub temp: f64,
    pub precip: f64,
}

static WEATHER: OnceLock<Mutex<Option<Weather>>> = OnceLock::new();

pub fn weather_slot() -> &'static Mutex<Option<Weather>> {
    WEATHER.get_or_init(|| Mutex::new(None))
}

fn slot_of(hour: u16) -> i32 {
    match hour {
        0..=5 => 0,
        6..=10 => 1,
        11..=13 => 2,
        14..=17 => 3,
        18..=22 => 4,
        _ => 5,
    }
}

pub struct Scheduler {
    pub rng: Rng,
    last_greet_slot: i32,
    last_water: Instant,
    last_rest: Instant,
    last_day: u16,
    meal_done: [bool; 2],
    off_done: bool,
    weather_day: u16,
    weather_spoken: [u8; 3],
    pub last_weather_check: Instant,
    last_chat: Instant,
    next_chat_secs: u64,
    last_line: String,
}

impl Scheduler {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            rng: Rng::new(0x51ED_2701_9F3C_88A1),
            last_greet_slot: -1,
            last_water: now,
            last_rest: now,
            last_day: 0,
            meal_done: [false, false],
            off_done: false,
            weather_day: 0,
            weather_spoken: [0; 3],
            last_weather_check: now - Duration::from_secs(3600),
            last_chat: now,
            next_chat_secs: 180,
            last_line: String::new(),
        }
    }

    fn dedup(&mut self, text: String, section: &str) -> String {
        let mut out = text;
        for _ in 0..3 {
            if out != self.last_line {
                break;
            }
            out = dialogue::line(section, &mut self.rng);
        }
        self.last_line = out.clone();
        out
    }

    /// 每秒调用一次；bubble_busy 时先不说话，等气泡空出来再补。
    pub fn tick(&mut self, mode: Mode, bubble_busy: bool) -> Option<String> {
        let now = now_parts();
        let hour = now.hour;
        let minute = now.minute;
        let now_min = (hour * 60 + minute) as i32;
        let cfg = triggers::snapshot();

        if self.last_day != now.day {
            self.last_day = now.day;
            self.meal_done = [false, false];
            self.off_done = false;
        }
        if self.weather_day != now.day {
            self.weather_day = now.day;
            self.weather_spoken = [0; 3];
        }

        if bubble_busy {
            return None;
        }

        // 1. 时段问候
        let slot = slot_of(hour);
        if cfg.greet && slot != self.last_greet_slot {
            self.last_greet_slot = slot;
            return Some(dialogue::greeting(hour, &mut self.rng));
        }

        // 2. 天气（只在真的需要提醒时开口）
        if cfg.weather.enabled {
            if let Some(w) = *weather_slot().lock().unwrap() {
                let mut kind = None;
                if w.precip > 0.0 && self.weather_spoken[0] < 2 {
                    kind = Some(0);
                } else if w.temp <= 5.0 && self.weather_spoken[1] < 2 {
                    kind = Some(1);
                } else if w.temp >= 32.0 && self.weather_spoken[2] < 2 {
                    kind = Some(2);
                }
                if let Some(k) = kind {
                    self.weather_spoken[k] += 1;
                    let (section, line) = match k {
                        0 => ("rain", dialogue::line("rain", &mut self.rng)),
                        1 => ("cold", dialogue::line("cold", &mut self.rng)),
                        _ => ("hot", dialogue::line("hot", &mut self.rng)),
                    };
                    return Some(self.dedup(line, section));
                }
            }
        }

        // 安静档：只留问候与天气，其余事件一律不开口
        if mode == Mode::Quiet {
            return None;
        }

        // 3. 喝水
        if cfg.water.enabled
            && cfg.water.in_window(now_min)
            && self.last_water.elapsed() >= Duration::from_secs(cfg.water.interval_s)
        {
            self.last_water = Instant::now();
            crate::stats::inc_water();
            let line = dialogue::line("water", &mut self.rng);
            return Some(self.dedup(line, "water"));
        }

        // 4. 久坐
        if cfg.rest.enabled
            && cfg.rest.in_window(now_min)
            && self.last_rest.elapsed() >= Duration::from_secs(cfg.rest.interval_s)
        {
            self.last_rest = Instant::now();
            let line = dialogue::line("rest", &mut self.rng);
            return Some(self.dedup(line, "rest"));
        }

        // 5. 饭点 / 下班
        if cfg.lunch.enabled && cfg.lunch.in_window(now_min) && !self.meal_done[0] {
            self.meal_done[0] = true;
            let line = dialogue::line("lunch", &mut self.rng);
            return Some(self.dedup(line, "lunch"));
        }
        if cfg.dinner.enabled && cfg.dinner.in_window(now_min) && !self.meal_done[1] {
            self.meal_done[1] = true;
            let line = dialogue::line("dinner", &mut self.rng);
            return Some(self.dedup(line, "dinner"));
        }
        if cfg.offwork.enabled && cfg.offwork.in_window(now_min) && !self.off_done {
            self.off_done = true;
            let line = dialogue::line("offwork", &mut self.rng);
            return Some(self.dedup(line, "offwork"));
        }

        // 6. 话痨档闲聊
        if mode == Mode::Chatty
            && cfg.chat
            && self.last_chat.elapsed() >= Duration::from_secs(self.next_chat_secs)
        {
            self.last_chat = Instant::now();
            self.next_chat_secs = self.rng.u64_range(cfg.chat_min_s, cfg.chat_max_s);
            let line = dialogue::line("chat", &mut self.rng);
            return Some(self.dedup(line, "chat"));
        }

        None
    }

    pub fn on_user_spoke(&mut self) {
        self.last_chat = Instant::now();
        let cfg = triggers::snapshot();
        self.next_chat_secs = self.rng.u64_range(cfg.chat_min_s, cfg.chat_max_s);
    }
}

/// 拉一次天气并写进全局槽位；失败静默。
pub fn fetch_weather() {
    let body = match crate::platform::net::get(
        "api.open-meteo.com",
        "/v1/forecast?latitude=31.2304&longitude=121.4737&current=temperature_2m,precipitation&timezone=Asia%2FShanghai",
    ) {
        Some(b) => b,
        None => return,
    };
    let temp = field(&body, "\"temperature_2m\":");
    let precip = field(&body, "\"precipitation\":");
    if let (Some(t), Some(p)) = (temp, precip) {
        if let Ok(mut slot) = weather_slot().lock() {
            *slot = Some(Weather { temp: t, precip: p });
        }
    }
}

fn field(body: &str, key: &str) -> Option<f64> {
    let i = body.find(key)? + key.len();
    let rest = &body[i..];
    let end = rest
        .find(|c: char| c == ',' || c == '}')
        .unwrap_or(rest.len());
    rest[..end].trim().parse::<f64>().ok()
}
