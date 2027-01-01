//! 录制控制：按固定帧率采集区域帧，缓冲到内存；ESC 停止；
//! 停止后按实际耗时归一化每帧延迟，保证回放速度与录制一致。

use std::time::{Duration, Instant};
use crate::capture::{Capturer, Frame};
use crate::win::*;
use crate::{cprint, cprintln};

pub struct Recorder {
    frames: Vec<(Frame, f64)>, // (帧, 实际耗时秒)
    pub fps: u32,
}

impl Recorder {
    pub fn new(fps: u32) -> Self { Self { frames: Vec::new(), fps: fps.max(1).min(60) } }

    /// 开始录制：阻塞式，直到按 ESC 或超时（秒）。返回采集帧数。
    pub fn run(&mut self, x: i32, y: i32, w: i32, h: i32, max_seconds: u64) -> Result<usize, String> {
        let cap = Capturer::new(x, y, w, h, true)?;
        let interval = Duration::from_millis(1000 / self.fps as u64);
        let started = Instant::now();
        let deadline = started + Duration::from_secs(max_seconds);

        cprintln!("● 录制中… 区域 {}x{} @ {}fps，按 ESC 停止", w, h, self.fps);

        // 给用户 1 秒缓冲（提示音后）
        unsafe { MessageBeep(0); }
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_millis(800) {
            unsafe { Sleep(30); }
            if key_pressed(VK_ESCAPE) { return Ok(0); }
        }

        let mut frame_no = 0usize;
        loop {
            let tick = Instant::now();

            let frame = cap.grab()?;
            let dt = tick.elapsed().as_secs_f64();
            self.frames.push((frame, dt));
            frame_no += 1;

            if key_pressed(VK_ESCAPE) { break; }
            if Instant::now() >= deadline { break; }

            // 精确帧间隔（补偿采集耗时）
            let spent = tick.elapsed();
            if spent < interval {
                let rest = interval - spent;
                unsafe { Sleep(rest.as_millis() as u32); }
            }
        }

        let total = started.elapsed().as_secs_f64();
        cprintln!("■ 已停止，共 {} 帧 / {:.1} 秒", frame_no, total);
        Ok(frame_no)
    }

    /// 按实际耗时把每帧延迟转换为 GIF 百分之一秒单位
    pub fn delays_cs(&self) -> Vec<u16> {
        self.frames.iter().map(|(_, dt)| ((*dt * 100.0).round() as u16).max(2)).collect()
    }

    pub fn frames(&self) -> &[(Frame, f64)] { &self.frames }
}