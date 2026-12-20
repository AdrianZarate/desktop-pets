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
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_WARNING, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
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
pub const MENU_LABEL_SEARCH_UPDATES: &str = "Buscar actualizaciones";
pub const MENU_LABEL_UNINSTALL: &str = "Desinstalar";
pub const MENU_ID_CHOOSE_PETS: u32 = 1;
pub const MENU_ID_EXIT: u32 = 2;
pub const MENU_ID_AUTOSTART: u32 = 3;
pub const MENU_ID_SEARCH_UPDATES: u32 = 4;
pub const MENU_ID_INSTALL_UPDATE: u32 = 5;
pub const MENU_ID_UNINSTALL: u32 = 6;
pub const ICON_SIZE: u32 = 32;

pub fn install_update_label(version: &str) -> String {
    format!("Actualizar a {version}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    pub id: u32,
    pub label: String,
    pub checked: bool,
    pub separator: bool,
}

pub fn menu_entries(
    autostart_enabled: bool,
    update_version: Option<&str>,
    installed: bool,
) -> Vec<MenuEntry> {
    let mut entries = vec![MenuEntry {
        id: MENU_ID_CHOOSE_PETS,
        label: MENU_LABEL_CHOOSE_PETS.to_string(),
        checked: false,
        separator: false,
    }];
    if let Some(version) = update_version {
        entries.push(MenuEntry {
            id: MENU_ID_INSTALL_UPDATE,
            label: install_update_label(version),
            checked: false,
            separator: false,
        });
    }
    entries.push(MenuEntry {
        id: MENU_ID_SEARCH_UPDATES,
        label: MENU_LABEL_SEARCH_UPDATES.to_string(),
        checked: false,
        separator: false,
    });
    entries.push(MenuEntry {
        id: MENU_ID_AUTOSTART,
        label: MENU_LABEL_AUTOSTART.to_string(),
        checked: autostart_enabled,
        separator: false,
    });
    if installed {
        entries.push(MenuEntry {
            id: MENU_ID_UNINSTALL,
            label: MENU_LABEL_UNINSTALL.to_string(),
            checked: false,
            separator: false,
        });
    }
    entries.push(MenuEntry {
        id: 0,
        label: String::new(),
        checked: false,
        separator: true,
    });
    entries.push(MenuEntry {
        id: MENU_ID_EXIT,
        label: MENU_LABEL_EXIT.to_string(),
        checked: false,
        separator: false,
    });
    entries
}

pub fn fill_wide(buffer: &mut [u16], text: &str) {
    for slot in buffer.iter_mut() {
        *slot = 0;
    }
    let capacity = buffer.len().saturating_sub(1);
    for (slot, value) in buffer.iter_mut().zip(text.encode_utf16().take(capacity)) {
        *slot = value;
    }
}

const TRAY_ICON_ID: u32 = 1;
const WM_TRAY_CALLBACK: u32 = WM_APP + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    ChoosePets,
    ToggleAutostart,
    SearchUpdates,
    InstallUpdate,
    Uninstall,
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
        MENU_ID_SEARCH_UPDATES => Some(TrayCommand::SearchUpdates),
        MENU_ID_INSTALL_UPDATE => Some(TrayCommand::InstallUpdate),
        MENU_ID_UNINSTALL => Some(TrayCommand::Uninstall),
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
    static AVAILABLE_UPDATE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Remembers which update version (for example `v0.2.0`) the tray menu should
/// offer as "Actualizar a …", or `None` when there is no installable update.
pub fn set_available_update(version: Option<String>) {
    AVAILABLE_UPDATE.with(|slot| *slot.borrow_mut() = version);
}

fn available_update() -> Option<String> {
    AVAILABLE_UPDATE.with(|slot| slot.borrow().clone())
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
    let autostart_enabled =
        crate::autostart::current_state() == crate::autostart::AutostartState::Enabled;
    let update_version = available_update();
    let installed = crate::install::running_from_install();
    for entry in menu_entries(autostart_enabled, update_version.as_deref(), installed) {
        if entry.separator {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        } else {
            let flags = if entry.checked {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            let label = wide_null(&entry.label);
            let _ = AppendMenuW(menu, flags, entry.id as usize, PCWSTR(label.as_ptr()));
        }
    }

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
    pub fn balloon(&self, message: &str, warning: bool) {
        unsafe {
            let mut nid = notify_data(self.hwnd, self.icon);
            nid.uFlags = NIF_INFO;
            nid.dwInfoFlags = if warning { NIIF_WARNING } else { NIIF_INFO };
            fill_wide(&mut nid.szInfoTitle, TRAY_TOOLTIP);
            fill_wide(&mut nid.szInfo, message);
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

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
        assert_eq!(
            command_for_menu_id(MENU_ID_SEARCH_UPDATES),
            Some(TrayCommand::SearchUpdates)
        );
        assert_eq!(
            command_for_menu_id(MENU_ID_INSTALL_UPDATE),
            Some(TrayCommand::InstallUpdate)
        );
        assert_eq!(
            command_for_menu_id(MENU_ID_UNINSTALL),
            Some(TrayCommand::Uninstall)
        );
        assert_eq!(command_for_menu_id(MENU_ID_EXIT), Some(TrayCommand::Exit));
        assert_eq!(command_for_menu_id(0), None);
        assert_eq!(command_for_menu_id(99), None);
        assert_eq!(command_for_menu_id(u32::MAX), None);
    }

    #[test]
    fn tray_texts_match_spec() {
        assert_eq!(TRAY_TOOLTIP, "Mascota virtual");
        assert_eq!(MENU_LABEL_CHOOSE_PETS, "Elegir mascotas…");
        assert_eq!(MENU_LABEL_AUTOSTART, "Iniciar con Windows");
        assert_eq!(MENU_LABEL_EXIT, "Salir");
        assert_eq!(MENU_LABEL_SEARCH_UPDATES, "Buscar actualizaciones");
        assert_eq!(MENU_LABEL_UNINSTALL, "Desinstalar");
        assert_eq!(install_update_label("v0.2.0"), "Actualizar a v0.2.0");
    }

    #[test]
    fn menu_entries_include_update_items_in_order() {
        let entries = menu_entries(false, None, false);
        let ids: Vec<u32> = entries.iter().map(|entry| entry.id).collect();
        assert_eq!(
            ids,
            vec![
                MENU_ID_CHOOSE_PETS,
                MENU_ID_SEARCH_UPDATES,
                MENU_ID_AUTOSTART,
                0,
                MENU_ID_EXIT
            ]
        );
        let by_id = |id: u32| entries.iter().find(|entry| entry.id == id).unwrap();
        assert_eq!(by_id(MENU_ID_CHOOSE_PETS).label, MENU_LABEL_CHOOSE_PETS);
        assert_eq!(
            by_id(MENU_ID_SEARCH_UPDATES).label,
            MENU_LABEL_SEARCH_UPDATES
        );
        assert_eq!(by_id(MENU_ID_AUTOSTART).label, MENU_LABEL_AUTOSTART);
        assert!(!by_id(MENU_ID_AUTOSTART).checked);
        assert_eq!(by_id(MENU_ID_EXIT).label, MENU_LABEL_EXIT);
        assert!(entries.iter().any(|entry| entry.separator));

        let with_update = menu_entries(true, Some("v0.2.0"), false);
        let ids: Vec<u32> = with_update.iter().map(|entry| entry.id).collect();
        assert_eq!(
            ids,
            vec![
                MENU_ID_CHOOSE_PETS,
                MENU_ID_INSTALL_UPDATE,
                MENU_ID_SEARCH_UPDATES,
                MENU_ID_AUTOSTART,
                0,
                MENU_ID_EXIT
            ]
        );
        let update = with_update
            .iter()
            .find(|entry| entry.id == MENU_ID_INSTALL_UPDATE)
            .unwrap();
        assert_eq!(update.label, "Actualizar a v0.2.0");
        let autostart = with_update
            .iter()
            .find(|entry| entry.id == MENU_ID_AUTOSTART)
            .unwrap();
        assert!(autostart.checked);
    }

    #[test]
    fn uninstall_item_shows_only_for_the_installed_copy() {
        let portable = menu_entries(false, None, false);
        assert!(portable.iter().all(|entry| entry.id != MENU_ID_UNINSTALL));

        let installed = menu_entries(false, None, true);
        let ids: Vec<u32> = installed.iter().map(|entry| entry.id).collect();
        assert_eq!(
            ids,
            vec![
                MENU_ID_CHOOSE_PETS,
                MENU_ID_SEARCH_UPDATES,
                MENU_ID_AUTOSTART,
                MENU_ID_UNINSTALL,
                0,
                MENU_ID_EXIT
            ]
        );
        let uninstall = installed
            .iter()
            .find(|entry| entry.id == MENU_ID_UNINSTALL)
            .unwrap();
        assert_eq!(uninstall.label, MENU_LABEL_UNINSTALL);
        assert!(!uninstall.checked);
    }

    #[test]
    fn fill_wide_null_pads_and_truncates() {
        let mut buffer = [7u16; 5];
        fill_wide(&mut buffer, "abc");
        assert_eq!(buffer, [b'a' as u16, b'b' as u16, b'c' as u16, 0, 0]);
        let mut small = [0u16; 4];
        fill_wide(&mut small, "abcdef");
        assert_eq!(small, [b'a' as u16, b'b' as u16, b'c' as u16, 0]);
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
