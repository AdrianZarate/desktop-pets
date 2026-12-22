//! Mouse cursors for pet windows using the cursors Windows already ships:
//! the pointing index while hovering and the four-arrow move cursor while
//! pressing/dragging.

use std::ffi::c_void;
use std::sync::OnceLock;

use windows::Win32::UI::WindowsAndMessaging::{
    LoadCursorW, SetCursor, HCURSOR, IDC_HAND, IDC_SIZEALL,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetCursor {
    Hand,
    SizeAll,
}

/// Which cursor a pet window should show: while pressed/dragging the move
/// cursor always wins (even if the mouse left the sprite while captured);
/// otherwise hovering shows the pointing hand and anything else leaves the
/// system cursor alone.
pub fn cursor_for(hovering: bool, pressed: bool) -> Option<PetCursor> {
    if pressed {
        Some(PetCursor::SizeAll)
    } else if hovering {
        Some(PetCursor::Hand)
    } else {
        None
    }
}

struct Handles {
    hand: usize,
    size_all: usize,
}

static HANDLES: OnceLock<Handles> = OnceLock::new();

/// `(hand, size_all)` system cursor handles, cached after the first call. A
/// failed load yields 0 so the caller leaves the system cursor untouched.
pub fn cursor_handles() -> (usize, usize) {
    let handles = HANDLES.get_or_init(|| unsafe {
        let load = |id| {
            LoadCursorW(None, id)
                .map(|cursor| cursor.0 as usize)
                .unwrap_or(0)
        };
        Handles {
            hand: load(IDC_HAND),
            size_all: load(IDC_SIZEALL),
        }
    });
    (handles.hand, handles.size_all)
}

/// Applies the pet cursor to the current thread's cursor. Returns `false`
/// when no pet cursor applies or the system cursor could not be loaded.
pub fn apply_cursor(hovering: bool, pressed: bool) -> bool {
    let Some(kind) = cursor_for(hovering, pressed) else {
        return false;
    };
    let (hand, size_all) = cursor_handles();
    let handle = match kind {
        PetCursor::Hand => hand,
        PetCursor::SizeAll => size_all,
    };
    if handle == 0 {
        return false;
    }
    unsafe {
        SetCursor(HCURSOR(handle as *mut c_void));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{GetCursor, LoadCursorW, IDC_HAND, IDC_SIZEALL};

    #[test]
    fn cursor_selection_uses_hand_on_hover_and_size_all_while_dragging() {
        assert_eq!(
            cursor_for(true, false),
            Some(PetCursor::Hand),
            "hovering a pet shows the system pointing hand"
        );
        assert_eq!(
            cursor_for(true, true),
            Some(PetCursor::SizeAll),
            "pressing the pet shows the system move cursor"
        );
        assert_eq!(
            cursor_for(false, true),
            Some(PetCursor::SizeAll),
            "dragging stays on the move cursor even outside the hover area"
        );
        assert_eq!(
            cursor_for(true, false),
            Some(PetCursor::Hand),
            "releasing returns to the pointing hand"
        );
        assert_eq!(
            cursor_for(false, false),
            None,
            "outside a pet no pet cursor applies"
        );
    }

    #[test]
    fn pet_cursors_are_the_windows_system_cursors() {
        let (hand, size_all) = cursor_handles();
        assert_ne!(hand, 0, "IDC_HAND handle exists");
        assert_ne!(size_all, 0, "IDC_SIZEALL handle exists");
        assert_ne!(hand, size_all, "hand and move cursors are different");
        let system_hand = unsafe { LoadCursorW(None, IDC_HAND) }
            .expect("system IDC_HAND cursor")
            .0 as usize;
        let system_size_all = unsafe { LoadCursorW(None, IDC_SIZEALL) }
            .expect("system IDC_SIZEALL cursor")
            .0 as usize;
        assert_eq!(hand, system_hand, "hover uses the system IDC_HAND cursor");
        assert_eq!(
            size_all, system_size_all,
            "drag uses the system IDC_SIZEALL cursor"
        );

        assert!(apply_cursor(true, false));
        assert_eq!(unsafe { GetCursor() }.0 as usize, system_hand);
        assert!(apply_cursor(true, true));
        assert_eq!(unsafe { GetCursor() }.0 as usize, system_size_all);
        assert!(apply_cursor(true, false));
        assert_eq!(unsafe { GetCursor() }.0 as usize, system_hand);
        assert!(!apply_cursor(false, false), "no pet cursor outside a pet");
        assert_eq!(
            unsafe { GetCursor() }.0 as usize,
            system_hand,
            "outside a pet the current cursor is left alone"
        );
    }
}
