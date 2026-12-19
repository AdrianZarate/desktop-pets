use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
    REG_VALUE_TYPE,
};

pub const RUN_KEY_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const VALUE_NAME: &str = "MascotaVirtual";
pub const AUTOSTART_FLAG: &str = "--autostart";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutostartState {
    Enabled,
    Disabled,
    /// The Run value exists but does not launch this exe with `--autostart`
    /// (for example, after moving the exe to another folder). It is shown
    /// unchecked in the menu and fixed by clicking the toggle.
    StalePath,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutostartAction {
    Enable,
    Disable,
}

/// Formats the Run value as a quoted exe path plus the internal `--autostart`
/// flag, so Windows starts the pets without popping the selector window.
pub fn format_run_value(exe_path: &Path) -> String {
    format!("\"{}\" {AUTOSTART_FLAG}", exe_path.display())
}

pub fn state_from_stored(stored: Option<&str>, current_exe: &Path) -> AutostartState {
    match stored {
        None => AutostartState::Disabled,
        Some(value) => {
            if value == format_run_value(current_exe) {
                AutostartState::Enabled
            } else {
                AutostartState::StalePath
            }
        }
    }
}

pub fn toggle_action(state: AutostartState) -> AutostartAction {
    match state {
        AutostartState::Enabled => AutostartAction::Disable,
        AutostartState::Disabled | AutostartState::StalePath => AutostartAction::Enable,
    }
}

pub fn current_state() -> AutostartState {
    let Ok(exe) = std::env::current_exe() else {
        return AutostartState::Disabled;
    };
    match read_value(RUN_KEY_SUBKEY, VALUE_NAME) {
        Ok(stored) => state_from_stored(stored.as_deref(), &exe),
        Err(_) => AutostartState::Disabled,
    }
}

pub fn toggle_current() -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("cannot determine current exe path: {error}"))?;
    let stored = read_value(RUN_KEY_SUBKEY, VALUE_NAME)?;
    let state = state_from_stored(stored.as_deref(), &exe);
    match toggle_action(state) {
        AutostartAction::Enable => write_value(RUN_KEY_SUBKEY, VALUE_NAME, &format_run_value(&exe)),
        AutostartAction::Disable => delete_value(RUN_KEY_SUBKEY, VALUE_NAME),
    }
}

fn wide_null(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn status_error(operation: &str, status: WIN32_ERROR) -> String {
    format!("{operation} failed: {}", status.0)
}

pub fn read_value(subkey: &str, value_name: &str) -> Result<Option<String>, String> {
    let subkey_w = wide_null(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_w.as_ptr()),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(status_error("RegOpenKeyExW", status));
    }

    let result = read_open_key(hkey, value_name);
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    result
}

fn read_open_key(hkey: HKEY, value_name: &str) -> Result<Option<String>, String> {
    let name_w = wide_null(value_name);
    let mut value_type = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut value_type),
            None,
            Some(&mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(status_error("RegQueryValueExW(size)", status));
    }
    if value_type != REG_SZ {
        return Err(format!("unexpected registry value type: {}", value_type.0));
    }
    if size == 0 {
        return Ok(Some(String::new()));
    }

    let mut buffer = vec![0u16; (size as usize).div_ceil(2)];
    let mut byte_size = size;
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut value_type),
            Some(buffer.as_mut_ptr() as *mut u8),
            Some(&mut byte_size),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(status_error("RegQueryValueExW(data)", status));
    }
    let chars = (byte_size as usize / 2).min(buffer.len());
    let slice = &buffer[..chars];
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    Ok(Some(String::from_utf16_lossy(&slice[..end])))
}

pub fn write_value(subkey: &str, value_name: &str, value: &str) -> Result<(), String> {
    let subkey_w = wide_null(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_w.as_ptr()),
            0,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
            None,
            &mut hkey,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(status_error("RegCreateKeyExW", status));
    }

    let name_w = wide_null(value_name);
    let value_w = wide_null(value);
    let bytes =
        unsafe { std::slice::from_raw_parts(value_w.as_ptr() as *const u8, value_w.len() * 2) };
    let status = unsafe { RegSetValueExW(hkey, PCWSTR(name_w.as_ptr()), 0, REG_SZ, Some(bytes)) };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if status != ERROR_SUCCESS {
        return Err(status_error("RegSetValueExW", status));
    }
    Ok(())
}

pub fn delete_value(subkey: &str, value_name: &str) -> Result<(), String> {
    let subkey_w = wide_null(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_w.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    if status != ERROR_SUCCESS {
        return Err(status_error("RegOpenKeyExW", status));
    }

    let name_w = wide_null(value_name);
    let status = unsafe { RegDeleteValueW(hkey, PCWSTR(name_w.as_ptr())) };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(status_error("RegDeleteValueW", status))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Registry::{RegDeleteTreeW, HKEY_CURRENT_USER};

    const TEST_SUBKEY: &str = r"Software\mascota-virtual-test";
    const TEST_VALUE: &str = "MascotaVirtualTest";

    struct TestKeyGuard(&'static str);

    impl TestKeyGuard {
        fn cleanup(&self) {
            let wide: Vec<u16> = self.0.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe {
                let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(wide.as_ptr()));
            }
        }
    }

    impl Drop for TestKeyGuard {
        fn drop(&mut self) {
            self.cleanup();
        }
    }

    #[test]
    fn run_value_quotes_path_with_spaces_and_appends_autostart() {
        let spaced = Path::new(r"C:\Program Files\Mascota Virtual\mascota-virtual.exe");
        assert_eq!(
            format_run_value(spaced),
            r#""C:\Program Files\Mascota Virtual\mascota-virtual.exe" --autostart"#
        );
        let plain = Path::new(r"C:\Mascota\mascota-virtual.exe");
        assert_eq!(
            format_run_value(plain),
            r#""C:\Mascota\mascota-virtual.exe" --autostart"#
        );
    }

    #[test]
    fn state_classifies_missing_current_and_stale_paths() {
        let current = Path::new(r"C:\Apps\Mascota Virtual\mascota-virtual.exe");
        assert_eq!(state_from_stored(None, current), AutostartState::Disabled);
        let exact = format_run_value(current);
        assert_eq!(
            state_from_stored(Some(&exact), current),
            AutostartState::Enabled
        );
        let stale = format_run_value(Path::new(r"D:\Old\Mascota Virtual\mascota-virtual.exe"));
        assert_eq!(
            state_from_stored(Some(&stale), current),
            AutostartState::StalePath
        );
        let missing_arg = format!("\"{}\"", current.display());
        assert_eq!(
            state_from_stored(Some(&missing_arg), current),
            AutostartState::StalePath
        );
    }

    #[test]
    fn toggle_disables_only_when_enabled() {
        assert_eq!(
            toggle_action(AutostartState::Enabled),
            AutostartAction::Disable
        );
        assert_eq!(
            toggle_action(AutostartState::Disabled),
            AutostartAction::Enable
        );
        assert_eq!(
            toggle_action(AutostartState::StalePath),
            AutostartAction::Enable
        );
    }

    #[test]
    fn registry_round_trip_read_write_delete_on_test_subkey() {
        let guard = TestKeyGuard(TEST_SUBKEY);
        guard.cleanup();
        assert_eq!(read_value(TEST_SUBKEY, TEST_VALUE).unwrap(), None);

        let data = r#""C:\Program Files\Mascota Virtual\mascota-virtual.exe" --autostart"#;
        write_value(TEST_SUBKEY, TEST_VALUE, data).unwrap();
        assert_eq!(
            read_value(TEST_SUBKEY, TEST_VALUE).unwrap().as_deref(),
            Some(data)
        );

        write_value(TEST_SUBKEY, TEST_VALUE, "updated").unwrap();
        assert_eq!(
            read_value(TEST_SUBKEY, TEST_VALUE).unwrap().as_deref(),
            Some("updated")
        );

        delete_value(TEST_SUBKEY, TEST_VALUE).unwrap();
        assert_eq!(read_value(TEST_SUBKEY, TEST_VALUE).unwrap(), None);
        delete_value(TEST_SUBKEY, TEST_VALUE).unwrap();
    }
}
