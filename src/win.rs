//! 最小 Win32 FFI 声明层：只绑定系统自带 DLL（kernel32 / user32 / gdi32），
//! 不引入任何外部 crate —— 这是"开箱即用"目标的工程基础。

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;

pub type BOOL = i32;
pub type DWORD = u32;
pub type WORD = u16;
pub type UINT = u32;
pub type LONG = i32;
pub type HANDLE = *mut c_void;
pub type HDC = HANDLE;
pub type HBITMAP = HANDLE;
pub type HGDIOBJ = HANDLE;
pub type HBRUSH = HANDLE;
pub type HPEN = HANDLE;
pub type HICON = HANDLE;
pub type HCURSOR = HANDLE;
pub type HWND = HANDLE;
pub type HMENU = HANDLE;
pub type HINSTANCE = HANDLE;
pub type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;

pub const GWL_STYLE: i32 = -16;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;

pub const LWA_ALPHA: DWORD = 2;
pub const HTCAPTION: LRESULT = 2;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_RBUTTONDOWN: UINT = 0x0204;
pub const WM_QUIT: UINT = 0x0012;

pub const VK_ESCAPE: i32 = 0x1B;

pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const CAPTUREBLT: DWORD = 0x4000_0000;
pub const DIB_RGB_COLORS: UINT = 0;
pub const BI_RGB: DWORD = 0;
pub const BLACKNESS: DWORD = 0x0000_0042;

pub const PS_SOLID: i32 = 0;
pub const PS_DOT: i32 = 2;
pub const TRANSPARENT: i32 = 1;
pub const OPAQUE: i32 = 2;

pub const MB_ICONINFORMATION: UINT = 0x40;
pub const MB_ICONERROR: UINT = 0x10;

pub const STD_OUTPUT_HANDLE: DWORD = 0xFFFF_FFF9; // (DWORD)-11
pub const STD_ERROR_HANDLE: DWORD = 0xFFFF_FFF4; // (DWORD)-12

pub const CURSOR_SHOWING: DWORD = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RECT { pub left: LONG, pub top: LONG, pub right: LONG, pub bottom: LONG }

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT { pub x: LONG, pub y: LONG }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MSG { pub hwnd: HWND, pub message: UINT, pub wParam: WPARAM, pub lParam: LPARAM, pub time: DWORD, pub pt: POINT, pub lPrivate: LONG }
impl Default for MSG { fn default() -> Self { Self { hwnd: std::ptr::null_mut(), message: 0, wParam: 0, lParam: 0, time: 0, pt: POINT::default(), lPrivate: 0 } } }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFOHEADER { pub biSize: DWORD, pub biWidth: LONG, pub biHeight: LONG, pub biPlanes: WORD, pub biBitCount: WORD, pub biCompression: DWORD, pub biSizeImage: DWORD, pub biXPelsPerMeter: LONG, pub biYPelsPerMeter: LONG, pub biClrUsed: DWORD, pub biClrImportant: DWORD }

impl BITMAPINFOHEADER {
    pub fn new(width: LONG, height: LONG, bit_count: WORD) -> Self {
        Self {
            biSize: std::mem::size_of::<Self>() as DWORD,
            biWidth: width, biHeight: height, biPlanes: 1, biBitCount: bit_count,
            biCompression: BI_RGB, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0,
            biClrUsed: 0, biClrImportant: 0,
        }
    }
}

#[repr(C)]
pub struct BITMAPINFO { pub bmiHeader: BITMAPINFOHEADER, pub bmiColors: [DWORD; 1] }

impl BITMAPINFO {
    pub fn top_down(width: LONG, height: LONG, bit_count: WORD) -> Self {
        // biHeight 取负 => 自顶向下的行序（与屏幕坐标一致）
        Self { bmiHeader: BITMAPINFOHEADER::new(width, -height, bit_count), bmiColors: [0] }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CURSORINFO { pub cbSize: DWORD, pub flags: DWORD, pub hCursor: HCURSOR, pub ptScreenPos: POINT }
impl Default for CURSORINFO { fn default() -> Self { Self { cbSize: std::mem::size_of::<Self>() as DWORD, flags: 0, hCursor: std::ptr::null_mut(), ptScreenPos: POINT::default() } } }

#[repr(C)]
pub struct ICONINFO { pub fIcon: BOOL, pub xHotspot: DWORD, pub yHotspot: DWORD, pub hbmMask: HBITMAP, pub hbmColor: HBITMAP }
impl Default for ICONINFO { fn default() -> Self { Self { fIcon: 0, xHotspot: 0, yHotspot: 0, hbmMask: std::ptr::null_mut(), hbmColor: std::ptr::null_mut() } } }

#[repr(C)]
pub struct WNDCLASSW { pub style: UINT, pub lpfnWndProc: WNDPROC, pub cbClsExtra: i32, pub cbWndExtra: i32, pub hInstance: HINSTANCE, pub hIcon: HICON, pub hCursor: HCURSOR, pub hbrBackground: HBRUSH, pub lpszMenuName: *const u16, pub lpszClassName: *const u16 }

#[repr(C)]
pub struct PAINTSTRUCT { pub hdc: HDC, pub fErase: BOOL, pub rcPaint: RECT, pub fRestore: BOOL, pub fIncUpdate: BOOL, pub rgbReserved: [u8; 32] }

#[link(name = "kernel32")]
extern "system" {
    pub fn Sleep(ms: DWORD);
    pub fn GetModuleHandleW(lpName: *const u16) -> HINSTANCE;
    pub fn GetLastError() -> DWORD;
    pub fn WriteFile(hFile: HANDLE, lpBuffer: *const u8, nBytes: DWORD, lpWritten: *mut DWORD, lpOverlapped: *mut c_void) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn MessageBeep(mbType: UINT) -> BOOL;
    pub fn GetConsoleWindow() -> HWND;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: UINT) -> i32;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn GetAsyncKeyState(vKey: i32) -> i16;
    pub fn GetDoubleClickTime() -> UINT;
    pub fn GetCursorInfo(pci: *mut CURSORINFO) -> BOOL;
    pub fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(dwExStyle: DWORD, lpClassName: *const u16, lpWindowName: *const u16, dwStyle: DWORD, x: i32, y: i32, nWidth: i32, nHeight: i32, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: *mut c_void) -> HWND;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn DefWindowProcW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, min: UINT, max: UINT) -> i32;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SetLayeredWindowAttributes(hWnd: HWND, crKey: DWORD, bAlpha: u8, dwFlags: DWORD) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn ClientToScreen(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn ScreenToClient(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn GetStdHandle(nStdHandle: DWORD) -> HANDLE;
    pub fn WriteConsoleW(hConsole: HANDLE, lpBuffer: *const u16, nChars: DWORD, lpCharsWritten: *mut DWORD, lpReserved: *mut c_void) -> BOOL;
    pub fn SetConsoleOutputCP(wCodePageID: UINT) -> BOOL;
    pub fn GetIconInfo(hIcon: HICON, piconinfo: *mut ICONINFO) -> BOOL;
    pub fn GetDIBits(hdc: HDC, hbmp: HBITMAP, start: UINT, lines: UINT, lpvBits: *mut c_void, lpbi: *mut BITMAPINFO, usage: UINT) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hdc: HDC) -> i32;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn SelectObject(hdc: HDC, ho: HGDIOBJ) -> HGDIOBJ;
    pub fn CreateDIBSection(hdc: HDC, pbmi: *const BITMAPINFO, usage: UINT, ppvBits: *mut *mut c_void, hSection: HANDLE, offset: DWORD) -> HBITMAP;
    pub fn BitBlt(hdcDest: HDC, x: i32, y: i32, w: i32, h: i32, hdcSrc: HDC, x1: i32, y1: i32, rop: DWORD) -> BOOL;
    pub fn CreateSolidBrush(color: DWORD) -> HBRUSH;
    pub fn CreatePen(style: i32, width: i32, color: DWORD) -> HPEN;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lpPoint: *mut POINT) -> BOOL;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: DWORD) -> DWORD;
    pub fn TextOutW(hdc: HDC, x: i32, y: i32, text: *const u16, count: i32) -> BOOL;
    pub fn PatBlt(hdc: HDC, x: i32, y: i32, w: i32, h: i32, rop: DWORD) -> BOOL;
}

/// 便捷封装
pub fn screen_size() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }

pub fn virtual_screen() -> (i32, i32, i32, i32) {
    unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) }
}

pub fn key_pressed(vk: i32) -> bool { unsafe { (GetAsyncKeyState(vk) as u16) & 0x8000 != 0 } }

/// 向控制台输出 UTF-16 文本（绕开代码页问题，中文/日文等直接可用）
pub fn console_out(s: &str, err: bool) {
    unsafe {
        let h = GetStdHandle(if err { STD_ERROR_HANDLE } else { STD_OUTPUT_HANDLE });
        // 控制台句柄用 WriteConsoleW（原生 Unicode）；重定向到管道/文件时回退 WriteFile(UTF-8)
        let wide: Vec<u16> = s.encode_utf16().collect();
        let mut written: DWORD = 0;
        if WriteConsoleW(h, wide.as_ptr(), wide.len() as DWORD, &mut written, std::ptr::null_mut()) == 0 {
            let bytes = s.as_bytes();
            let mut n: DWORD = 0;
            WriteFile(h, bytes.as_ptr(), bytes.len() as DWORD, &mut n, std::ptr::null_mut());
        }
    }
}

#[macro_export]
macro_rules! cprint { ($($a:tt)*) => { $crate::win::console_out(&format!($($a)*), false) } }
#[macro_export]
macro_rules! cprintln { ($($a:tt)*) => { $crate::win::console_out(&format!("{}\n", format!($($a)*)), false) } }
#[macro_export]
macro_rules! ceprintln { ($($a:tt)*) => { $crate::win::console_out(&format!("{}\n", format!($($a)*)), true) } }