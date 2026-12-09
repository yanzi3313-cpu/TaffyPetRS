//! 免打扰状态：只存在内存里，重启就恢复。
//! UI 和桌宠共享这个状态，避免面板显示和实际行为对不上。

use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

struct State {
    until: u64,
    label: String,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            until: 0,
            label: String::new(),
        })
    })
}

pub fn set_until(epoch: u64, label: String) {
    if let Ok(mut s) = state().lock() {
        s.until = epoch;
        s.label = label;
    }
}

pub fn clear() {
    if let Ok(mut s) = state().lock() {
        s.until = 0;
        s.label.clear();
    }
}

pub fn is_paused() -> bool {
    if let Ok(s) = state().lock() {
        return s.until > now_unix();
    }
    false
}

/// 已经到期就清掉，返回是否还处于安静中。
pub fn check() -> bool {
    if let Ok(mut s) = state().lock() {
        if s.until != 0 && s.until <= now_unix() {
            s.until = 0;
            s.label.clear();
            return false;
        }
        return s.until > now_unix();
    }
    false
}

pub fn label() -> String {
    if let Ok(s) = state().lock() {
        if s.until > now_unix() {
            if s.label.is_empty() {
                return "安静中".to_string();
            }
            return format!("安静中 · {}", s.label);
        }
    }
    String::new()
}
