use std::ffi::c_void;

use serde::{Deserialize, Serialize};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, WPARAM,
};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SendMessageW, WM_COPYDATA};

use crate::config::Selection;

pub const BRIDGE_COPYDATA_TAG: usize = 0x4D56_5345; // "MVSE"

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BridgeMessage {
    Apply { selection: Selection },
    OpenSelector,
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

    #[test]
    fn apply_message_encodes_and_decodes() {
        let message = BridgeMessage::Apply {
            selection: Selection {
                cat: 2,
                dog: 0,
                cow: 1,
                horse: 0,
                chicken: 1,
            },
        };
        let bytes = encode_message(&message);
        let json = std::str::from_utf8(&bytes).unwrap();
        assert!(json.contains("\"type\":\"apply\""));
        assert_eq!(decode_message(&bytes), Some(message));
    }

    #[test]
    fn open_selector_message_encodes_and_decodes() {
        let bytes = encode_message(&BridgeMessage::OpenSelector);
        assert_eq!(decode_message(&bytes), Some(BridgeMessage::OpenSelector));
    }

    #[test]
    fn invalid_payloads_are_rejected() {
        assert_eq!(decode_message(b""), None);
        assert_eq!(decode_message(b"not json"), None);
        assert_eq!(decode_message(br#"{"type":"unknown"}"#), None);
        assert_eq!(decode_message(br#"{"type":"apply"}"#), None);
    }
}
