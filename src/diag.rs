//! 诊断：启动日志与崩溃日志。

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn init() {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(base).join("TaffyPetRS");
    let _ = std::fs::create_dir_all(&dir);
    let _ = LOG_PATH.set(dir.join("run.log"));

    std::panic::set_hook(Box::new(|info| {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        let path = PathBuf::from(base).join("TaffyPetRS").join("crash.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let now = crate::scheduler::now_parts();
            let _ = writeln!(
                f,
                "[{:04}-{:02}-{:02} {:02}:{:02}:{:02}] {} v{} panicked: {}",
                now.year,
                now.month,
                now.day,
                now.hour,
                now.minute,
                now.second,
                crate::constants::APP_NAME,
                env!("CARGO_PKG_VERSION"),
                info
            );
        }
    }));
}

pub fn log(line: &str) {
    if let Some(path) = LOG_PATH.get() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let now = crate::scheduler::now_parts();
            let _ = writeln!(
                f,
                "[{:04}-{:02}-{:02} {:02}:{:02}:{:02}] {}",
                now.year, now.month, now.day, now.hour, now.minute, now.second, line
            );
        }
    }
}
