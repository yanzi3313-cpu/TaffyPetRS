//! 检查 GitHub 最新 release。网络请求放后台线程，完成后叫面板重画。

use std::sync::{Mutex, OnceLock};

use crate::platform::ffi::PostMessageW;

const WM_UI_REFRESH: u32 = 0x8006;

#[derive(Clone, Debug)]
enum State {
    Idle,
    Checking,
    Latest(String),
    Newer(String),
    Failed(String),
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| Mutex::new(State::Idle))
}

pub fn text() -> String {
    match state().lock() {
        Ok(s) => match &*s {
            State::Idle => "点右边检查新版本".to_string(),
            State::Checking => "正在检查…".to_string(),
            State::Latest(v) => format!("已是最新 v{v}"),
            State::Newer(v) => format!("有新版本 v{v}，去仓库看看"),
            State::Failed(e) => format!("检查失败：{e}"),
        },
        Err(_) => "检查失败".to_string(),
    }
}

pub fn busy() -> bool {
    matches!(*state().lock().unwrap(), State::Checking)
}

pub fn check_async(hwnd: isize) {
    if busy() {
        return;
    }
    if let Ok(mut s) = state().lock() {
        *s = State::Checking;
    }
    std::thread::spawn(move || {
        let result = crate::platform::net::get(
            "api.github.com",
            "/repos/yanzi3313-cpu/TaffyPetRS/releases/latest",
        );
        let next = match result {
            Some(body) => match field(&body, "\"tag_name\":") {
                Some(tag) => {
                    let latest = tag.trim_start_matches('v').trim().to_string();
                    if newer(&latest, env!("CARGO_PKG_VERSION")) {
                        State::Newer(latest)
                    } else {
                        State::Latest(latest)
                    }
                }
                None => State::Failed("没有 release".to_string()),
            },
            None => State::Failed("网络不通".to_string()),
        };
        if let Ok(mut s) = state().lock() {
            *s = next.clone();
        }
        crate::diag::log(&format!("update: {next:?}"));
        unsafe {
            PostMessageW(hwnd, WM_UI_REFRESH, 0, 0);
        }
    });
}

fn field(body: &str, key: &str) -> Option<String> {
    let i = body.find(key)? + key.len();
    let rest = &body[i..];
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn newer(a: &str, b: &str) -> bool {
    let pa: Vec<u32> = a.split('.').filter_map(|x| x.parse().ok()).collect();
    let pb: Vec<u32> = b.split('.').filter_map(|x| x.parse().ok()).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).copied().unwrap_or(0);
        let y = pb.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}
