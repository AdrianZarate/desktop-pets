use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::size_of;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, GetDC, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon,
    DestroyMenu, DestroyWindow, GetCursorPos, PostMessageW, RegisterClassExW,
    RegisterWindowMessageW, SetForegroundWindow, TrackPopupMenu, HICON, HMENU, ICONINFO,
    MF_CHECKED, MF_SEPARATOR, MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CONTEXTMENU,
    WM_COPYDATA, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP,
    WM_SETTINGCHANGE, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_OVERLAPPED,
};

use crate::ipc::{self, BridgeMessage};
use crate::sprite::Sprite;

pub const TRAY_TOOLTIP: &str = "Mascota virtual";
pub const MENU_LABEL_CHOOSE_PETS: &str = "Elegir mascotas…";
pub const MENU_LABEL_AUTOSTART: &str = "Iniciar con Windows";
pub const MENU_LABEL_EXIT: &str = "Salir";
pub const MENU_ID_CHOOSE_PETS: u32 = 1;
pub const MENU_ID_EXIT: u32 = 2;
pub const MENU_ID_AUTOSTART: u32 = 3;
pub const ICON_SIZE: u32 = 32;

const TRAY_ICON_ID: u32 = 1;
const WM_TRAY_CALLBACK: u32 = WM_APP + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    ChoosePets,
    ToggleAutostart,
    Exit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconBitmap {
    pub width: u32,
    pub height: u32,
    /// Top-down rows of premultiplied BGRA pixels.
    pub bgra: Vec<u8>,
    /// 1bpp AND mask with WORD-aligned rows; bit 1 means transparent.
    pub mask: Vec<u8>,
}

pub fn command_for_menu_id(id: u32) -> Option<TrayCommand> {
    match id {
        MENU_ID_CHOOSE_PETS => Some(TrayCommand::ChoosePets),
        MENU_ID_AUTOSTART => Some(TrayCommand::ToggleAutostart),
        MENU_ID_EXIT => Some(TrayCommand::Exit),
        _ => None,
    }
}

fn mask_row_bytes(width: u32) -> u32 {
    width.div_ceil(16) * 2
}

pub fn icon_bitmap(sprite: &Sprite, size: u32) -> IconBitmap {
    let size = size.max(1);
    let src_width = sprite.width().max(1);
    let src_height = sprite.height().max(1);
    let row_bytes = mask_row_bytes(size) as usize;
    let mut bgra = vec![0u8; (size * size * 4) as usize];
    let mut mask = vec![0u8; row_bytes * size as usize];

    for y in 0..size {
        let src_y = ((y as u64 * src_height as u64) / size as u64) as u32;
        for x in 0..size {
            let src_x = ((x as u64 * src_width as u64) / size as u64) as u32;
            let pixel = sprite.pixel(src_x, src_y);
            let offset = ((y * size + x) * 4) as usize;
            bgra[offset..offset + 4].copy_from_slice(&pixel.premultiplied_bgra());
            if pixel.a == 0 {
                let mask_index = y as usize * row_bytes + (x / 8) as usize;
                mask[mask_index] |= 0x80 >> (x % 8);
            }
        }
    }

    IconBitmap {
        width: size,
        height: size,
        bgra,
        mask,
    }
}

struct TrayRuntime {
    hwnd: HWND,
    icon: HICON,
}

thread_local! {
    static RUNTIME: RefCell<Option<TrayRuntime>> = const { RefCell::new(None) };
    static COMMANDS: RefCell<Vec<TrayCommand>> = const { RefCell::new(Vec::new()) };
    static BRIDGE_MESSAGES: RefCell<Vec<BridgeMessage>> = const { RefCell::new(Vec::new()) };
    static TASKBAR_CREATED_MESSAGE: Cell<u32> = const { Cell::new(0) };
    static MENU_OPEN: Cell<bool> = const { Cell::new(false) };
    static MONITOR_REFRESH_REQUESTED: Cell<bool> = const { Cell::new(false) };
}

/// True while the tray popup menu is being tracked; pet windows must not
/// re-assert topmost then because it could hide the menu.
pub fn is_menu_open() -> bool {
    MENU_OPEN.with(|open| open.get())
}

fn request_monitor_refresh() {
    MONITOR_REFRESH_REQUESTED.with(|flag| flag.set(true));
}

/// Returns true once per pending request to re-enumerate monitors/work areas
/// after a Windows broadcast (setting/display/DPI change or taskbar restart).
pub fn take_monitor_refresh_request() -> bool {
    MONITOR_REFRESH_REQUESTED.with(|flag| flag.replace(false))
}

fn push_command(command: TrayCommand) {
    COMMANDS.with(|commands| commands.borrow_mut().push(command));
}

pub fn take_commands() -> Vec<TrayCommand> {
    COMMANDS.with(|commands| commands.borrow_mut().drain(..).collect())
}

pub fn take_bridge_messages() -> Vec<BridgeMessage> {
    BRIDGE_MESSAGES.with(|messages| messages.borrow_mut().drain(..).collect())
}

fn wide_null(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn notify_data(hwnd: HWND, icon: HICON) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY_CALLBACK,
        hIcon: icon,
        ..Default::default()
    };
    let tip = wide_null(TRAY_TOOLTIP);
    let len = tip.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&tip[..len]);
    nid
}

unsafe fn readd_icon() {
    let Some((hwnd, icon)) = RUNTIME.with(|r| {
        r.borrow()
            .as_ref()
            .map(|runtime| (runtime.hwnd, runtime.icon))
    }) else {
        return;
    };
    let nid = notify_data(hwnd, icon);
    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe extern "system" fn tray_window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let taskbar_created = TASKBAR_CREATED_MESSAGE.with(|m| m.get());
    if taskbar_created != 0 && msg == taskbar_created {
        readd_icon();
        request_monitor_refresh();
        return LRESULT(0);
    }

    if msg == WM_SETTINGCHANGE || msg == WM_DISPLAYCHANGE || msg == WM_DPICHANGED {
        request_monitor_refresh();
    }

    if msg == WM_COPYDATA {
        if let Some(message) = unsafe { ipc::decode_copy_data(wparam, lparam) } {
            BRIDGE_MESSAGES.with(|messages| messages.borrow_mut().push(message));
            return LRESULT(1);
        }
        return LRESULT(0);
    }

    if msg == WM_TRAY_CALLBACK {
        let event = (lparam.0 & 0xFFFF) as u32;
        if event == WM_RBUTTONUP || event == WM_LBUTTONUP || event == WM_CONTEXTMENU {
            show_menu(hwnd);
        }
        return LRESULT(0);
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn show_menu(hwnd: HWND) {
    let Ok(menu) = CreatePopupMenu() else {
        return;
    };
    let choose_label = wide_null(MENU_LABEL_CHOOSE_PETS);
    let autostart_label = wide_null(MENU_LABEL_AUTOSTART);
    let exit_label = wide_null(MENU_LABEL_EXIT);
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        MENU_ID_CHOOSE_PETS as usize,
        PCWSTR(choose_label.as_ptr()),
    );
    let autostart_flags =
        if crate::autostart::current_state() == crate::autostart::AutostartState::Enabled {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
    let _ = AppendMenuW(
        menu,
        autostart_flags,
        MENU_ID_AUTOSTART as usize,
        PCWSTR(autostart_label.as_ptr()),
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(
        menu,
        MF_STRING,
        MENU_ID_EXIT as usize,
        PCWSTR(exit_label.as_ptr()),
    );

    let mut point = POINT::default();
    let _ = GetCursorPos(&mut point);
    // Required so the popup menu closes when the user clicks elsewhere.
    let _ = SetForegroundWindow(hwnd);
    MENU_OPEN.with(|open| open.set(true));
    let selected = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        0,
        hwnd,
        None,
    )
    .0 as u32;
    MENU_OPEN.with(|open| open.set(false));
    let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);

    if let Some(command) = command_for_menu_id(selected) {
        push_command(command);
    }
}

unsafe fn register_tray_class() -> Result<(), String> {
    let module =
        GetModuleHandleW(None::<&PCWSTR>).map_err(|e| format!("GetModuleHandleW failed: {e}"))?;
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(tray_window_proc),
        hInstance: HINSTANCE(module.0),
        lpszClassName: w!("MascotaVirtualTray"),
        ..Default::default()
    };
    if RegisterClassExW(&wc) == 0 {
        return Err("RegisterClassExW(tray) failed".to_string());
    }
    Ok(())
}

unsafe fn create_icon_from_sprite(sprite: &Sprite, size: u32) -> Result<HICON, String> {
    let bitmap = icon_bitmap(sprite, size);
    let width = bitmap.width as i32;
    let height = bitmap.height as i32;
    let desktop_hwnd = HWND(std::ptr::null_mut());
    let screen_dc = GetDC(desktop_hwnd);
    if screen_dc.is_invalid() {
        return Err("GetDC failed".to_string());
    }

    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = width;
    bmi.bmiHeader.biHeight = height;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB.0;
    let mut bits: *mut c_void = std::ptr::null_mut();
    let color = match CreateDIBSection(
        screen_dc,
        &bmi,
        DIB_RGB_COLORS,
        &mut bits,
        None::<&windows::Win32::Foundation::HANDLE>,
        0,
    ) {
        Ok(bitmap) => bitmap,
        Err(e) => {
            let _ = ReleaseDC(desktop_hwnd, screen_dc);
            return Err(format!("CreateDIBSection failed: {e}"));
        }
    };
    let _ = ReleaseDC(desktop_hwnd, screen_dc);

    // The DIB is bottom-up; copy the top-down helper rows in reverse order.
    let row_bytes = bitmap.width as usize * 4;
    let dst = std::slice::from_raw_parts_mut(bits as *mut u8, row_bytes * bitmap.height as usize);
    for y in 0..bitmap.height as usize {
        let src_start = y * row_bytes;
        let dst_start = (bitmap.height as usize - 1 - y) * row_bytes;
        dst[dst_start..dst_start + row_bytes]
            .copy_from_slice(&bitmap.bgra[src_start..src_start + row_bytes]);
    }

    let mask = CreateBitmap(
        width,
        height,
        1,
        1,
        Some(bitmap.mask.as_ptr() as *const c_void),
    );
    if mask.0.is_null() {
        let _ = DeleteObject(HGDIOBJ(color.0));
        return Err("CreateBitmap(mask) failed".to_string());
    }

    let info = ICONINFO {
        fIcon: BOOL(1),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
    let icon = CreateIconIndirect(&info);
    let _ = DeleteObject(HGDIOBJ(mask.0));
    let _ = DeleteObject(HGDIOBJ(color.0));
    icon.map_err(|e| format!("CreateIconIndirect failed: {e}"))
}

pub struct TrayIcon {
    hwnd: HWND,
    icon: HICON,
}

impl TrayIcon {
    pub fn new(sprite: &Sprite) -> Result<Self, String> {
        unsafe {
            register_tray_class()?;
            let module = GetModuleHandleW(None::<&PCWSTR>)
                .map_err(|e| format!("GetModuleHandleW failed: {e}"))?;
            // Hidden top-level window (never shown): unlike a message-only
            // window, it receives the TaskbarCreated broadcast when Explorer
            // restarts, so the tray icon can be re-added.
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("MascotaVirtualTray"),
                w!("Mascota Virtual"),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None::<&HWND>,
                None::<&HMENU>,
                HINSTANCE(module.0),
                None,
            )
            .map_err(|e| format!("CreateWindowExW(tray) failed: {e}"))?;

            let icon = match create_icon_from_sprite(sprite, ICON_SIZE) {
                Ok(icon) => icon,
                Err(e) => {
                    let _ = DestroyWindow(hwnd);
                    return Err(e);
                }
            };

            let taskbar_message = RegisterWindowMessageW(w!("TaskbarCreated"));
            TASKBAR_CREATED_MESSAGE.with(|m| m.set(taskbar_message));
            RUNTIME.with(|r| {
                *r.borrow_mut() = Some(TrayRuntime { hwnd, icon });
            });

            let nid = notify_data(hwnd, icon);
            if !Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
                RUNTIME.with(|r| {
                    r.borrow_mut().take();
                });
                TASKBAR_CREATED_MESSAGE.with(|m| m.set(0));
                let _ = DestroyIcon(icon);
                let _ = DestroyWindow(hwnd);
                return Err("Shell_NotifyIconW(NIM_ADD) failed".to_string());
            }

            Ok(Self { hwnd, icon })
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            let nid = notify_data(self.hwnd, self.icon);
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            let _ = DestroyIcon(self.icon);
            let _ = DestroyWindow(self.hwnd);
        }
        RUNTIME.with(|r| {
            r.borrow_mut().take();
        });
        TASKBAR_CREATED_MESSAGE.with(|m| m.set(0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behavior::BehaviorState;
    use crate::sprite::{frames_for, Species, ORANGE};

    #[test]
    fn menu_ids_map_to_commands() {
        assert_eq!(
            command_for_menu_id(MENU_ID_CHOOSE_PETS),
            Some(TrayCommand::ChoosePets)
        );
        assert_eq!(
            command_for_menu_id(MENU_ID_AUTOSTART),
            Some(TrayCommand::ToggleAutostart)
        );
        assert_eq!(command_for_menu_id(MENU_ID_EXIT), Some(TrayCommand::Exit));
        assert_eq!(command_for_menu_id(0), None);
        assert_eq!(command_for_menu_id(4), None);
        assert_eq!(command_for_menu_id(u32::MAX), None);
    }

    #[test]
    fn tray_texts_match_spec() {
        assert_eq!(TRAY_TOOLTIP, "Mascota virtual");
        assert_eq!(MENU_LABEL_CHOOSE_PETS, "Elegir mascotas…");
        assert_eq!(MENU_LABEL_AUTOSTART, "Iniciar con Windows");
        assert_eq!(MENU_LABEL_EXIT, "Salir");
    }

    #[test]
    fn icon_bitmap_32_from_idle_cat() {
        let cat = frames_for(Species::Cat, BehaviorState::Idle).remove(0);
        let bitmap = icon_bitmap(&cat, 32);
        assert_eq!((bitmap.width, bitmap.height), (32, 32));
        assert_eq!(bitmap.bgra.len(), 32 * 32 * 4);
        // 1bpp mask rows are WORD aligned: 32 px -> 4 bytes per row.
        assert_eq!(bitmap.mask.len(), 32 * 4);

        // Corner is transparent: zero color and mask bit 1 (screen shows through).
        assert_eq!(&bitmap.bgra[0..4], &[0, 0, 0, 0]);
        assert_ne!(bitmap.mask[0] & 0x80, 0, "top-left must be masked out");

        // Head pixel (16,12) is opaque cat orange, premultiplied BGRA.
        let offset = (12 * 32 + 16) * 4;
        assert_eq!(&bitmap.bgra[offset..offset + 4], &[74, 164, 242, 255]);
        let mask_index = 12 * 4 + 16 / 8;
        assert_eq!(bitmap.mask[mask_index] & 0x80, 0, "opaque pixel not masked");
    }

    #[test]
    fn icon_bitmap_16_resamples_and_sizes_mask() {
        let cat = frames_for(Species::Cat, BehaviorState::Idle).remove(0);
        let bitmap = icon_bitmap(&cat, 16);
        assert_eq!((bitmap.width, bitmap.height), (16, 16));
        assert_eq!(bitmap.bgra.len(), 16 * 16 * 4);
        // 16 px -> 2 bytes per mask row, WORD aligned.
        assert_eq!(bitmap.mask.len(), 16 * 2);

        // Nearest-neighbor: (8,6) maps to source (16,12), opaque orange.
        let offset = (6 * 16 + 8) * 4;
        assert_eq!(&bitmap.bgra[offset..offset + 4], &[74, 164, 242, 255]);
        let mask_index = 6 * 2 + 8 / 8;
        assert_eq!(bitmap.mask[mask_index] & 0x80, 0);

        // Top-left remains transparent and masked.
        assert_eq!(&bitmap.bgra[0..4], &[0, 0, 0, 0]);
        assert_ne!(bitmap.mask[0] & 0x80, 0);

        // Matches the sprite's own premultiplied conversion at the sampled point.
        let expected = cat.pixel(16, 12).premultiplied_bgra();
        assert_eq!(expected, ORANGE.premultiplied_bgra(), "sample sanity check");
    }
}
