use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy)]
pub enum PickEvent {
    Picked([u8; 3]),
    Cancelled,
}

pub struct ScreenPicker {
    rx: Option<Receiver<PickEvent>>,
}

impl Default for ScreenPicker {
    fn default() -> Self {
        Self { rx: None }
    }
}

impl ScreenPicker {
    pub fn is_active(&self) -> bool {
        self.rx.is_some()
    }

    pub fn start(&mut self, ctx: eframe::egui::Context) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let event = wait_for_pick();
            let _ = tx.send(event);
            ctx.request_repaint();
        });
    }

    pub fn poll(&mut self) -> Option<PickEvent> {
        let rx = self.rx.as_ref()?;
        match rx.try_recv() {
            Ok(ev) => {
                self.rx = None;
                Some(ev)
            }
            Err(TryRecvError::Disconnected) => {
                self.rx = None;
                Some(PickEvent::Cancelled)
            }
            Err(TryRecvError::Empty) => None,
        }
    }
}

fn wait_for_pick() -> PickEvent {
    #[cfg(windows)]
    {
        wait_for_pick_windows()
    }
    #[cfg(not(windows))]
    {
        PickEvent::Cancelled
    }
}

const LOUPE_RADIUS: i32 = 6;
const LOUPE_CELL: i32 = 12;
const LOUPE_PAD: i32 = 8;
const LOUPE_GAP: i32 = 4;
const LOUPE_HEX_H: i32 = 24;
const LOUPE_OFFSET: i32 = 20;

fn loupe_window_px() -> (i32, i32) {
    let grid = (LOUPE_RADIUS * 2 + 1) * LOUPE_CELL;
    (
        LOUPE_PAD * 2 + grid,
        LOUPE_PAD * 2 + grid + LOUPE_GAP + LOUPE_HEX_H,
    )
}

fn loupe_pos_px(
    cursor: (i32, i32),
    screen: (i32, i32, i32, i32),
    win_w: i32,
    win_h: i32,
) -> (i32, i32) {
    let (sx, sy, sw, sh) = screen;
    let left = sx;
    let top = sy;
    let right = sx + sw;
    let bottom = sy + sh;
    let mut x = cursor.0 + LOUPE_OFFSET;
    let mut y = cursor.1 + LOUPE_OFFSET;
    if x + win_w > right {
        x = cursor.0 - win_w - 8;
    }
    if y + win_h > bottom {
        y = cursor.1 - win_h - 8;
    }
    x = x.clamp(left, (right - win_w).max(left));
    y = y.clamp(top, (bottom - win_h).max(top));
    (x, y)
}

#[cfg(windows)]
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[cfg(windows)]
fn wait_for_pick_windows() -> PickEvent {
    const VK_LBUTTON: i32 = 0x01;
    const VK_ESCAPE: i32 = 0x1B;

    let mut loupe = LoupeWindow::create();
    while key_down(VK_LBUTTON) {
        if let Some(ref mut w) = loupe {
            w.tick();
        }
        pump_messages();
        thread::sleep(Duration::from_millis(8));
    }
    loop {
        pump_messages();
        if let Some(ref mut w) = loupe {
            w.tick();
        }
        if key_down(VK_ESCAPE) {
            drop(loupe);
            return PickEvent::Cancelled;
        }
        if key_down(VK_LBUTTON) {
            let color = sample_cursor().unwrap_or([0, 0, 0]);
            while key_down(VK_LBUTTON) {
                pump_messages();
                thread::sleep(Duration::from_millis(8));
            }
            drop(loupe);
            return PickEvent::Picked(color);
        }
        thread::sleep(Duration::from_millis(8));
    }
}

#[cfg(windows)]
fn key_down(vk: i32) -> bool {
    unsafe { GetAsyncKeyState(vk) as u16 & 0x8000 != 0 }
}

#[cfg(windows)]
fn sample_cursor() -> Option<[u8; 3]> {
    let mut pt = Point { x: 0, y: 0 };
    unsafe {
        if GetCursorPos(&mut pt) == 0 {
            return None;
        }
        let hdc = GetDC(0);
        if hdc == 0 {
            return None;
        }
        let color = GetPixel(hdc, pt.x, pt.y);
        ReleaseDC(0, hdc);
        rgb_from_colorref(color)
    }
}

#[cfg(windows)]
fn rgb_from_colorref(color: u32) -> Option<[u8; 3]> {
    if color == u32::MAX {
        None
    } else {
        Some([
            (color & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
            ((color >> 16) & 0xFF) as u8,
        ])
    }
}

#[cfg(windows)]
fn virtual_screen() -> (i32, i32, i32, i32) {
    const SM_XVIRTUALSCREEN: i32 = 76;
    const SM_YVIRTUALSCREEN: i32 = 77;
    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_CYVIRTUALSCREEN: i32 = 79;
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
        (x, y, w, h)
    }
}

#[cfg(windows)]
fn pump_messages() {
    let mut msg = Msg::zeroed();
    unsafe {
        while PeekMessageW(&mut msg, 0, 0, 0, 1) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(windows)]
struct LoupeWindow {
    hwnd: isize,
    last_cursor: Option<(i32, i32)>,
    last_win_pos: Option<(i32, i32)>,
}

#[cfg(windows)]
impl LoupeWindow {
    fn create() -> Option<Self> {
        ensure_class()?;
        let (w, h) = loupe_window_px();
        let class = class_name();
        let title: Vec<u16> = "取色放大镜\0".encode_utf16().collect();
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                class,
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                w,
                h,
                0,
                0,
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null_mut(),
            )
        };
        if hwnd == 0 {
            return None;
        }
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        Some(Self {
            hwnd,
            last_cursor: None,
            last_win_pos: None,
        })
    }

    fn tick(&mut self) {
        let mut pt = Point { x: 0, y: 0 };
        unsafe {
            if GetCursorPos(&mut pt) == 0 {
                return;
            }
        }
        if self.last_cursor == Some((pt.x, pt.y)) {
            return;
        }
        self.last_cursor = Some((pt.x, pt.y));

        let (win_w, win_h) = loupe_window_px();
        let (x, y) = loupe_pos_px((pt.x, pt.y), virtual_screen(), win_w, win_h);
        if self.last_win_pos != Some((x, y)) {
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
            self.last_win_pos = Some((x, y));
        }
        paint_loupe(self.hwnd, pt, win_w, win_h);
    }
}

#[cfg(windows)]
impl Drop for LoupeWindow {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
        pump_messages();
    }
}

#[cfg(windows)]
fn paint_loupe(hwnd: isize, pt: Point, win_w: i32, win_h: i32) {
    use crate::theme::ThemeTokens;

    let side = LOUPE_RADIUS * 2 + 1;
    let grid = side * LOUPE_CELL;
    let t = ThemeTokens::DARK;
    let bg = rgb_to_bgr(t.bg_elevated.r(), t.bg_elevated.g(), t.bg_elevated.b());
    let border = rgb_to_bgr(t.border.r(), t.border.g(), t.border.b());

    unsafe {
        let hdc_win = GetDC(hwnd);
        if hdc_win == 0 {
            return;
        }
        let hdc_mem = CreateCompatibleDC(hdc_win);
        let hbm = CreateCompatibleBitmap(hdc_win, win_w, win_h);
        if hdc_mem == 0 || hbm == 0 {
            if hbm != 0 {
                DeleteObject(hbm);
            }
            if hdc_mem != 0 {
                DeleteDC(hdc_mem);
            }
            ReleaseDC(hwnd, hdc_win);
            return;
        }
        let old_bmp = SelectObject(hdc_mem, hbm);

        let hdc_screen = GetDC(0);
        if hdc_screen == 0 {
            SelectObject(hdc_mem, old_bmp);
            DeleteObject(hbm);
            DeleteDC(hdc_mem);
            ReleaseDC(hwnd, hdc_win);
            return;
        }

        let bg_brush = CreateSolidBrush(bg);
        let client = Rect {
            left: 0,
            top: 0,
            right: win_w,
            bottom: win_h,
        };
        FillRect(hdc_mem, &client, bg_brush);
        DeleteObject(bg_brush);

        SetStretchBltMode(hdc_mem, COLORONCOLOR);
        StretchBlt(
            hdc_mem,
            LOUPE_PAD,
            LOUPE_PAD,
            grid,
            grid,
            hdc_screen,
            pt.x - LOUPE_RADIUS,
            pt.y - LOUPE_RADIUS,
            side,
            side,
            SRCCOPY,
        );

        let center = GetPixel(hdc_screen, pt.x, pt.y);
        ReleaseDC(0, hdc_screen);

        let focus_x = LOUPE_PAD + LOUPE_RADIUS * LOUPE_CELL;
        let focus_y = LOUPE_PAD + LOUPE_RADIUS * LOUPE_CELL;
        let old_brush = SelectObject(hdc_mem, GetStockObject(NULL_BRUSH));
        let white_pen = CreatePen(PS_SOLID, 2, 0x00FFFFFF);
        let black_pen = CreatePen(PS_SOLID, 1, 0x00000000);
        let old_pen = SelectObject(hdc_mem, white_pen);
        Rectangle(
            hdc_mem,
            focus_x - 1,
            focus_y - 1,
            focus_x + LOUPE_CELL + 2,
            focus_y + LOUPE_CELL + 2,
        );
        SelectObject(hdc_mem, black_pen);
        Rectangle(
            hdc_mem,
            focus_x,
            focus_y,
            focus_x + LOUPE_CELL,
            focus_y + LOUPE_CELL,
        );

        let border_pen = CreatePen(PS_SOLID, 1, border);
        SelectObject(hdc_mem, border_pen);
        Rectangle(
            hdc_mem,
            LOUPE_PAD,
            LOUPE_PAD,
            LOUPE_PAD + grid,
            LOUPE_PAD + grid,
        );
        Rectangle(hdc_mem, 0, 0, win_w, win_h);
        SelectObject(hdc_mem, old_pen);
        SelectObject(hdc_mem, old_brush);
        DeleteObject(white_pen);
        DeleteObject(black_pen);
        DeleteObject(border_pen);

        let rgb = rgb_from_colorref(center).unwrap_or([0, 0, 0]);
        let bar = Rect {
            left: LOUPE_PAD,
            top: LOUPE_PAD + grid + LOUPE_GAP,
            right: LOUPE_PAD + grid,
            bottom: LOUPE_PAD + grid + LOUPE_GAP + LOUPE_HEX_H,
        };
        let bar_brush = CreateSolidBrush(rgb_to_bgr(rgb[0], rgb[1], rgb[2]));
        FillRect(hdc_mem, &bar, bar_brush);
        DeleteObject(bar_brush);

        let hex: Vec<u16> = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
            .encode_utf16()
            .collect();
        let text = contrasting_bgr(rgb);
        SetBkMode(hdc_mem, TRANSPARENT);
        SetTextColor(hdc_mem, text);
        SetTextAlign(hdc_mem, TA_CENTER | TA_TOP);
        TextOutW(
            hdc_mem,
            (bar.left + bar.right) / 2,
            bar.top + 4,
            hex.as_ptr(),
            hex.len() as i32,
        );

        BitBlt(hdc_win, 0, 0, win_w, win_h, hdc_mem, 0, 0, SRCCOPY);
        SelectObject(hdc_mem, old_bmp);
        DeleteObject(hbm);
        DeleteDC(hdc_mem);
        ReleaseDC(hwnd, hdc_win);
    }
}

#[cfg(windows)]
fn rgb_to_bgr(r: u8, g: u8, b: u8) -> u32 {
    (b as u32) << 16 | (g as u32) << 8 | r as u32
}

#[cfg(windows)]
fn contrasting_bgr(rgb: [u8; 3]) -> u32 {
    let y = 0.299 * rgb[0] as f32 + 0.587 * rgb[1] as f32 + 0.114 * rgb[2] as f32;
    if y > 160.0 {
        rgb_to_bgr(24, 30, 42)
    } else {
        0x00FFFFFF
    }
}

#[cfg(windows)]
fn class_name() -> *const u16 {
    use std::sync::OnceLock;
    static NAME: OnceLock<Vec<u16>> = OnceLock::new();
    NAME.get_or_init(|| "ColorToolsLoupe\0".encode_utf16().collect())
        .as_ptr()
}

#[cfg(windows)]
fn ensure_class() -> Option<()> {
    use std::sync::OnceLock;
    static ATOM: OnceLock<u16> = OnceLock::new();
    let atom = *ATOM.get_or_init(|| {
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: CS_OWNDC,
            lpfn_wnd_proc: wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: unsafe { GetModuleHandleW(std::ptr::null()) },
            h_icon: 0,
            h_cursor: 0,
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: class_name(),
            h_icon_sm: 0,
        };
        unsafe { RegisterClassExW(&wc) }
    });
    if atom == 0 {
        None
    } else {
        Some(())
    }
}

#[cfg(windows)]
unsafe extern "system" fn wnd_proc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
    const WM_PAINT: u32 = 0x000F;
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_NCHITTEST: u32 = 0x0084;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            unsafe { ValidateRect(hwnd, std::ptr::null()) };
            0
        }
        WM_NCHITTEST => -1,
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(windows)]
const WS_POPUP: u32 = 0x8000_0000;
#[cfg(windows)]
const WS_EX_TOPMOST: u32 = 0x0000_0008;
#[cfg(windows)]
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
#[cfg(windows)]
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
#[cfg(windows)]
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
#[cfg(windows)]
const HWND_TOPMOST: isize = -1;
#[cfg(windows)]
const SWP_NOSIZE: u32 = 0x0001;
#[cfg(windows)]
const SWP_NOACTIVATE: u32 = 0x0010;
#[cfg(windows)]
const SWP_SHOWWINDOW: u32 = 0x0040;
#[cfg(windows)]
const SWP_NOZORDER: u32 = 0x0004;
#[cfg(windows)]
const CS_OWNDC: u32 = 0x0020;
#[cfg(windows)]
const SRCCOPY: u32 = 0x00CC_0020;
#[cfg(windows)]
const COLORONCOLOR: i32 = 3;
#[cfg(windows)]
const PS_SOLID: i32 = 0;
#[cfg(windows)]
const NULL_BRUSH: i32 = 5;
#[cfg(windows)]
const TRANSPARENT: i32 = 1;
#[cfg(windows)]
const TA_CENTER: u32 = 6;
#[cfg(windows)]
const TA_TOP: u32 = 0;

#[cfg(windows)]
#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[cfg(windows)]
#[repr(C)]
struct Msg {
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Point,
}

#[cfg(windows)]
impl Msg {
    fn zeroed() -> Self {
        Self {
            hwnd: 0,
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            pt: Point { x: 0, y: 0 },
        }
    }
}

#[cfg(windows)]
#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: isize,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: isize,
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetCursorPos(lp_point: *mut Point) -> i32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn GetAsyncKeyState(vkey: i32) -> i16;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn RegisterClassExW(wnd: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        param: *mut core::ffi::c_void,
    ) -> isize;
    fn DestroyWindow(hwnd: isize) -> i32;
    fn SetWindowPos(
        hwnd: isize,
        insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn PeekMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn ValidateRect(hwnd: isize, rect: *const Rect) -> i32;
}

#[cfg(windows)]
#[link(name = "gdi32")]
extern "system" {
    fn GetPixel(hdc: isize, x: i32, y: i32) -> u32;
    fn BitBlt(
        hdc: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        src: isize,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn CreateCompatibleBitmap(hdc: isize, cx: i32, cy: i32) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
    fn StretchBlt(
        hdc: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        src: isize,
        x1: i32,
        y1: i32,
        cx1: i32,
        cy1: i32,
        rop: u32,
    ) -> i32;
    fn SetStretchBltMode(hdc: isize, mode: i32) -> i32;
    fn CreateSolidBrush(color: u32) -> isize;
    fn CreatePen(style: i32, width: i32, color: u32) -> isize;
    fn SelectObject(hdc: isize, obj: isize) -> isize;
    fn DeleteObject(obj: isize) -> i32;
    fn GetStockObject(index: i32) -> isize;
    fn FillRect(hdc: isize, rect: *const Rect, brush: isize) -> i32;
    fn Rectangle(hdc: isize, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn SetTextAlign(hdc: isize, align: u32) -> u32;
    fn TextOutW(hdc: isize, x: i32, y: i32, text: *const u16, count: i32) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loupe_stays_bottom_right_when_there_is_room() {
        let pos = loupe_pos_px((100, 80), (0, 0, 1920, 1080), 172, 200);
        assert_eq!(pos, (100 + LOUPE_OFFSET, 80 + LOUPE_OFFSET));
    }

    #[test]
    fn loupe_flips_when_cursor_is_near_screen_edge() {
        let (w, h) = (172, 200);
        let pos = loupe_pos_px((1900, 1040), (0, 0, 1920, 1080), w, h);
        assert!(pos.0 < 1900, "should flip to the left, got {pos:?}");
        assert!(pos.1 < 1040, "should flip upward, got {pos:?}");
        assert!(pos.0 >= 0 && pos.1 >= 0);
        assert!(pos.0 + w <= 1920);
        assert!(pos.1 + h <= 1080);
    }
}
