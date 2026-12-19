use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::size_of;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS,
    HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    RegisterClassExW, SetWindowPos, ShowWindow, TranslateMessage, UpdateLayeredWindow,
    HWND_TOPMOST, MSG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    SW_SHOWNOACTIVATE, ULW_ALPHA, WM_CAPTURECHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::sprite::Image;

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
        WM_LBUTTONDOWN => {
            // Layered windows with per-pixel alpha only receive this on an
            // opaque pixel, so transparent clicks keep passing through.
            let _ = SetCapture(hwnd);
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
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if lparam.0 == 0 {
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

    pub fn update(&mut self, x: i32, y: i32, image: &Image) -> Result<(), String> {
        if image.width != self.width || image.height != self.height {
            self.resize(image.width, image.height)?;
        }
        let expected = (self.width * self.height * 4) as usize;
        if image.bgra.len() != expected {
            return Err("image buffer does not match its dimensions".to_string());
        }
        unsafe {
            std::ptr::copy_nonoverlapping(image.bgra.as_ptr(), self.bits, expected);
            let pt_dst = POINT { x, y };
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
