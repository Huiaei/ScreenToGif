//! CLI 解析与子命令分发。

use crate::recorder::Recorder;
use crate::{gif, selector, cprint, cprintln};
use std::fs;

pub struct Args {
    pub fps: u32,
    pub max_seconds: u64,
    pub out: String,
    pub area: Option<(i32, i32, i32, i32)>, // x,y,w,h
}

pub fn usage() -> String {
    "\
用法: rgif [选项]
  便携录屏 GIF 工具（开箱即用，无运行时依赖）

选项:
  --out <文件>       输出 GIF 路径（默认 recording.gif）
  --fps <数值>       采集帧率，默认 12（1-60）
  --max <秒>         最长录制时长，默认 60
  --area x,y,w,h     指定录制区域；省略则弹出全屏选框（拖拽选择）
  --help             显示本帮助

交互: 录制中按 ESC 停止并保存。".to_string()
}

pub fn parse(args: &[String]) -> Args {
    let mut a = Args { fps: 12, max_seconds: 60, out: "recording.gif".into(), area: None };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" if i + 1 < args.len() => { a.out = args[i + 1].clone(); i += 2; }
            "--fps" if i + 1 < args.len() => { a.fps = args[i + 1].parse().unwrap_or(12); i += 2; }
            "--max" if i + 1 < args.len() => { a.max_seconds = args[i + 1].parse().unwrap_or(60); i += 2; }
            "--area" if i + 1 < args.len() => {
                let parts: Vec<i32> = args[i + 1].split(',').filter_map(|s| s.trim().parse().ok()).collect();
                if parts.len() == 4 { a.area = Some((parts[0], parts[1], parts[2], parts[3])); }
                i += 2;
            }
            _ => i += 1,
        }
    }
    a
}

pub fn run(args: &Args) -> Result<(), String> {
    let area = match args.area {
        Some(a) => a,
        None => {
            cprintln!("请拖拽选择录制区域（右键或 ESC 取消）…");
            selector::select_region().ok_or("未选择区域")?
        }
    };
    let (x, y, w, h) = area;
    if w <= 0 || h <= 0 { return Err("区域宽高必须为正".into()); }

    let mut rec = Recorder::new(args.fps);
    let n = rec.run(x, y, w, h, args.max_seconds)?;
    if n == 0 { cprintln!("未录制任何帧"); return Ok(()); }

    // 编码 GIF
    cprintln!("⟳ 正在编码 GIF…");
    let mut g = gif::GifBuilder::new(w as u32, h as u32);
    let delays = rec.delays_cs();
    for (idx, (frame, _)) in rec.frames().iter().enumerate() {
        g.add_frame(frame, delays[idx]).map_err(|e| e.to_string())?;
    }
    let bytes = g.finish();
    fs::write(&args.out, &bytes).map_err(|e| format!("写入 {} 失败: {}", args.out, e))?;
    cprintln!("✓ 已保存 {}（{} 帧, {:.1} KB）", args.out, n, bytes.len() as f64 / 1024.0);
    Ok(())
}