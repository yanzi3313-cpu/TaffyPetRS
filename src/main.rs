// 平台层保留了一些暂时用不到的能力（隐藏窗口、取矩形等），统一放行 dead_code。
#![allow(dead_code)]

// 关键：GUI 子系统，双击 exe 不会弹 CMD 黑框。
#![windows_subsystem = "windows"]

mod app;
mod assets;
mod behavior;
mod constants;
mod diag;
mod dialogue;
mod pause;
mod platform;
mod render;
mod rng;
mod scheduler;
mod settings;
mod sprite;
mod stats;
mod triggers;
mod update;

fn main() {
    app::run();
}
