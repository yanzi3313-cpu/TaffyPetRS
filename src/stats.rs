//! 轻量统计：首次运行时间、喝水次数、说话次数。
//! 存在 `%APPDATA%\TaffyPetRS\stats.txt`，给首页状态卡用。

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

struct Stats {
    first_unix: u64,
    water: u32,
    speak: u32,
}

static DATA: OnceLock<Mutex<Stats>> = OnceLock::new();

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn path() -> PathBuf {
    crate::settings::dir().join("stats.txt")
}

fn data() -> &'static Mutex<Stats> {
    DATA.get_or_init(|| {
        let mut s = Stats {
            first_unix: now_unix(),
            water: 0,
            speak: 0,
        };
        if let Ok(text) = std::fs::read_to_string(path()) {
            for line in text.lines() {
                let Some((k, v)) = line.split_once('=') else { continue };
                match k.trim() {
                    "first_unix" => {
                        if let Ok(n) = v.trim().parse::<u64>() {
                            if n > 0 {
                                s.first_unix = n;
                            }
                        }
                    }
                    "water" => s.water = v.trim().parse().unwrap_or(0),
                    "speak" => s.speak = v.trim().parse().unwrap_or(0),
                    _ => {}
                }
            }
        }
        Mutex::new(s)
    })
}

fn save(s: &Stats) {
    let _ = std::fs::create_dir_all(crate::settings::dir());
    let _ = std::fs::write(
        path(),
        format!(
            "first_unix={}\nwater={}\nspeak={}\n",
            s.first_unix, s.water, s.speak
        ),
    );
}

pub fn init() {
    if let Ok(s) = data().lock() {
        if !path().exists() {
            save(&s);
        }
    }
}

pub fn inc_water() {
    if let Ok(mut s) = data().lock() {
        s.water = s.water.saturating_add(1);
        save(&s);
    }
}

pub fn inc_speak() {
    if let Ok(mut s) = data().lock() {
        s.speak = s.speak.saturating_add(1);
        save(&s);
    }
}

pub fn days() -> u64 {
    if let Ok(s) = data().lock() {
        let now = now_unix();
        return now.saturating_sub(s.first_unix) / 86400 + 1;
    }
    1
}

pub fn line() -> String {
    if let Ok(s) = data().lock() {
        let now = now_unix();
        let days = now.saturating_sub(s.first_unix) / 86400 + 1;
        return format!("陪伴第 {} 天 · 喝水 {} 次 · 说话 {} 句", days, s.water, s.speak);
    }
    "陪伴第 1 天".to_string()
}
