//! 区域选择器：全屏半透明覆盖窗，按住左键拖拽画框，松开确认，右键/ESC 取消。

use std::cell::Cell;
use crate::win::*;

const WM_CLOSE_: UINT = 0x0010;

struct SelState {
    dragging: Cell<bool>,
    start: Cell<(i32, i32)>,
    cur: Cell<(i32, i32)>,
    done: Cell<bool>,
    cancelled: Cell<bool>,
}

thread_local! {
    static STATE: SelState = SelState {
        dragging: Cell::new(false),
        start: Cell::new((0, 0)),
        cur: Cell::new((0, 0)),
        done: Cell::new(false),
        cancelled: Cell::new(false),
    };
}

unsafe extern "system" fn sel_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    STATE.with(|st| {
        match msg {
            WM_LBUTTONDOWN => {
                st.dragging.set(true);
                st.start.set((lp as i16 as i32, (lp >> 16) as i16 as i32));
                st.cur.set(st.start.get());
                SetCapture(hwnd);
                InvalidateRect(hwnd, std::ptr::null(), FALSE);
                0
            }
            WM_MOUSEMOVE => {
                if st.dragging.get() {
                    st.cur.set((lp as i16 as i32, (lp >> 16) as i16 as i32));
                    InvalidateRect(hwnd, std::ptr::null(), FALSE);
                }
                0
            }
            WM_LBUTTONUP => {
                if st.dragging.get() {
                    st.dragging.set(false);
                    st.cur.set((lp as i16 as i32, (lp >> 16) as i16 as i32));
                    // 松开时若几乎没有拖动，视为无效选择（防误触）
                    let (sx, sy) = st.start.get();
                    let (cx, cy) = st.cur.get();
                    if (sx - cx).abs() < 8 || (sy - cy).abs() < 8 {
                        st.cancelled.set(true);
                    } else {
                        st.done.set(true);
                    }
                    ReleaseCapture();
                    PostMessageW(hwnd, WM_CLOSE_, 0, 0);
                }
                0
            }
            WM_RBUTTONDOWN => {
                st.cancelled.set(true);
                PostMessageW(hwnd, WM_CLOSE_, 0, 0);
                0
            }
            WM_KEYDOWN => {
                if wp as i32 == VK_ESCAPE {
                    st.cancelled.set(true);
                    PostMessageW(hwnd, WM_CLOSE_, 0, 0);
                }
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps = PAINTSTRUCT {
                    hdc: std::ptr::null_mut(), fErase: 0,
                    rcPaint: RECT { left: 0, top: 0, right: 0, bottom: 0 },
                    fRestore: 0, fIncUpdate: 0, rgbReserved: [0; 32],
                };
                let hdc = BeginPaint(hwnd, &mut ps);
                let pen = CreatePen(PS_SOLID, 2, 0x00A0_FF00); // BGR 亮绿
                let old = SelectObject(hdc, pen as HGDIOBJ);
                let (sx, sy) = st.start.get();
                let (cx, cy) = st.cur.get();
                MoveToEx(hdc, sx, sy, std::ptr::null_mut());
                LineTo(hdc, cx, sy);
                LineTo(hdc, cx, cy);
                LineTo(hdc, sx, cy);
                LineTo(hdc, sx, sy);
                SelectObject(hdc, old);
                DeleteObject(pen as HGDIOBJ);
                EndPaint(hwnd, &ps);
                0
            }
            WM_CLOSE_ => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    })
}

/// 弹出全屏选择覆盖窗，返回选中的屏幕矩形 (x, y, w, h)；取消返回 None
pub fn select_region() -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls: Vec<u16> = "RGIF_SEL\0".encode_utf16().collect();
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(sel_proc),
            cbClsExtra: 0, cbWndExtra: 0,
            hInstance: hinst, hIcon: std::ptr::null_mut(), hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls.as_ptr(),
        };
        RegisterClassW(&wc);

        let (vx, vy, vw, vh) = virtual_screen();
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            cls.as_ptr(),
            [].as_ptr(),
            WS_POPUP,
            vx, vy, vw, vh,
            std::ptr::null_mut(), std::ptr::null_mut(), hinst, std::ptr::null_mut(),
        );
        if hwnd.is_null() { return None; }
        SetLayeredWindowAttributes(hwnd, 0, 80, LWA_ALPHA);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let result = STATE.with(|st| {
            if st.cancelled.get() || !st.done.get() {
                None
            } else {
                let (x1, y1) = st.start.get();
                let (x2, y2) = st.cur.get();
                let (l, r) = (x1.min(x2), x1.max(x2));
                let (t, b) = (y1.min(y2), y1.max(y2));
                Some((l, t, r - l, b - t))
            }
        });
        result
    }
}