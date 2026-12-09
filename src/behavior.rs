//! 行为状态机：空闲随机动作、走动、视线、点击反应。

use std::time::{Duration, Instant};

use crate::constants::*;
use crate::rng::Rng;
use crate::sprite::Anim;

pub struct World {
    pub x: i32,
    pub home_x: i32,
    pub w: i32,
    pub screen_w: i32,
    /// 鼠标是否在塔菲附近：只有靠近时才做 16 方向视线，避免鼠标没动塔菲自己乱瞟。
    pub cursor_near: bool,
}

pub struct Behavior {
    brain: i32,
    walking: bool,
    walk_ticks: i32,
    dir: i32,
    target_x: i32,
    move_acc: i32,
    pub glance_until: Option<Instant>,
}

impl Behavior {
    pub fn new() -> Self {
        Self {
            brain: 20,
            walking: false,
            walk_ticks: 0,
            dir: 1,
            target_x: 0,
            move_acc: 0,
            glance_until: None,
        }
    }

    pub fn is_walking(&self) -> bool {
        self.walking
    }

    /// 打断当前动作，回到待机
    pub fn reset(&mut self, anim: &mut Anim) {
        self.walking = false;
        self.glance_until = None;
        self.brain = 12;
        anim.play(ROW_IDLE, true);
    }

    /// 菜单「走两步」：强制走一段
    pub fn request_walk(&mut self, rng: &mut Rng, anim: &mut Anim, world: &mut World) {
        self.start_walk(rng, anim, world);
    }

    /// 每秒一次：决定下一个动作
    pub fn logic(&mut self, rng: &mut Rng, anim: &mut Anim, world: &mut World, paused: bool) {
        if paused {
            return;
        }
        if self.walking {
            self.walk_ticks -= 1;
            if self.walk_ticks <= 0 {
                self.walking = false;
                anim.play(ROW_IDLE, true);
                self.brain = rng.range(ACTION_MIN_S, ACTION_MAX_S);
            }
            return;
        }
        if anim.is_busy() {
            return;
        }

        self.brain -= 1;
        if self.brain > 0 {
            return;
        }
        self.brain = rng.range(ACTION_MIN_S, ACTION_MAX_S);

        let r = rng.range(0, 99);
        if r < 25 {
            self.start_walk(rng, anim, world);
            crate::diag::log("action: walk");
        } else if r < 45 {
            anim.play(ROW_WAVE, false);
            crate::diag::log("action: wave");
        } else if r < 60 {
            anim.play(ROW_WAIT, false);
            crate::diag::log("action: wait");
        } else if r < 75 {
            anim.play(ROW_INSPECT, false);
            crate::diag::log("action: inspect");
        } else if r < 90 {
            if world.cursor_near {
                let row = if rng.chance(50) { ROW_LOOK_A } else { ROW_LOOK_B };
                anim.play(row, false);
                self.glance_until = Some(Instant::now() + Duration::from_millis(GLANCE_MS));
                crate::diag::log("action: look");
            } else {
                anim.play(ROW_WAIT, false);
                crate::diag::log("action: wait");
            }
        } else {
            anim.play(ROW_JUMP, false);
            crate::diag::log("action: jump");
        }
    }

    fn start_walk(&mut self, rng: &mut Rng, anim: &mut Anim, world: &mut World) {
        self.walking = true;
        self.walk_ticks = rng.range(2, 4);
        self.move_acc = 0;

        let lo = (world.home_x - WALK_RANGE).max(6);
        let hi = (world.home_x + WALK_RANGE).min(world.screen_w - world.w - 6);
        if rng.chance(30) && hi > lo {
            let delta = rng.range(25, 50) * if rng.chance(50) { -1 } else { 1 };
            self.target_x = (world.x + delta).clamp(lo, hi);
            self.dir = if self.target_x >= world.x { 1 } else { -1 };
        } else {
            self.target_x = world.x;
            self.dir = 1;
        }
        anim.play(if self.dir > 0 { ROW_WALK_R } else { ROW_WALK_L }, true);
    }

    /// 每 33ms 一次：推进动画与位移
    pub fn tick(&mut self, dt: i32, anim: &mut Anim, world: &mut World) -> bool {
        let mut changed = false;

        if let Some(t) = self.glance_until {
            if Instant::now() >= t {
                self.glance_until = None;
                anim.play(ROW_IDLE, true);
                changed = true;
            }
        }

        if self.walking && world.x != self.target_x {
            self.move_acc += dt;
            while self.move_acc >= WALK_STEP_MS {
                self.move_acc -= WALK_STEP_MS;
                if world.x < self.target_x {
                    world.x += 1;
                } else if world.x > self.target_x {
                    world.x -= 1;
                }
                changed = true;
            }
        }

        if anim.tick(dt) {
            changed = true;
        }
        changed
    }
}
