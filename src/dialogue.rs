//! 台词库：全部“喵”口吻、单句 ≤14 字。
//! 只提供取词函数，不决定什么时候说。

use crate::rng::Rng;

const NIGHT: [&str; 3] = ["夜深了喵，早点睡喵", "这个点该睡啦喵", "塔菲也困了喵"];
const MORNING: [&str; 3] = ["早上好喵，今天也加油喵", "早安喵，先喝口水喵", "起床啦喵，塔菲等你喵"];
const NOON: [&str; 3] = ["中午好喵，饭要好好吃喵", "午休一下喵，别硬撑喵", "中午啦喵，吃饱才有力气喵"];
const AFTERNOON: [&str; 3] = ["下午好喵，快下班了喵", "下午茶时间喵", "再撑一会儿喵，快解放了喵"];
const EVENING: [&str; 3] = ["晚上好喵，今天辛苦啦喵", "回来啦喵，先歇一会儿喵", "晚上好喵，别太累喵"];
const LATE: [&str; 3] = ["该睡了喵，明天见喵", "很晚了喵，去躺平喵", "再熬要变熊猫喵"];

const WATER: [&str; 8] = [
    "喝口水喵，别等渴了喵",
    "水杯见底啦喵，续一杯喵",
    "塔菲提醒你喝水喵",
    "一口水喵，就一口喵",
    "嗓子干了吧喵，喝水喵",
    "喝水时间到喵",
    "补水喵，皮肤会好喵",
    "慢慢喝喵，别呛到喵",
];

const REST: [&str; 6] = [
    "站起来喵，腿要麻了喵",
    "伸个懒腰喵，肩膀松一下喵",
    "坐太久啦喵，走两步喵",
    "腰会痛的喵，起来动动喵",
    "让眼睛歇会儿喵",
    "塔菲陪你站一会儿喵",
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

const CHAT: [&str; 20] = [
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
];

const RAIN: [&str; 3] = ["快下雨了喵，记得带伞喵", "天阴了喵，伞别忘了喵", "要下雨喵，别淋湿了喵"];
const COLD: [&str; 3] = ["降温了喵，多穿一件喵", "今天冷喵，围巾戴上喵", "风大喵，别冻着喵"];
const HOT: [&str; 3] = ["好热喵，记得防暑喵", "太阳毒喵，多喝水喵", "热坏了喵，躲躲太阳喵"];

pub const FAIL: &str = "别戳塔菲喵，会痛的喵";

pub fn greeting(hour: u16, rng: &mut Rng) -> &'static str {
    let pool: &[&str] = match hour {
        0..=5 => &NIGHT,
        6..=10 => &MORNING,
        11..=13 => &NOON,
        14..=17 => &AFTERNOON,
        18..=22 => &EVENING,
        _ => &LATE,
    };
    rng.pick(pool)
}

pub fn water(rng: &mut Rng) -> &'static str {
    rng.pick(&WATER)
}
pub fn rest(rng: &mut Rng) -> &'static str {
    rng.pick(&REST)
}
pub fn lunch(rng: &mut Rng) -> &'static str {
    rng.pick(&LUNCH)
}
pub fn dinner(rng: &mut Rng) -> &'static str {
    rng.pick(&DINNER)
}
pub fn offwork(rng: &mut Rng) -> &'static str {
    rng.pick(&OFFWORK)
}
pub fn chat(rng: &mut Rng) -> &'static str {
    rng.pick(&CHAT)
}
pub fn rain(rng: &mut Rng) -> &'static str {
    rng.pick(&RAIN)
}
pub fn cold(rng: &mut Rng) -> &'static str {
    rng.pick(&COLD)
}
pub fn hot(rng: &mut Rng) -> &'static str {
    rng.pick(&HOT)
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
