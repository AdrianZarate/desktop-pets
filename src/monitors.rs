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

/// True when two monitor lists differ in any monitor or work area. Order
/// of the lists is ignored so a re-enumeration with the same layout is cheap.
pub fn monitor_lists_differ(a: &[MonitorInfo], b: &[MonitorInfo]) -> bool {
    if a.len() != b.len() {
        return true;
    }
    fn sort_key(m: &MonitorInfo) -> (i32, i32, i32, i32, i32, i32, i32, i32, bool) {
        (
            m.monitor.left,
            m.monitor.top,
            m.monitor.right,
            m.monitor.bottom,
            m.work.left,
            m.work.top,
            m.work.right,
            m.work.bottom,
            m.primary,
        )
    }
    let mut a_sorted = a.to_vec();
    let mut b_sorted = b.to_vec();
    a_sorted.sort_by_key(sort_key);
    b_sorted.sort_by_key(sort_key);
    a_sorted != b_sorted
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

/// Bottom edge of the work area of the monitor whose horizontal span contains
/// `center_x`. Returns `None` when the point falls in a gap or past the desktop.
pub fn floor_at_x(monitors: &[MonitorInfo], center_x: i32) -> Option<i32> {
    monitors
        .iter()
        .find(|m| center_x >= m.monitor.left && center_x < m.monitor.right)
        .map(|m| m.work.bottom)
}

/// Horizontal span nearest to `center_x` and that monitor's work-area bottom.
/// If `center_x` is already inside a monitor span this is exactly `floor_at_x`;
/// otherwise it clamps to the nearest monitor (gaps and past-desktop releases).
pub fn nearest_floor(monitors: &[MonitorInfo], center_x: i32) -> Option<(i32, i32)> {
    if let Some(floor) = floor_at_x(monitors, center_x) {
        return Some((center_x, floor));
    }
    monitors
        .iter()
        .enumerate()
        .min_by_key(|(index, m)| {
            let distance = if center_x < m.monitor.left {
                m.monitor.left - center_x
            } else {
                center_x - (m.monitor.right - 1)
            };
            (distance, *index)
        })
        .map(|(_, m)| {
            let clamped = center_x.clamp(m.monitor.left, m.monitor.right - 1);
            (clamped, m.work.bottom)
        })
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

    fn monitor(left: i32, right: i32, work_bottom: i32) -> MonitorInfo {
        MonitorInfo {
            monitor: Rect::new(left, 0, right, 1080),
            work: Rect::new(left, 40, right, work_bottom),
            primary: false,
        }
    }

    #[test]
    fn floor_at_x_selects_monitor_by_horizontal_span() {
        let monitors = [monitor(-1920, 0, 1040), monitor(0, 1920, 1000)];
        assert_eq!(floor_at_x(&monitors, -1920), Some(1040));
        assert_eq!(floor_at_x(&monitors, -1), Some(1040));
        assert_eq!(floor_at_x(&monitors, 0), Some(1000));
        assert_eq!(floor_at_x(&monitors, 1919), Some(1000));
        assert_eq!(floor_at_x(&monitors, -1921), None);
        assert_eq!(floor_at_x(&monitors, 1920), None);
    }

    #[test]
    fn floor_at_x_returns_none_in_gap_between_monitors() {
        let monitors = [monitor(0, 1000, 1040), monitor(1100, 2000, 1000)];
        assert_eq!(floor_at_x(&monitors, 999), Some(1040));
        assert_eq!(floor_at_x(&monitors, 1000), None);
        assert_eq!(floor_at_x(&monitors, 1050), None);
        assert_eq!(floor_at_x(&monitors, 1099), None);
        assert_eq!(floor_at_x(&monitors, 1100), Some(1000));
    }

    #[test]
    fn monitor_change_detector_compares_monitors_and_work_areas() {
        let a = monitor(0, 1920, 1040);
        let b = monitor(-1920, 0, 1040);
        assert!(!monitor_lists_differ(&[a, b], &[b, a]), "order is ignored");
        assert!(!monitor_lists_differ(&[a], &[a]));
        assert!(monitor_lists_differ(&[a], &[]));
        assert!(monitor_lists_differ(&[a], &[monitor(0, 1920, 1000)]));
        assert!(monitor_lists_differ(&[a], &[a, b]));
    }

    #[test]
    fn nearest_floor_uses_covering_monitor_and_clamps_outside_spans() {
        let monitors = [monitor(0, 1000, 1000), monitor(1000, 2000, 1080)];
        assert_eq!(nearest_floor(&monitors, 500), Some((500, 1000)));
        assert_eq!(nearest_floor(&monitors, 1500), Some((1500, 1080)));
        assert_eq!(nearest_floor(&monitors, -120), Some((0, 1000)));
        assert_eq!(nearest_floor(&monitors, 2600), Some((1999, 1080)));

        let gap = [monitor(0, 1000, 1000), monitor(1100, 2000, 1080)];
        assert_eq!(nearest_floor(&gap, 1020), Some((999, 1000)));
        assert_eq!(nearest_floor(&gap, 1050), Some((1100, 1080)));
    }
}
