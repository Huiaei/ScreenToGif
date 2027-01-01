//! rgif —— 便携屏幕录制 GIF 工具。
//!
//! ScreenToGif 的净室 Rust 重写（行为参考，未复用原代码）。
//! 原项目: https://github.com/NickeManarin/ScreenToGif (MS-PL)
//! 本程序零外部 crate 依赖、静态链接，单 exe 开箱即用。

mod win;
mod capture;
mod gif;
mod selector;
mod recorder;
mod cli;

use std::env;

fn main() {
    unsafe {
        // DPI 感知：确保 100% 像素对应，采集高 DPI 屏幕不模糊
        win::SetProcessDPIAware();
        win::SetConsoleOutputCP(65001); // UTF-8 代码页（WriteConsoleW 为主，CP 兜底）
    }

    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        cprint!("{}", cli::usage());
        return;
    }

    let parsed = cli::parse(&args);
    match cli::run(&parsed) {
        Ok(_) => {},
        Err(e) => {
            ceprintln!("错误: {}", e);
            std::process::exit(1);
        }
    }
}