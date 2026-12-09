//! 台词库：默认台词 + 用户可编辑的 `%APPDATA%\TaffyPetRS\dialog.txt`。
//!
//! 文件格式：
//! ```text
//! [water]
//! 喝口水喵
//! 再喝一口喵
//!
//! [chat+]
//! 这句会追加到默认闲聊后面
//! ```
//! `[分类]` 替换默认池，`[分类+]` 追加。改完保存后下一句自动生效。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use crate::rng::Rng;

const NIGHT: [&str; 3] = ["夜深了喵，早点睡喵", "这个点该睡啦喵", "塔菲也困了喵"];
const MORNING: [&str; 3] = ["早上好喵，今天也加油喵", "早安喵，先喝口水喵", "起床啦喵，塔菲等你喵"];
const NOON: [&str; 3] = ["中午好喵，饭要好好吃喵", "午休一下喵，别硬撑喵", "中午啦喵，吃饱才有力气喵"];
const AFTERNOON: [&str; 3] = ["下午好喵，快下班了喵", "下午茶时间喵", "再撑一会儿喵，快解放了喵"];
const EVENING: [&str; 3] = ["晚上好喵，今天辛苦啦喵", "回来啦喵，先歇一会儿喵", "晚上好喵，别太累喵"];
const LATE: [&str; 3] = ["该睡了喵，明天见喵", "很晚了喵，去躺平喵", "再熬要变熊猫喵"];

const WATER: [&str; 12] = [
    "喝口水喵，别等渴了喵",
    "水杯见底啦喵，续一杯喵",
    "塔菲提醒你喝水喵",
    "一口水喵，就一口喵",
    "嗓子干了吧喵，喝水喵",
    "喝水时间到喵",
    "补水喵，皮肤会好喵",
    "慢慢喝喵，别呛到喵",
    "今天喝够水了吗喵",
    "杯子空了喵，去接一杯喵",
    "喝水喵，别让嗓子干喵",
    "一口一口来喵",
];

const REST: [&str; 10] = [
    "站起来喵，腿要麻了喵",
    "伸个懒腰喵，肩膀松一下喵",
    "坐太久啦喵，走两步喵",
    "腰会痛的喵，起来动动喵",
    "让眼睛歇会儿喵",
    "塔菲陪你站一会儿喵",
    "扭扭脖子喵",
    "手腕也歇一下喵",
    "起来接杯水喵",
    "别一直盯着屏幕喵",
];

const LUNCH: [&str; 4] = [
    "午饭时间喵，好好吃喵",
    "吃饭啦喵，别对付一口喵",
    "中午吃点热的喵",
    "记得吃饭喵，别饿着喵",
];

const DINNER: [&str; 4] = [
    "晚饭时间喵，吃点好的喵",
    "晚饭别拖太晚喵",
    "吃点热的喵，胃舒服喵",
    "吃完饭再忙喵",
];

const OFFWORK: [&str; 4] = [
    "下班啦喵，辛苦一天了喵",
    "收工喵，回家歇着喵",
    "今天也撑过来了喵",
    "路上小心喵，早点回喵",
];

const CHAT: [&str; 32] = [
    "塔菲在看着你哦喵",
    "灌注塔菲喵～",
    "多穿点衣服喵，别感冒喵",
    "今天也帅帅的喵",
    "塔菲有点无聊喵",
    "摸摸头喵",
    "你在忙什么喵",
    "歇一会儿喵",
    "塔菲陪你喵",
    "记得眨眼睛喵",
    "窗外天气不错喵",
    "要不要伸个懒腰喵",
    "塔菲给你加油喵",
    "别皱眉喵",
    "慢慢来喵，不急喵",
    "塔菲打了个哈欠喵",
    "有点想吃甜的喵",
    "今天也要开心喵",
    "塔菲在这儿喵",
    "喝口茶喵",
    "今天有没有好好吃饭喵",
    "记得抬头看看窗外喵",
    "塔菲给你比个心喵",
    "别老坐着喵",
    "肩膀放松喵",
    "眼睛累不累喵",
    "慢慢喝水喵",
    "今天也辛苦啦喵",
    "塔菲在等你喵",
    "摸鱼一下也没关系喵",
    "记得笑一笑喵",
    "晚上早点睡喵",
];

const RAIN: [&str; 3] = ["快下雨了喵，记得带伞喵", "天阴了喵，伞别忘了喵", "要下雨喵，别淋湿了喵"];
const COLD: [&str; 3] = ["降温了喵，多穿一件喵", "今天冷喵，围巾戴上喵", "风大喵，别冻着喵"];
const HOT: [&str; 3] = ["好热喵，记得防暑喵", "太阳毒喵，多喝水喵", "热坏了喵，躲躲太阳喵"];

const CLICK_WAVE: [&str; 4] = ["嗨喵～", "看到你啦喵", "塔菲在这儿喵", "挥手手喵"];
const CLICK_JUMP: [&str; 4] = ["跳一下喵", "蹦蹦喵", "够到你了喵", "塔菲有精神喵"];
const CLICK_INSPECT: [&str; 4] = ["你在忙什么喵", "塔菲看看你喵", "摸鱼被抓到了喵", "盯——喵"];
const CLICK_SULK: [&str; 4] = ["别戳塔菲喵，会痛的喵", "呜喵……", "再戳要生气喵", "塔菲委屈喵"];

const RECALL: [&str; 1] = ["塔菲在这儿喵～"];

fn defaults(section: &str) -> Option<&'static [&'static str]> {
    Some(match section {
        "greet_night" => &NIGHT,
        "greet_morning" => &MORNING,
        "greet_noon" => &NOON,
        "greet_afternoon" => &AFTERNOON,
        "greet_evening" => &EVENING,
        "greet_late" => &LATE,
        "water" => &WATER,
        "rest" => &REST,
        "lunch" => &LUNCH,
        "dinner" => &DINNER,
        "offwork" => &OFFWORK,
        "chat" => &CHAT,
        "rain" => &RAIN,
        "cold" => &COLD,
        "hot" => &HOT,
        "click_wave" => &CLICK_WAVE,
        "click_jump" => &CLICK_JUMP,
        "click_inspect" => &CLICK_INSPECT,
        "click_sulk" => &CLICK_SULK,
        "recall" => &RECALL,
        _ => return None,
    })
}

struct Data {
    sections: HashMap<String, Vec<String>>,
    mtime: Option<SystemTime>,
    loaded: bool,
}

static DATA: OnceLock<Mutex<Data>> = OnceLock::new();

fn data() -> &'static Mutex<Data> {
    DATA.get_or_init(|| {
        Mutex::new(Data {
            sections: HashMap::new(),
            mtime: None,
            loaded: false,
        })
    })
}

pub fn path() -> PathBuf {
    crate::settings::dir().join("dialog.txt")
}

fn mtime() -> Option<SystemTime> {
    std::fs::metadata(path()).ok().and_then(|m| m.modified().ok())
}

fn parse(text: &str) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    let mut current = String::new();

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let mut name = line[1..line.len() - 1].trim().to_string();
            let is_append = name.ends_with('+');
            if is_append {
                name.pop();
                name = name.trim().to_string();
            }
            if is_append && !out.contains_key(&name) {
                if let Some(d) = defaults(&name) {
                    out.insert(name.clone(), d.iter().map(|s| s.to_string()).collect());
                }
            }
            if !is_append {
                out.insert(name.clone(), Vec::new());
            }
            current = name;
            continue;
        }
        if current.is_empty() {
            continue;
        }
        out.entry(current.clone()).or_default().push(line.to_string());
    }

    // 去掉空池，空池在取词时回落到默认
    out.retain(|_, v| !v.is_empty());
    out
}

fn load_locked(d: &mut Data) {
    let now = mtime();
    if d.loaded && d.mtime == now {
        return;
    }
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    d.sections = parse(&text);
    d.mtime = now;
    d.loaded = true;
}

fn reload_locked(d: &mut Data) {
    d.loaded = false;
    d.mtime = None;
    load_locked(d);
}

fn pick(pool: &[String], rng: &mut Rng) -> String {
    if pool.is_empty() {
        return String::new();
    }
    pool[rng.index(pool.len())].clone()
}

/// 按分类取一句；分类不存在时回落到默认台词。
pub fn line(section: &str, rng: &mut Rng) -> String {
    if let Ok(mut d) = data().lock() {
        load_locked(&mut d);
        if let Some(pool) = d.sections.get(section) {
            if !pool.is_empty() {
                return pick(pool, rng);
            }
        }
    }
    if let Some(pool) = defaults(section) {
        return pool[rng.index(pool.len())].to_string();
    }
    String::new()
}

pub fn greeting(hour: u16, rng: &mut Rng) -> String {
    let section = match hour {
        0..=5 => "greet_night",
        6..=10 => "greet_morning",
        11..=13 => "greet_noon",
        14..=17 => "greet_afternoon",
        18..=22 => "greet_evening",
        _ => "greet_late",
    };
    line(section, rng)
}

pub fn click(kind: &str, rng: &mut Rng) -> String {
    line(kind, rng)
}

pub fn reload() {
    if let Ok(mut d) = data().lock() {
        reload_locked(&mut d);
    }
}

pub fn counts() -> (usize, usize) {
    if let Ok(mut d) = data().lock() {
        load_locked(&mut d);
        let sections = d.sections.len();
        let lines = d.sections.values().map(|v| v.len()).sum();
        return (sections, lines);
    }
    (0, 0)
}

/// 首次运行时生成一份带注释的模板；已存在则不动。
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
    s.push_str("# 塔菲台词 v0.4\n");
    s.push_str("# 一行一句，以 # 开头是注释。\n");
    s.push_str("# [分类] 会替换默认台词；[分类+] 会追加到默认台词后面。\n");
    s.push_str("# 改完保存，点「内容 → 重新加载」，或等下一句话自动生效。\n");
    s.push_str("# 气泡最多两行、每行约 13 个字，太长会省略。\n\n");

    let order: [(&str, &str); 20] = [
        ("greet_night", "深夜问候（0–5 点）"),
        ("greet_morning", "早上问候（6–10 点）"),
        ("greet_noon", "中午问候（11–13 点）"),
        ("greet_afternoon", "下午问候（14–17 点）"),
        ("greet_evening", "晚上问候（18–22 点）"),
        ("greet_late", "深夜问候（23 点）"),
        ("water", "喝水提醒"),
        ("rest", "久坐提醒"),
        ("lunch", "午饭"),
        ("dinner", "晚饭"),
        ("offwork", "下班"),
        ("chat", "闲聊 / 说句话"),
        ("rain", "下雨"),
        ("cold", "降温"),
        ("hot", "高温"),
        ("click_wave", "单击·挥手"),
        ("click_jump", "单击·跳"),
        ("click_inspect", "单击·检视"),
        ("click_sulk", "单击·委屈"),
        ("recall", "叫回右下角"),
    ];

    for (name, title) in order {
        s.push_str(&format!("# {title}\n[{name}]\n"));
        if let Some(d) = defaults(name) {
            for line in d {
                s.push_str(line);
                s.push('\n');
            }
        }
        s.push('\n');
    }
    s
}

/// 气泡排版：按字数硬折行，最多两行，超出截断加省略号。
pub fn wrap(text: &str, per_line: usize, max_lines: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() && out.len() < max_lines {
        let end = (i + per_line).min(chars.len());
        let mut line: String = chars[i..end].iter().collect();
        if end < chars.len() && out.len() + 1 == max_lines {
            line.pop();
            line.push('…');
        }
        out.push(line);
        i = end;
    }
    out
}
