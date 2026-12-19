use std::mem::size_of;

use windows::Win32::Foundation::{BOOL, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub const fn width(&self) -> i32 {
        self.right - self.left
    }

    pub const fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitorInfo {
    pub monitor: Rect,
    pub work: Rect,
    pub primary: bool,
}

pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    let mut monitors: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None::<&HDC>,
            None,
            Some(enum_monitor),
            LPARAM(&mut monitors as *mut Vec<MonitorInfo> as isize),
        );
    }
    monitors.sort_by_key(|m| (!m.primary, m.monitor.left, m.monitor.top));
    monitors
}

unsafe extern "system" fn enum_monitor(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let monitors = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hmonitor, &mut info).0 != 0 {
        monitors.push(MonitorInfo {
            monitor: rect_from_win32(info.rcMonitor),
            work: rect_from_win32(info.rcWork),
            primary: (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
        });
    }
    TRUE
}

fn rect_from_win32(rect: RECT) -> Rect {
    Rect::new(rect.left, rect.top, rect.right, rect.bottom)
}

/// Top-left window position for a pet resting on the bottom edge of `work`,
/// with `t` (clamped to 0..=1) choosing the horizontal position.
pub fn spawn_position(work: Rect, pet_w: i32, pet_h: i32, t: f64) -> (i32, i32) {
    let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
    let span = work.width() - pet_w;
    let x = if span > 0 {
        work.left + (span as f64 * t).round() as i32
    } else {
        work.left
    };
    let y = work.top + (work.height() - pet_h).max(0);
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_dimensions() {
        let r = Rect::new(-1920, 0, 0, 1040);
        assert_eq!(r.width(), 1920);
        assert_eq!(r.height(), 1040);
    }

    #[test]
    fn spawns_on_bottom_edge_of_work_area() {
        let work = Rect::new(0, 0, 1920, 1040);
        assert_eq!(spawn_position(work, 48, 48, 0.0), (0, 992));
        assert_eq!(spawn_position(work, 48, 48, 0.5), (936, 992));
        assert_eq!(spawn_position(work, 48, 48, 1.0), (1872, 992));
    }

    #[test]
    fn spawn_fraction_is_clamped() {
        let work = Rect::new(0, 0, 1920, 1040);
        assert_eq!(spawn_position(work, 48, 48, -1.0), (0, 992));
        assert_eq!(spawn_position(work, 48, 48, 2.0), (1872, 992));
    }

    #[test]
    fn spawns_on_secondary_monitor_with_negative_origin() {
        let work = Rect::new(-1920, 0, 0, 1040);
        assert_eq!(spawn_position(work, 48, 48, 0.0), (-1920, 992));
        assert_eq!(spawn_position(work, 48, 48, 0.5), (-984, 992));
        assert_eq!(spawn_position(work, 48, 48, 1.0), (-48, 992));
    }
}
