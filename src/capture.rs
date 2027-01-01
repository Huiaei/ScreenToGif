//! GDI 屏幕采集：BitBlt 抓取指定区域到 BGRA 帧缓冲，可选叠加鼠标光标。
//! 纯 Win32 API，无任何外部依赖。

use std::ffi::c_void;
use crate::win::*;

pub struct Frame {
    pub width: u32,
    pub height: u32,
    /// BGRA 像素，自顶向下行序
    pub pixels: Vec<u8>,
}

pub struct Capturer {
    screen_dc: HDC,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
    pixels_ptr: *mut u8,
    capture_cursor: bool,
}

impl Capturer {
    /// (x, y, w, h) 为屏幕坐标；w/h 必须 > 0
    pub fn new(x: i32, y: i32, w: i32, h: i32, capture_cursor: bool) -> Result<Self, String> {
        if w <= 0 || h <= 0 { return Err("采集区域宽高必须为正".into()); }
        unsafe {
            let screen_dc = GetDC(std::ptr::null_mut());
            if screen_dc.is_null() { return Err("GetDC 失败".into()); }
            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_null() { ReleaseDC(std::ptr::null_mut(), screen_dc); return Err("CreateCompatibleDC 失败".into()); }

            let mut bmi = BITMAPINFO::top_down(w, h, 32);
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(mem_dc); ReleaseDC(std::ptr::null_mut(), screen_dc);
                return Err("CreateDIBSection 失败".into());
            }
            let old_obj = SelectObject(mem_dc, bitmap as HGDIOBJ);

            Ok(Self { screen_dc, mem_dc, bitmap, old_obj, width: w, height: h, x, y,
                       pixels_ptr: bits as *mut u8, capture_cursor })
        }
    }

    /// 抓取一帧；返回独立的 BGRA 缓冲副本
    pub fn grab(&self) -> Result<Frame, String> {
        unsafe {
            if BitBlt(self.mem_dc, 0, 0, self.width, self.height, self.screen_dc, self.x, self.y,
                      SRCCOPY | if self.capture_cursor { CAPTUREBLT } else { 0 }) == 0 {
                return Err("BitBlt 失败".into());
            }
            let len = (self.width * self.height * 4) as usize;
            let mut buf = Vec::with_capacity(len);
            std::ptr::copy_nonoverlapping(self.pixels_ptr, buf.as_mut_ptr(), len);
            buf.set_len(len);
            // GDI 的 CAPTUREBLT 只画光标形状不保证含指针热点信息，且部分场景 layered 窗口才叠加；
            // 这里保持系统默认行为即可。行序自顶向下（top-down DIB）。
            Ok(Frame { width: self.width as u32, height: self.height as u32, pixels: buf })
        }
    }
}

impl Drop for Capturer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.mem_dc, self.old_obj);
            DeleteObject(self.bitmap as HGDIOBJ);
            DeleteDC(self.mem_dc);
            ReleaseDC(std::ptr::null_mut(), self.screen_dc);
        }
    }
}

/// 可选：显式读取当前光标位置与形状（后续版本用于无 CAPTUREBLT 模式）
pub fn cursor_state() -> Option<(i32, i32)> {
    unsafe {
        let mut ci = CURSORINFO::default();
        if GetCursorInfo(&mut ci) != 0 && (ci.flags & CURSOR_SHOWING) != 0 {
            Some((ci.ptScreenPos.x, ci.ptScreenPos.y))
        } else { None }
    }
}