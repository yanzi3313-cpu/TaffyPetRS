//! 配置持久化：档位、缩放、位置。

use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Quiet,
    Normal,
    Chatty,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Quiet => "quiet",
            Mode::Normal => "normal",
            Mode::Chatty => "chatty",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Quiet => "安静",
            Mode::Normal => "正常",
            Mode::Chatty => "话痨",
        }
    }

    pub fn from_str(s: &str) -> Mode {
        match s.trim() {
            "quiet" => Mode::Quiet,
            "chatty" => Mode::Chatty,
            _ => Mode::Normal,
        }
    }
}

#[derive(Clone)]
pub struct Settings {
    pub mode: Mode,
    pub scale: f32,
    pub x: Option<i32>,
    pub y: Option<i32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Normal,
            scale: crate::constants::DEFAULT_SCALE,
            x: None,
            y: None,
        }
    }
}

pub fn dir() -> PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("TaffyPetRS")
}

pub fn file() -> PathBuf {
    dir().join("settings.ini")
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings::default();
        let text = match std::fs::read_to_string(file()) {
            Ok(t) => t,
            Err(_) => return s,
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            match k.trim() {
                "mode" => s.mode = Mode::from_str(v),
                "scale" => {
                    if let Ok(f) = v.trim().parse::<f32>() {
                        if (0.5..=1.5).contains(&f) {
                            s.scale = f;
                        }
                    }
                }
                "x" => s.x = v.trim().parse::<i32>().ok(),
                "y" => s.y = v.trim().parse::<i32>().ok(),
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(dir());
        let body = format!(
            "mode={}\nscale={}\nx={}\ny={}\n",
            self.mode.as_str(),
            self.scale,
            self.x.map(|v| v.to_string()).unwrap_or_default(),
            self.y.map(|v| v.to_string()).unwrap_or_default()
        );
        let _ = std::fs::write(file(), body);
    }
}
