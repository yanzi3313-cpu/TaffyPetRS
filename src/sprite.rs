//! 动画播放器：只负责“当前第几行第几帧”，不碰像素。

use crate::constants::{
    FRAME_COUNTS, ROW_FAIL, ROW_IDLE, ROW_INSPECT, ROW_JUMP, ROW_RUN, ROW_WAIT, ROW_WAVE,
};

pub struct Anim {
    pub row: usize,
    pub col: usize,
    acc: i32,
    pub frame_ms: i32,
    pub looping: bool,
}

impl Anim {
    pub fn new() -> Self {
        Self {
            row: ROW_IDLE,
            col: 0,
            acc: 0,
            frame_ms: 150,
            looping: true,
        }
    }

    pub fn play(&mut self, row: usize, looping: bool) {
        self.row = row;
        self.col = 0;
        self.acc = 0;
        self.looping = looping;
        self.frame_ms = match row {
            ROW_RUN => 80,
            ROW_JUMP => 90,
            ROW_WAVE => 110,
            ROW_FAIL => 130,
            ROW_IDLE => 150,
            ROW_WAIT | ROW_INSPECT => 130,
            _ => 130,
        };
    }

    pub fn is_busy(&self) -> bool {
        !self.looping
    }

    /// 推进 dt 毫秒；返回画面是否变化
    pub fn tick(&mut self, dt: i32) -> bool {
        self.acc += dt;
        let mut changed = false;
        while self.acc >= self.frame_ms {
            self.acc -= self.frame_ms;
            let count = FRAME_COUNTS[self.row];
            if self.col + 1 < count {
                self.col += 1;
                changed = true;
            } else if self.looping {
                self.col = 0;
                changed = true;
            } else {
                self.play(ROW_IDLE, true);
                return true;
            }
        }
        changed
    }
}
