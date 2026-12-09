//! 全部可调参数集中在这里，调参不用翻业务代码。

pub const APP_NAME: &str = "TaffyPetRS";
pub const APP_TITLE: &str = "塔菲桌宠";
pub const WINDOW_CLASS: &str = "TaffyPetRSWindow";

/// 素材规格
pub const CELL_W: i32 = 192;
pub const CELL_H: i32 = 208;
pub const SHEET_W: i32 = 1536;
pub const SHEET_H: i32 = 2288;
pub const FRAME_COUNTS: [usize; 11] = [7, 8, 8, 4, 5, 8, 6, 6, 6, 8, 8];

/// 行语义
pub const ROW_IDLE: usize = 0;
pub const ROW_WALK_R: usize = 1;
pub const ROW_WALK_L: usize = 2;
pub const ROW_WAVE: usize = 3;
pub const ROW_JUMP: usize = 4;
pub const ROW_FAIL: usize = 5;
pub const ROW_WAIT: usize = 6;
pub const ROW_RUN: usize = 7;
pub const ROW_INSPECT: usize = 8;
pub const ROW_LOOK_A: usize = 9;
pub const ROW_LOOK_B: usize = 10;

/// 节奏
pub const ANIM_TICK_MS: u32 = 33;
pub const LOGIC_TICK_MS: u32 = 1000;
pub const BUBBLE_MS: u64 = 4000;
pub const MAX_BUBBLE_LINES: usize = 2;
pub const BUBBLE_CHARS_PER_LINE: usize = 13;
pub const BUBBLE_LINE_H: i32 = 21;
pub const BUBBLE_TOP: i32 = 6;
pub const BUBBLE_PAD_X: i32 = 12;
pub const BUBBLE_RADIUS: i32 = 12;

/// 行为
pub const ACTION_MIN_S: i32 = 20;
pub const ACTION_MAX_S: i32 = 40;
pub const WALK_RANGE: i32 = 60;
pub const WALK_STEP_MS: i32 = 66;
pub const GLANCE_MS: u64 = 900;
pub const CLICK_DRAG_THRESHOLD: i32 = 4;
pub const CLICK_MAX_MS: u128 = 800;

/// 尺寸
pub const DEFAULT_SCALE: f32 = 0.75;
pub const SCALE_SMALL: f32 = 0.6;
pub const SCALE_LARGE: f32 = 1.0;
pub const MIN_WINDOW_W: i32 = 268;
pub const BUBBLE_AREA_H: i32 = 96;

/// 事件节奏（秒）
pub const WATER_INTERVAL_S: u64 = 3600;
pub const REST_INTERVAL_S: u64 = 4200;
pub const WEATHER_INTERVAL_S: u64 = 1800;
pub const CHATTY_MIN_S: u64 = 180;
pub const CHATTY_MAX_S: u64 = 360;

/// 颜色（ARGB）
pub const TEXT_COLOR: u32 = 0xFF3A_3036;
pub const BUBBLE_FILL: [u8; 4] = [255, 255, 255, 242];
pub const BUBBLE_BORDER: [u8; 4] = [244, 143, 177, 120];
