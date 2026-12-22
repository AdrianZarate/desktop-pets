use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::size_of;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, SetLastError, COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE,
    WIN32_ERROR, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
    HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetWindowLongPtrW, RegisterClassExW, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TranslateMessage, UpdateLayeredWindow, GWL_EXSTYLE, HCURSOR, HTCLIENT, HWND_TOPMOST, MSG,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER,
    SW_SHOWNOACTIVATE, ULW_ALPHA, WM_CAPTURECHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_SETCURSOR, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::behavior::BehaviorState;
use crate::cursor;
use crate::sprite::Image;

/// Everything that must be applied to a pet window in one step: screen
/// position plus the frame/bitmap identity shown there. `PetWindow::update`
/// applies both in a single `UpdateLayeredWindow` call, never a separate
/// position-only move with the previous bitmap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayeredFrame {
    pub x: i32,
    pub y: i32,
    pub state: BehaviorState,
    pub facing_left: bool,
    pub frame: usize,
    pub width: u32,
    pub height: u32,
    /// Content revision of the frame's image: frames regenerated with the
    /// same state, index and size (e.g. a new reminder bubble text) still
    /// differ here, so the window repaints.
    pub revision: u32,
}

impl LayeredFrame {
    pub fn new(
        x: i32,
        y: i32,
        state: BehaviorState,
        facing_left: bool,
        frame: usize,
        image: &Image,
    ) -> Self {
        Self {
            x,
            y,
            state,
            facing_left,
            frame,
            width: image.width,
            height: image.height,
            revision: 0,
        }
    }

    pub fn with_revision(mut self, revision: u32) -> Self {
        self.revision = revision;
        self
    }

    pub fn needs_update(&self, rendered: &Self) -> bool {
        self != rendered
    }
}

/// Re-assert interval for pet window topmost z-order (~1.5 s at 33 ms/tick).
pub const TOPMOST_REASSERT_INTERVAL_TICKS: u32 = 45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopmostTrigger {
    Tick,
    DragStart,
    Landed,
}

/// Decides whether pet windows should get HWND_TOPMOST re-asserted now.
/// A drag start or landing always re-asserts immediately; the periodic tick
/// only does so once the interval elapsed. Never while the tray menu is open.
pub fn should_reassert_topmost(
    trigger: TopmostTrigger,
    ticks_since_last: u32,
    menu_open: bool,
) -> bool {
    if menu_open {
        return false;
    }
    match trigger {
        TopmostTrigger::DragStart | TopmostTrigger::Landed => true,
        TopmostTrigger::Tick => ticks_since_last >= TOPMOST_REASSERT_INTERVAL_TICKS,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetInputEvent {
    Start {
        hwnd: usize,
        cursor_x: i32,
        cursor_y: i32,
    },
    Move {
        hwnd: usize,
        cursor_x: i32,
        cursor_y: i32,
    },
    End {
        hwnd: usize,
        cursor_x: i32,
        cursor_y: i32,
    },
    Cancel {
        hwnd: usize,
    },
}

thread_local! {
    static INPUT_EVENTS: RefCell<Vec<PetInputEvent>> = const { RefCell::new(Vec::new()) };
}

/// Opaque sprite pixels of the current web frame, in screen coordinates: the
/// silk line stays visible but click-through, so only the Spiderman sprite is
/// grabbable.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SpriteHitMask {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    opaque: Vec<bool>,
}

impl SpriteHitMask {
    fn from_sprite(
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        sprite: &Image,
        sprite_position: (i32, i32),
    ) -> Self {
        let mut opaque = vec![false; (width * height) as usize];
        for sy in 0..sprite.height {
            for sx in 0..sprite.width {
                let offset = ((sy * sprite.width + sx) * 4) as usize;
                let alpha = sprite.bgra.get(offset + 3).copied().unwrap_or(0);
                if alpha == 0 {
                    continue;
                }
                let lx = sprite_position.0 + sx as i32;
                let ly = sprite_position.1 + sy as i32;
                if lx < 0 || ly < 0 || lx >= width as i32 || ly >= height as i32 {
                    continue;
                }
                opaque[(ly as u32 * width + lx as u32) as usize] = true;
            }
        }
        Self {
            x,
            y,
            width,
            height,
            opaque,
        }
    }

    fn contains(&self, screen_x: i32, screen_y: i32) -> bool {
        let lx = screen_x - self.x;
        let ly = screen_y - self.y;
        lx >= 0 && ly >= 0 && lx < self.width as i32 && ly < self.height as i32
    }

    fn is_sprite_pixel(&self, screen_x: i32, screen_y: i32) -> bool {
        if !self.contains(screen_x, screen_y) {
            return false;
        }
        let lx = screen_x - self.x;
        let ly = screen_y - self.y;
        self.opaque[(ly as u32 * self.width + lx as u32) as usize]
    }
}

/// Whether the pet window must be mouse-transparent (`WS_EX_TRANSPARENT`) for
/// this tick: only when a web frame is shown, the cursor is inside its box but
/// not over an opaque sprite pixel, and the pet is not being dragged.
fn web_click_through(
    web_mask: Option<&SpriteHitMask>,
    cursor: Option<(i32, i32)>,
    dragging: bool,
) -> bool {
    if dragging {
        return false;
    }
    let Some(mask) = web_mask else {
        return false;
    };
    let Some((cursor_x, cursor_y)) = cursor else {
        return false;
    };
    mask.contains(cursor_x, cursor_y) && !mask.is_sprite_pixel(cursor_x, cursor_y)
}

/// Whether `SetWindowLongPtrW` actually changed the window style: it returns
/// 0 both on failure and when the previous value was 0, so a zero return is
/// only a failure when the thread's last error was set.
fn window_long_write_succeeded(previous: isize, last_error: u32) -> bool {
    previous != 0 || last_error == 0
}

fn push_input_event(event: PetInputEvent) {
    INPUT_EVENTS.with(|events| events.borrow_mut().push(event));
}

pub fn take_input_events() -> Vec<PetInputEvent> {
    INPUT_EVENTS.with(|events| events.borrow_mut().drain(..).collect())
}

unsafe fn cursor_position() -> Option<(i32, i32)> {
    let mut point = POINT::default();
    if GetCursorPos(&mut point).is_ok() {
        Some((point.x, point.y))
    } else {
        None
    }
}

pub fn register_window_class() -> Result<(), String> {
    unsafe {
        let module = GetModuleHandleW(None::<&PCWSTR>)
            .map_err(|e| format!("GetModuleHandleW failed: {e}"))?;
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(def_window_proc),
            hInstance: HINSTANCE(module.0),
            // No class cursor: WM_SETCURSOR picks the hand/move cursor.
            hCursor: HCURSOR::default(),
            lpszClassName: w!("MascotaVirtualPet"),
            ..Default::default()
        };
        if RegisterClassExW(&wc) == 0 {
            return Err("RegisterClassExW failed".to_string());
        }
    }
    Ok(())
}

unsafe extern "system" fn def_window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let id = hwnd.0 as usize;
    match msg {
        WM_SETCURSOR => {
            // While captured the pet is pressed/dragged: keep the move cursor
            // even when the hit test falls outside the client area.
            let pressed = GetCapture() == hwnd;
            let over_client = (lparam.0 & 0xFFFF) == HTCLIENT as isize;
            if (pressed || over_client) && cursor::apply_cursor(true, pressed) {
                LRESULT(1)
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_LBUTTONDOWN => {
            // Layered windows with per-pixel alpha only receive this on an
            // opaque pixel, so transparent clicks keep passing through.
            let _ = SetCapture(hwnd);
            cursor::apply_cursor(true, true);
            if let Some((cursor_x, cursor_y)) = cursor_position() {
                push_input_event(PetInputEvent::Start {
                    hwnd: id,
                    cursor_x,
                    cursor_y,
                });
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if GetCapture() == hwnd {
                cursor::apply_cursor(true, true);
                if let Some((cursor_x, cursor_y)) = cursor_position() {
                    push_input_event(PetInputEvent::Move {
                        hwnd: id,
                        cursor_x,
                        cursor_y,
                    });
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if GetCapture() == hwnd {
                if let Some((cursor_x, cursor_y)) = cursor_position() {
                    push_input_event(PetInputEvent::End {
                        hwnd: id,
                        cursor_x,
                        cursor_y,
                    });
                }
                let _ = ReleaseCapture();
                cursor::apply_cursor(true, false);
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if lparam.0 == 0 {
                cursor::apply_cursor(true, false);
                push_input_event(PetInputEvent::Cancel { hwnd: id });
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub struct PetWindow {
    hwnd: HWND,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    bits: *mut u8,
    width: u32,
    height: u32,
    /// Opacity mask of the sprite inside the current enlarged web frame, or
    /// `None` for every non-web frame.
    web_mask: Option<SpriteHitMask>,
    /// Current `WS_EX_TRANSPARENT` state applied to the window.
    click_through: bool,
}

unsafe fn create_dib_bitmap(
    screen_dc: HDC,
    width: u32,
    height: u32,
) -> Result<(HBITMAP, *mut u8), String> {
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = width as i32;
    bmi.bmiHeader.biHeight = -(height as i32);
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB.0;
    let mut bits: *mut c_void = std::ptr::null_mut();
    let bitmap = CreateDIBSection(
        screen_dc,
        &bmi,
        DIB_RGB_COLORS,
        &mut bits,
        None::<&windows::Win32::Foundation::HANDLE>,
        0,
    )
    .map_err(|e| format!("CreateDIBSection failed: {e}"))?;
    Ok((bitmap, bits as *mut u8))
}

impl PetWindow {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Result<Self, String> {
        unsafe {
            let module = GetModuleHandleW(None::<&PCWSTR>)
                .map_err(|e| format!("GetModuleHandleW failed: {e}"))?;
            let ex_style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
            let hwnd = CreateWindowExW(
                ex_style,
                w!("MascotaVirtualPet"),
                w!("Mascota Virtual"),
                WS_POPUP,
                x,
                y,
                width as i32,
                height as i32,
                None::<&HWND>,
                None::<&windows::Win32::UI::WindowsAndMessaging::HMENU>,
                HINSTANCE(module.0),
                None,
            )
            .map_err(|e| format!("CreateWindowExW failed: {e}"))?;

            let desktop_hwnd = HWND(std::ptr::null_mut());
            let screen_dc = GetDC(desktop_hwnd);
            if screen_dc.is_invalid() {
                let _ = DestroyWindow(hwnd);
                return Err("GetDC failed".to_string());
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_invalid() {
                let _ = ReleaseDC(desktop_hwnd, screen_dc);
                let _ = DestroyWindow(hwnd);
                return Err("CreateCompatibleDC failed".to_string());
            }
            let dib = create_dib_bitmap(screen_dc, width, height);
            let _ = ReleaseDC(desktop_hwnd, screen_dc);
            let (bitmap, bits) = match dib {
                Ok(dib) => dib,
                Err(error) => {
                    let _ = DeleteDC(mem_dc);
                    let _ = DestroyWindow(hwnd);
                    return Err(error);
                }
            };
            let old_bitmap = SelectObject(mem_dc, HGDIOBJ(bitmap.0));

            let window = Self {
                hwnd,
                mem_dc,
                bitmap,
                old_bitmap,
                bits,
                width,
                height,
                web_mask: None,
                click_through: false,
            };
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            Ok(window)
        }
    }

    pub fn id(&self) -> usize {
        self.hwnd.0 as usize
    }

    /// Re-asserts HWND_TOPMOST without moving, resizing, activating or
    /// changing other windows' z-order/ownership.
    pub fn raise_topmost(&self) {
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }

    /// Replaces the backing DIB section when a frame needs a different size
    /// (for example Luffy's stretched arm or a tall speech-bubble frame).
    fn resize(&mut self, width: u32, height: u32) -> Result<(), String> {
        unsafe {
            let desktop_hwnd = HWND(std::ptr::null_mut());
            let screen_dc = GetDC(desktop_hwnd);
            if screen_dc.is_invalid() {
                return Err("GetDC failed".to_string());
            }
            let created = create_dib_bitmap(screen_dc, width, height);
            let _ = ReleaseDC(desktop_hwnd, screen_dc);
            let (new_bitmap, new_bits) = created?;
            let _ = SelectObject(self.mem_dc, HGDIOBJ(new_bitmap.0));
            let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            self.bitmap = new_bitmap;
            self.bits = new_bits;
            self.width = width;
            self.height = height;
            Ok(())
        }
    }

    pub fn update(&mut self, frame: LayeredFrame, image: &Image) -> Result<(), String> {
        self.write_frame(frame, image)?;
        self.web_mask = None;
        self.set_click_through(false);
        Ok(())
    }

    /// Updates the enlarged web frame and records the opaque sprite pixels so
    /// the silk line can be made click-through while only the Spiderman sprite
    /// stays grabbable.
    pub fn update_with_sprite_hit(
        &mut self,
        frame: LayeredFrame,
        image: &Image,
        sprite: &Image,
        sprite_position: (i32, i32),
    ) -> Result<(), String> {
        self.write_frame(frame, image)?;
        self.web_mask = Some(SpriteHitMask::from_sprite(
            frame.x,
            frame.y,
            frame.width,
            frame.height,
            sprite,
            sprite_position,
        ));
        Ok(())
    }

    /// Re-evaluates whether this window must let mouse clicks pass through to
    /// windows under it (including other processes) using `WS_EX_TRANSPARENT`.
    /// Called every tick so the decision follows the moving cursor while a web
    /// frame is shown; clears the flag and the web mask as soon as the web
    /// frame ends or a drag starts.
    pub fn sync_web_click_through(&mut self, web_active: bool, dragging: bool) {
        if !web_active {
            self.web_mask = None;
        }
        let cursor = if web_active && self.web_mask.is_some() && !dragging {
            unsafe { cursor_position() }
        } else {
            None
        };
        let transparent = web_click_through(self.web_mask.as_ref(), cursor, dragging);
        self.set_click_through(transparent);
    }

    fn set_click_through(&mut self, transparent: bool) {
        if self.click_through == transparent {
            return;
        }
        unsafe {
            let ex_style = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let flag = WS_EX_TRANSPARENT.0 as isize;
            let new_style = if transparent {
                ex_style | flag
            } else {
                ex_style & !flag
            };
            if new_style != ex_style {
                SetLastError(WIN32_ERROR(0));
                let previous = SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, new_style);
                let last_error = GetLastError();
                if !window_long_write_succeeded(previous, last_error.0) {
                    return;
                }
                let _ = SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE
                        | SWP_NOSIZE
                        | SWP_NOZORDER
                        | SWP_NOACTIVATE
                        | SWP_NOOWNERZORDER
                        | SWP_FRAMECHANGED,
                );
            }
        }
        self.click_through = transparent;
    }

    fn write_frame(&mut self, frame: LayeredFrame, image: &Image) -> Result<(), String> {
        if image.width != frame.width || image.height != frame.height {
            return Err("layered frame does not match its bitmap".to_string());
        }
        if image.width != self.width || image.height != self.height {
            self.resize(image.width, image.height)?;
        }
        let expected = (self.width * self.height * 4) as usize;
        if image.bgra.len() != expected {
            return Err("image buffer does not match its dimensions".to_string());
        }
        unsafe {
            std::ptr::copy_nonoverlapping(image.bgra.as_ptr(), self.bits, expected);
            let pt_dst = POINT {
                x: frame.x,
                y: frame.y,
            };
            let size = SIZE {
                cx: self.width as i32,
                cy: self.height as i32,
            };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                self.hwnd,
                None::<&HDC>,
                Some(&pt_dst),
                Some(&size),
                self.mem_dc,
                Some(&pt_src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
            .map_err(|e| format!("UpdateLayeredWindow failed: {e}"))
        }
    }
}

impl Drop for PetWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = SelectObject(self.mem_dc, self.old_bitmap);
            let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            let _ = DeleteDC(self.mem_dc);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

pub fn run_message_loop<F>(mut on_tick: F) -> Result<(), String>
where
    F: FnMut() -> Result<bool, String>,
{
    unsafe {
        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None::<&HWND>, 0, 0);
            if ret.0 <= 0 {
                break;
            }
            if msg.message == WM_TIMER && !on_tick()? {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{GetClassLongPtrW, GCLP_HCURSOR};

    /// The window class can be registered once per process, so parallel tests
    /// share one registration.
    fn ensure_window_class() {
        static REGISTERED: std::sync::Once = std::sync::Once::new();
        REGISTERED.call_once(|| register_window_class().expect("register pet window class"));
    }

    #[test]
    fn web_frame_hit_test_only_accepts_sprite_pixels_not_the_silk_line() {
        let mut sprite = Image {
            width: 1,
            height: 1,
            bgra: vec![10, 20, 30, 255],
        };
        let mut composed = Image {
            width: 0,
            height: 0,
            bgra: Vec::new(),
        };
        let sprite_position = (5, 5);
        crate::sprite::compose_web_frame(
            &mut composed,
            10,
            10,
            &sprite,
            sprite_position,
            (5, 0),
            (5, 5),
        );
        assert_eq!(
            composed.bgra[(2 * 10 + 5) * 4 + 3],
            255,
            "the silk line is visible in the composed frame"
        );
        let mask = SpriteHitMask::from_sprite(100, 50, 10, 10, &sprite, sprite_position);
        assert!(
            mask.is_sprite_pixel(100 + 5, 50 + 5),
            "an opaque Spiderman sprite pixel is grabbable"
        );
        assert!(
            !mask.is_sprite_pixel(100 + 5, 50 + 2),
            "a silk line pixel is not part of the sprite mask"
        );
        assert!(
            !mask.is_sprite_pixel(100 + 1, 50 + 1),
            "a transparent sprite pixel is not part of the sprite mask"
        );
        assert!(!mask.is_sprite_pixel(100 - 1, 50 + 5));
        assert!(
            !web_click_through(Some(&mask), Some((100 + 5, 50 + 5)), false),
            "the cursor over the opaque sprite keeps the window grabbable"
        );
        assert!(
            web_click_through(Some(&mask), Some((100 + 5, 50 + 2)), false),
            "the cursor over the silk line makes the window click-through"
        );
        assert!(
            web_click_through(Some(&mask), Some((100 + 1, 50 + 1)), false),
            "a transparent pixel inside the web box is click-through"
        );
        assert!(
            !web_click_through(Some(&mask), Some((100 - 1, 50 + 5)), false),
            "a cursor outside the web box clears click-through"
        );
        assert!(
            !web_click_through(Some(&mask), Some((100 + 5, 50 + 2)), true),
            "a dragging pet is never click-through"
        );
        assert!(
            !web_click_through(None, Some((100 + 5, 50 + 2)), false),
            "when the web frame ends click-through is cleared"
        );
        assert!(
            !web_click_through(Some(&mask), None, false),
            "without a cursor position the window stays grabbable"
        );
        sprite.bgra[3] = 0;
        let transparent_sprite =
            SpriteHitMask::from_sprite(100, 50, 10, 10, &sprite, sprite_position);
        assert!(
            web_click_through(
                Some(&transparent_sprite),
                Some((100 + 5, 50 + 5)),
                false
            ),
            "a transparent sprite pixel lets clicks pass through"
        );
    }

    #[test]
    fn layered_frame_keeps_position_and_bitmap_in_one_update_key() {
        let image = Image {
            width: 128,
            height: 128,
            bgra: vec![0; 128 * 128 * 4],
        };
        let old = LayeredFrame::new(100, 200, BehaviorState::Shambles, false, 1, &image);
        let relocated = LayeredFrame::new(260, 200, BehaviorState::Shambles, false, 2, &image);
        assert!(relocated.needs_update(&old));
        assert!(!relocated.needs_update(&relocated));
        assert_eq!((relocated.x, relocated.y), (260, 200));
        assert_eq!((relocated.width, relocated.height), (128, 128));
        assert_eq!(relocated.frame, 2);
        let next_frame = LayeredFrame::new(260, 200, BehaviorState::Shambles, false, 3, &image);
        assert!(next_frame.needs_update(&relocated));
        let moved_only = LayeredFrame::new(261, 200, BehaviorState::Shambles, false, 2, &image);
        assert!(moved_only.needs_update(&relocated));
    }

    #[test]
    fn click_through_state_only_follows_a_successful_style_write() {
        assert!(
            window_long_write_succeeded(1, 5),
            "a non-zero return means the style write succeeded"
        );
        assert!(
            window_long_write_succeeded(0, 0),
            "a zero return without a last error changed a zero style"
        );
        assert!(
            !window_long_write_succeeded(0, 5),
            "a zero return with a last error is a failed style write"
        );
    }

    #[test]
    fn topmost_reassert_scheduling_triggers_on_drag_and_land_immediately() {
        assert!(should_reassert_topmost(TopmostTrigger::DragStart, 0, false));
        assert!(should_reassert_topmost(TopmostTrigger::Landed, 0, false));
        assert!(should_reassert_topmost(
            TopmostTrigger::DragStart,
            TOPMOST_REASSERT_INTERVAL_TICKS,
            false
        ));
    }

    #[test]
    fn topmost_reassert_scheduling_waits_for_periodic_interval() {
        assert!(!should_reassert_topmost(TopmostTrigger::Tick, 0, false));
        assert!(!should_reassert_topmost(
            TopmostTrigger::Tick,
            TOPMOST_REASSERT_INTERVAL_TICKS - 1,
            false
        ));
        assert!(should_reassert_topmost(
            TopmostTrigger::Tick,
            TOPMOST_REASSERT_INTERVAL_TICKS,
            false
        ));
        assert!(should_reassert_topmost(
            TopmostTrigger::Tick,
            TOPMOST_REASSERT_INTERVAL_TICKS + 10,
            false
        ));
    }

    #[test]
    fn pet_window_class_defers_cursor_to_window_proc() {
        ensure_window_class();
        let window = PetWindow::new(0, 0, 4, 4).expect("create pet window");
        let class_cursor = unsafe { GetClassLongPtrW(window.hwnd, GCLP_HCURSOR) };
        assert_eq!(
            class_cursor, 0,
            "pet class has no fixed cursor; WM_SETCURSOR chooses the cursor"
        );
        let (hand, _) = crate::cursor::cursor_handles();
        let result = unsafe {
            def_window_proc(
                window.hwnd,
                windows::Win32::UI::WindowsAndMessaging::WM_SETCURSOR,
                WPARAM(window.hwnd.0 as usize),
                LPARAM(windows::Win32::UI::WindowsAndMessaging::HTCLIENT as isize),
            )
        };
        assert_eq!(result.0, 1, "pet window handles WM_SETCURSOR itself");
        let actual = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursor() }.0 as usize;
        assert_eq!(
            actual, hand,
            "hovering a pet shows the system IDC_HAND cursor"
        );
    }

    #[test]
    fn pet_window_switches_between_hand_and_move_cursor_while_dragging() {
        ensure_window_class();
        let window = PetWindow::new(0, 0, 4, 4).expect("create pet window");
        let (hand, size_all) = crate::cursor::cursor_handles();
        let hwnd = window.hwnd.0 as usize;
        let _ = take_input_events();

        let down = unsafe { def_window_proc(window.hwnd, WM_LBUTTONDOWN, WPARAM(1), LPARAM(0)) };
        assert_eq!(down.0, 0, "WM_LBUTTONDOWN keeps returning 0");
        assert_eq!(
            unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursor() }.0 as usize,
            size_all,
            "pressing a pet shows the system IDC_SIZEALL cursor"
        );
        let events = take_input_events();
        assert!(
            matches!(events.first(), Some(PetInputEvent::Start { hwnd: event_hwnd, .. }) if *event_hwnd == hwnd),
            "pressing pushes Start: {events:?}"
        );

        let moved = unsafe { def_window_proc(window.hwnd, WM_MOUSEMOVE, WPARAM(0), LPARAM(0)) };
        assert_eq!(moved.0, 0, "WM_MOUSEMOVE keeps returning 0");
        assert_eq!(
            unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursor() }.0 as usize,
            size_all,
            "dragging keeps the system IDC_SIZEALL cursor"
        );
        let events = take_input_events();
        assert!(
            matches!(events.as_slice(), [PetInputEvent::Move { hwnd: event_hwnd, .. }] if *event_hwnd == hwnd),
            "dragging pushes Move: {events:?}"
        );

        let up = unsafe { def_window_proc(window.hwnd, WM_LBUTTONUP, WPARAM(0), LPARAM(0)) };
        assert_eq!(up.0, 0, "WM_LBUTTONUP keeps returning 0");
        assert_eq!(
            unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursor() }.0 as usize,
            hand,
            "releasing returns to the system IDC_HAND cursor"
        );
        let events = take_input_events();
        assert!(
            matches!(events.first(), Some(PetInputEvent::End { hwnd: event_hwnd, .. }) if *event_hwnd == hwnd),
            "releasing pushes End: {events:?}"
        );
        assert!(
            events.iter().all(|event| matches!(
                event,
                PetInputEvent::End { .. } | PetInputEvent::Cancel { .. }
            )),
            "releasing only pushes End (plus capture-loss Cancel): {events:?}"
        );
    }

    #[test]
    fn pet_window_capture_loss_cancels_drag_and_restores_hand_cursor() {
        ensure_window_class();
        let window = PetWindow::new(0, 0, 4, 4).expect("create pet window");
        let (hand, size_all) = crate::cursor::cursor_handles();
        let hwnd = window.hwnd.0 as usize;
        let _ = take_input_events();

        unsafe {
            def_window_proc(window.hwnd, WM_LBUTTONDOWN, WPARAM(1), LPARAM(0));
        }
        assert_eq!(
            unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursor() }.0 as usize,
            size_all,
            "pressing a pet shows the system IDC_SIZEALL cursor"
        );
        let _ = take_input_events();

        let lost = unsafe { def_window_proc(window.hwnd, WM_CAPTURECHANGED, WPARAM(0), LPARAM(0)) };
        assert_eq!(lost.0, 0, "WM_CAPTURECHANGED keeps returning 0");
        assert_eq!(
            unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursor() }.0 as usize,
            hand,
            "losing capture returns to the system IDC_HAND cursor"
        );
        let events = take_input_events();
        assert!(
            matches!(events.as_slice(), [PetInputEvent::Cancel { hwnd: event_hwnd }] if *event_hwnd == hwnd),
            "losing capture pushes Cancel: {events:?}"
        );
    }

    #[test]
    fn topmost_reassert_scheduling_skips_while_tray_menu_is_open() {
        for trigger in [
            TopmostTrigger::Tick,
            TopmostTrigger::DragStart,
            TopmostTrigger::Landed,
        ] {
            assert!(!should_reassert_topmost(
                trigger,
                TOPMOST_REASSERT_INTERVAL_TICKS * 2,
                true
            ));
        }
    }
}
