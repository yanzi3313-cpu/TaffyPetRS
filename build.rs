//! 把 assets\taffy.ico 编进 exe，托盘/窗口/快捷方式才有塔菲自己的图标。
//! 仓库默认不带图标：文件不存在就跳过，exe 用系统默认图标，构建不受影响。

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/taffy.ico");

    if !std::path::Path::new("assets/taffy.ico").exists() {
        println!("cargo:warning=assets/taffy.ico 不存在，跳过图标资源（使用系统默认图标）");
        return;
    }

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("taffy.res.o");
    let status = Command::new("windres")
        .args(["app.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status();

    match status {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg={}", out.display()),
        _ => println!("cargo:warning=windres 不可用，图标资源已跳过"),
    }
}
