use std::ffi::c_void;
use std::mem::size_of;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, WPARAM,
};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::{
    AttachThreadInput, CreateMutexW, GetCurrentThreadId, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, BringWindowToTop, FindWindowW, FlashWindowEx, GetForegroundWindow,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, SendMessageW,
    SetForegroundWindow, ShowWindow, FLASHWINFO, FLASHW_ALL, FLASHW_TIMERNOFG, SHOW_WINDOW_CMD,
    SW_RESTORE, SW_SHOW, WM_CLOSE, WM_COPYDATA,
};

use crate::config::Selection;
use crate::selector::SELECTOR_TITLE;

pub const BRIDGE_COPYDATA_TAG: usize = 0x4D56_5345; // "MVSE"
const SELECTOR_FOCUS_RETRIES: usize = 20;
const SELECTOR_FOCUS_RETRY_DELAY_MS: u64 = 50;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BridgeMessage {
    Apply { selection: Selection },
    OpenSelector,
    InstallUpdate,
}

pub fn encode_message(message: &BridgeMessage) -> Vec<u8> {
    serde_json::to_vec(message).expect("bridge message serialization cannot fail")
}

pub fn decode_message(bytes: &[u8]) -> Option<BridgeMessage> {
    serde_json::from_slice(bytes).ok()
}

pub fn main_mutex_name() -> PCWSTR {
    w!("Local\\MascotaVirtualMain")
}

pub fn selector_mutex_name() -> PCWSTR {
    w!("Local\\MascotaVirtualSelector")
}

pub struct InstanceGuard {
    handle: HANDLE,
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

pub fn acquire_instance_mutex(name: PCWSTR) -> Result<Option<InstanceGuard>, String> {
    unsafe {
        let handle = CreateMutexW(None, false, name)
            .map_err(|error| format!("CreateMutexW failed: {error}"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(handle);
            Ok(None)
        } else {
            Ok(Some(InstanceGuard { handle }))
        }
    }
}

pub fn instance_mutex_exists(name: PCWSTR) -> bool {
    unsafe {
        match OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, name) {
            Ok(handle) => {
                let _ = CloseHandle(handle);
                true
            }
            Err(_) => false,
        }
    }
}

pub fn find_tray_window() -> Option<HWND> {
    unsafe { FindWindowW(w!("MascotaVirtualTray"), None::<&PCWSTR>).ok() }
}

/// Locates the selector's top-level window by its exact title.
pub fn find_selector_window() -> Option<HWND> {
    let title: Vec<u16> = SELECTOR_TITLE
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe { FindWindowW(None::<&PCWSTR>, PCWSTR(title.as_ptr())).ok() }
}

pub fn close_selector_with<F, G>(find: F, post: G) -> bool
where
    F: FnOnce() -> Option<HWND>,
    G: FnOnce(HWND) -> bool,
{
    match find() {
        Some(hwnd) => post(hwnd),
        None => false,
    }
}

pub fn close_selector_window() -> bool {
    close_selector_with(find_selector_window, |hwnd| unsafe {
        PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok()
    })
}

/// Which ShowWindow command makes an existing selector usable again.
///
/// A minimized window must be restored; a hidden one only needs to be shown.
pub fn selector_show_mode(is_minimized: bool, is_visible: bool) -> Option<SHOW_WINDOW_CMD> {
    if is_minimized {
        Some(SW_RESTORE)
    } else if !is_visible {
        Some(SW_SHOW)
    } else {
        None
    }
}

/// Grants the process that owns `hwnd` permission to call `SetForegroundWindow`.
///
/// A process holding the foreground (for example a freshly launched second
/// instance) calls this before asking another process to focus a window, so
/// the Windows foreground lock does not swallow the request.
pub fn allow_foreground_to_window_owner(hwnd: HWND) {
    unsafe {
        let mut process_id = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process_id as *mut u32));
        if process_id != 0 {
            let _ = AllowSetForegroundWindow(process_id);
        }
    }
}

/// Restores, shows and focuses an existing selector window.
///
/// Returns `true` when the selector ended up in the foreground. When the
/// foreground lock still refuses the switch, the window is flashed in the
/// taskbar as a documented fallback so the request stays visible to the user.
pub fn focus_selector_window(hwnd: HWND) -> bool {
    unsafe {
        let minimized = IsIconic(hwnd).as_bool();
        let visible = IsWindowVisible(hwnd).as_bool();
        if let Some(mode) = selector_show_mode(minimized, visible) {
            let _ = ShowWindow(hwnd, mode);
        }
        if bring_to_foreground(hwnd) {
            return true;
        }
        // Lend our input state to the thread that owns the foreground window:
        // Windows only honours SetForegroundWindow from the foreground thread
        // or from a thread attached to it.
        let current_thread = GetCurrentThreadId();
        let foreground_window = GetForegroundWindow();
        let foreground_thread = if foreground_window.0.is_null() {
            0
        } else {
            GetWindowThreadProcessId(foreground_window, None)
        };
        let attached = foreground_thread != 0
            && foreground_thread != current_thread
            && AttachThreadInput(current_thread, foreground_thread, true).as_bool();
        let focused = bring_to_foreground(hwnd);
        if attached {
            let _ = AttachThreadInput(current_thread, foreground_thread, false);
        }
        if focused {
            return true;
        }
        let flash = FLASHWINFO {
            cbSize: size_of::<FLASHWINFO>() as u32,
            hwnd,
            dwFlags: FLASHW_ALL | FLASHW_TIMERNOFG,
            uCount: 3,
            dwTimeout: 0,
        };
        let _ = FlashWindowEx(&flash);
        false
    }
}

unsafe fn bring_to_foreground(hwnd: HWND) -> bool {
    unsafe {
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(hwnd);
        GetForegroundWindow() == hwnd
    }
}

/// Focuses the running selector, waiting briefly for its window to appear.
///
/// Only call this when a selector process already exists: it never spawns one.
pub fn focus_existing_selector() -> bool {
    for attempt in 0..SELECTOR_FOCUS_RETRIES {
        if let Some(hwnd) = find_selector_window() {
            return focus_selector_window(hwnd);
        }
        if attempt + 1 < SELECTOR_FOCUS_RETRIES {
            std::thread::sleep(Duration::from_millis(SELECTOR_FOCUS_RETRY_DELAY_MS));
        }
    }
    false
}

pub fn send_to_tray(message: &BridgeMessage) -> bool {
    let Some(hwnd) = find_tray_window() else {
        return false;
    };
    let payload = encode_message(message);
    let data = COPYDATASTRUCT {
        dwData: BRIDGE_COPYDATA_TAG,
        cbData: payload.len() as u32,
        lpData: payload.as_ptr() as *mut c_void,
    };
    unsafe {
        SendMessageW(
            hwnd,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&data as *const COPYDATASTRUCT as isize),
        )
        .0 == 1
    }
}

/// Decodes a WM_COPYDATA payload sent with `BRIDGE_COPYDATA_TAG`.
///
/// # Safety
/// `lparam` must point to a valid `COPYDATASTRUCT` whose `lpData` buffer is
/// valid for `cbData` bytes for the duration of the call, as guaranteed
/// inside a WM_COPYDATA window procedure.
pub unsafe fn decode_copy_data(_wparam: WPARAM, lparam: LPARAM) -> Option<BridgeMessage> {
    if lparam.0 == 0 {
        return None;
    }
    let data = unsafe { &*(lparam.0 as *const COPYDATASTRUCT) };
    if data.dwData != BRIDGE_COPYDATA_TAG || data.lpData.is_null() {
        return None;
    }
    let len = data.cbData as usize;
    if len == 0 || len > 64 * 1024 {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data.lpData as *const u8, len) };
    decode_message(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::Species;
    use windows::Win32::UI::WindowsAndMessaging::{SW_RESTORE, SW_SHOW};

    #[test]
    fn apply_message_encodes_and_decodes() {
        let message = BridgeMessage::Apply {
            selection: Selection {
                cat: 2,
                dog: 0,
                cow: 1,
                horse: 0,
                chicken: 1,
                luffy: 0,
                zoro: 0,
                sanji: 0,
                tomoe: 0,
                law: 0,
                messi: 0,
                cristiano: 0,
                leclerc: 0,
                pato: 0,
                ace: 0,
                spiderman: 0,
                arbolito: 0,
                asta: 0,
                duck_positions: Vec::new(),
                arbolito_positions: Vec::new(),
                install_prompt_declined_for: None,
            },
        };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"type\":\"apply\""));
        assert_eq!(decode_message(&bytes), Some(message));
    }

    #[test]
    fn apply_message_round_trips_new_character_counts() {
        let luffy = Species::from_keyword("luffy").expect("luffy species");
        let zoro = Species::from_keyword("zoro").expect("zoro species");
        let mut selection = Selection::default();
        assert!(selection.add(luffy));
        assert!(selection.add(luffy));
        assert!(selection.add(zoro));
        let message = BridgeMessage::Apply { selection };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"luffy\":2"), "json: {json}");
        assert!(json.contains("\"zoro\":1"), "json: {json}");
        assert_eq!(decode_message(&bytes), Some(message));
    }

    #[test]
    fn apply_message_round_trips_six_new_character_counts() {
        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        for (species, count) in [
            (Species::Sanji, 1),
            (Species::Tomoe, 2),
            (Species::Law, 1),
            (Species::Messi, 1),
            (Species::Cristiano, 2),
            (Species::Leclerc, 3),
        ] {
            for _ in 0..count {
                assert!(selection.add(species));
            }
        }
        let message = BridgeMessage::Apply { selection };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        for key in ["sanji", "tomoe", "law", "messi", "cristiano", "leclerc"] {
            assert!(
                json.contains(&format!("\"{key}\":")),
                "json missing {key}: {json}"
            );
        }
        assert_eq!(decode_message(&bytes), Some(message));
    }

    #[test]
    fn apply_message_round_trips_duck_count() {
        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        assert!(selection.add(Species::Duck));
        assert!(selection.add(Species::Duck));
        let message = BridgeMessage::Apply { selection };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"pato\":2"), "json: {json}");
        assert_eq!(decode_message(&bytes), Some(message));
    }

    #[test]
    fn apply_message_round_trips_ace_count() {
        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        assert!(selection.add(Species::Ace));
        assert!(selection.add(Species::Ace));
        let message = BridgeMessage::Apply { selection };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"ace\":2"), "json: {json}");
        assert_eq!(decode_message(&bytes), Some(message));
    }

    #[test]
    fn apply_message_round_trips_spiderman_count() {
        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        assert!(selection.add(Species::Spiderman));
        assert!(selection.add(Species::Spiderman));
        let message = BridgeMessage::Apply { selection };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"spiderman\":2"), "json: {json}");
        assert_eq!(decode_message(&bytes), Some(message));
    }

    #[test]
    fn open_selector_message_encodes_and_decodes() {
        let bytes = encode_message(&BridgeMessage::OpenSelector);
        assert_eq!(decode_message(&bytes), Some(BridgeMessage::OpenSelector));
    }

    #[test]
    fn install_update_message_encodes_and_decodes() {
        let bytes = encode_message(&BridgeMessage::InstallUpdate);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"install_update\""), "json: {json}");
        assert_eq!(decode_message(&bytes), Some(BridgeMessage::InstallUpdate));
    }

    #[test]
    fn invalid_payloads_are_rejected() {
        assert_eq!(decode_message(b""), None);
        assert_eq!(decode_message(b"not json"), None);
        assert_eq!(decode_message(br#"{"type":"unknown"}"#), None);
        assert_eq!(decode_message(br#"{"type":"apply"}"#), None);
    }

    #[test]
    fn close_selector_posts_close_only_when_window_exists() {
        let dummy = HWND(0x1234 as *mut c_void);
        let posted = std::cell::Cell::new(0usize);
        assert!(close_selector_with(
            || Some(dummy),
            |hwnd| {
                posted.set(hwnd.0 as usize);
                true
            }
        ));
        assert_eq!(posted.get(), dummy.0 as usize);
        let called = std::cell::Cell::new(false);
        assert!(!close_selector_with(
            || None,
            |_| {
                called.set(true);
                true
            }
        ));
        assert!(!called.get());
    }

    #[test]
    fn minimized_selector_is_restored() {
        assert_eq!(
            selector_show_mode(true, true).map(|cmd| cmd.0),
            Some(SW_RESTORE.0)
        );
        assert_eq!(
            selector_show_mode(true, false).map(|cmd| cmd.0),
            Some(SW_RESTORE.0)
        );
    }

    #[test]
    fn hidden_selector_is_shown_and_visible_one_needs_no_show() {
        assert_eq!(
            selector_show_mode(false, false).map(|cmd| cmd.0),
            Some(SW_SHOW.0)
        );
        assert_eq!(selector_show_mode(false, true), None);
    }
    #[test]
    fn apply_message_round_trips_arbolito_count() {
        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        assert!(selection.add(Species::Arbolito));
        assert!(selection.add(Species::Arbolito));
        let message = BridgeMessage::Apply { selection };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"arbolito\":2"), "json: {json}");
        assert_eq!(decode_message(&bytes), Some(message));
    }

}
