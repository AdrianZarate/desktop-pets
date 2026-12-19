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
    RegisterClassExW, ShowWindow, TranslateMessage, UpdateLayeredWindow, MSG, SW_SHOWNOACTIVATE,
    ULW_ALPHA, WM_CAPTURECHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_TIMER,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::sprite::Image;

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

            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = width as i32;
            bmi.bmiHeader.biHeight = -(height as i32);
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB.0;
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = match CreateDIBSection(
                screen_dc,
                &bmi,
                DIB_RGB_COLORS,
                &mut bits,
                None::<&windows::Win32::Foundation::HANDLE>,
                0,
            ) {
                Ok(bitmap) => bitmap,
                Err(e) => {
                    let _ = DeleteDC(mem_dc);
                    let _ = ReleaseDC(desktop_hwnd, screen_dc);
                    let _ = DestroyWindow(hwnd);
                    return Err(format!("CreateDIBSection failed: {e}"));
                }
            };
            let old_bitmap = SelectObject(mem_dc, HGDIOBJ(bitmap.0));
            let _ = ReleaseDC(desktop_hwnd, screen_dc);

            let window = Self {
                hwnd,
                mem_dc,
                bitmap,
                old_bitmap,
                bits: bits as *mut u8,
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

    pub fn update(&self, x: i32, y: i32, image: &Image) -> Result<(), String> {
        let expected = (self.width * self.height * 4) as usize;
        if image.width != self.width || image.height != self.height || image.bgra.len() != expected
        {
            return Err("image dimensions do not match layered window".to_string());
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
