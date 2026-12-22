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

/// Work area of the monitor whose horizontal span contains `center_x`, the
/// same monitor `floor_at_x` selects. Returns `None` in a gap or past the
/// desktop.
pub fn work_area_at_x(monitors: &[MonitorInfo], center_x: i32) -> Option<Rect> {
    monitors
        .iter()
        .find(|m| center_x >= m.monitor.left && center_x < m.monitor.right)
        .map(|m| m.work)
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

/// Clamps a pet box `(x, y, pet_w, pet_h)` into the work area of the monitor
/// nearest to its center (fully containing it when possible, otherwise
/// clamping to the nearest work edge). Returns `None` when there are no
/// monitors.
pub fn clamp_to_work_area(
    monitors: &[MonitorInfo],
    x: i32,
    y: i32,
    pet_w: i32,
    pet_h: i32,
) -> Option<(i32, i32)> {
    if monitors.is_empty() {
        return None;
    }
    let center_x = x + pet_w / 2;
    let center_y = y + pet_h / 2;
    let mut best: Option<((i64, i64), (i32, i32))> = None;
    for monitor in monitors {
        let work = monitor.work;
        let dx = if center_x < work.left {
            (work.left - center_x) as i64
        } else if center_x >= work.right {
            (center_x - (work.right - 1)) as i64
        } else {
            0
        };
        let dy = if center_y < work.top {
            (work.top - center_y) as i64
        } else if center_y >= work.bottom {
            (center_y - (work.bottom - 1)) as i64
        } else {
            0
        };
        let max_x = (work.right - pet_w).max(work.left);
        let max_y = (work.bottom - pet_h).max(work.top);
        let clamped = (x.clamp(work.left, max_x), y.clamp(work.top, max_y));
        let key = (dx, dy);
        let replace = match best {
            None => true,
            Some((previous, _)) => {
                previous.0 * previous.0 + previous.1 * previous.1 > key.0 * key.0 + key.1 * key.1
            }
        };
        if replace {
            best = Some((key, clamped));
        }
    }
    best.map(|(_, position)| position)
}

/// Contiguous horizontal desktop span (union of touching or overlapping
/// monitor spans) that contains `x`, if any.
pub fn desktop_span_at_x(monitors: &[MonitorInfo], x: i32) -> Option<(i32, i32)> {
    let mut span = monitors
        .iter()
        .find(|m| x >= m.monitor.left && x < m.monitor.right)
        .map(|m| (m.monitor.left, m.monitor.right))?;
    loop {
        let mut changed = false;
        for monitor in monitors {
            if monitor.monitor.left <= span.1 && monitor.monitor.right >= span.0 {
                if monitor.monitor.left < span.0 {
                    span.0 = monitor.monitor.left;
                    changed = true;
                }
                if monitor.monitor.right > span.1 {
                    span.1 = monitor.monitor.right;
                    changed = true;
                }
            }
        }
        if !changed {
            return Some(span);
        }
    }
}

/// Number of horizontal pixels of `[left, right)` not covered by any monitor
/// span, so gaps and the outer desktop edges count as uncovered.
pub fn desktop_uncovered_width(monitors: &[MonitorInfo], left: i32, right: i32) -> i64 {
    if right <= left {
        return 0;
    }
    let mut clips: Vec<(i32, i32)> = monitors
        .iter()
        .filter_map(|monitor| {
            let clip_left = left.max(monitor.monitor.left);
            let clip_right = right.min(monitor.monitor.right);
            (clip_left < clip_right).then_some((clip_left, clip_right))
        })
        .collect();
    clips.sort_unstable_by_key(|&(clip_left, clip_right)| (clip_left, clip_right));
    let mut covered: i64 = 0;
    let mut current: Option<(i32, i32)> = None;
    for (clip_left, clip_right) in clips {
        match current {
            None => current = Some((clip_left, clip_right)),
            Some((covered_left, covered_right)) if clip_left <= covered_right => {
                current = Some((covered_left, covered_right.max(clip_right)));
            }
            Some((covered_left, covered_right)) => {
                covered += covered_right as i64 - covered_left as i64;
                current = Some((clip_left, clip_right));
            }
        }
    }
    if let Some((covered_left, covered_right)) = current {
        covered += covered_right as i64 - covered_left as i64;
    }
    right as i64 - left as i64 - covered
}

/// Clamps a rendered frame's horizontal origin so the frame box
/// `[x, x + frame_w)` stays inside the contiguous desktop span containing
/// `pet_center_x`. Returns `x` unchanged when there are no monitors, and the
/// left edge of the span when the frame is wider than the whole span.
pub fn clamp_frame_x(
    monitors: &[MonitorInfo],
    pet_center_x: i32,
    frame_x: i32,
    frame_w: i32,
) -> i32 {
    let Some((left, right)) = desktop_span_at_x(monitors, pet_center_x) else {
        return frame_x;
    };
    if frame_w <= 0 {
        return frame_x.clamp(left, right);
    }
    if frame_w as i64 >= right as i64 - left as i64 {
        return left;
    }
    frame_x.clamp(left, right - frame_w)
}

/// True when the pet box is fully inside some monitor's work area.
pub fn is_inside_work_area(
    monitors: &[MonitorInfo],
    x: i32,
    y: i32,
    pet_w: i32,
    pet_h: i32,
) -> bool {
    monitors.iter().any(|monitor| {
        let work = monitor.work;
        x >= work.left && y >= work.top && x + pet_w <= work.right && y + pet_h <= work.bottom
    })
}

/// Position for a stationary duck: a saved position still on a monitor work
/// area is restored exactly; otherwise it falls back to the bottom-right
/// corner of the primary work area. Duplicate positions are offset so several
/// ducks never overlap exactly.
pub fn restore_duck_position(
    monitors: &[MonitorInfo],
    saved: Option<(i32, i32)>,
    pet_w: i32,
    pet_h: i32,
    occupied: &[(i32, i32)],
) -> Option<(i32, i32)> {
    if monitors.is_empty() {
        return None;
    }
    let base = match saved {
        Some((x, y)) if is_inside_work_area(monitors, x, y, pet_w, pet_h) => (x, y),
        _ => {
            let primary = monitors.iter().find(|m| m.primary).unwrap_or(&monitors[0]);
            let max_x = (primary.work.right - pet_w).max(primary.work.left);
            let max_y = (primary.work.bottom - pet_h).max(primary.work.top);
            (max_x, max_y)
        }
    };
    if !occupied.contains(&base) {
        return Some(base);
    }
    let step_x = (pet_w / 2).max(16);
    let step_y = (pet_h / 2).max(16);
    let mut candidate = base;
    for attempt in 1..=64i32 {
        let dx = step_x * attempt;
        let dy = step_y * ((attempt - 1) / 4);
        candidate =
            clamp_to_work_area(monitors, base.0 - dx, base.1 - dy, pet_w, pet_h).unwrap_or(base);
        if !occupied.contains(&candidate) {
            break;
        }
    }
    Some(candidate)
}

/// Position for a stationary Arbolito: a saved position is clamped to the
/// nearest monitor and grounded on that monitor's floor; without a saved
/// position it falls back to the same bottom-right primary placement as a
/// duck. Duplicate positions are offset horizontally on the floor so several
/// trees never overlap exactly and stay grounded.
pub fn restore_arbolito_position(
    monitors: &[MonitorInfo],
    saved: Option<(i32, i32)>,
    pet_w: i32,
    pet_h: i32,
    occupied: &[(i32, i32)],
) -> Option<(i32, i32)> {
    if monitors.is_empty() {
        return None;
    }
    let base = match saved {
        Some((x, _y)) => {
            let (clamped_x, floor) = crate::pet::resolve_floor(monitors, x, pet_w)?;
            (clamped_x, floor - pet_h)
        }
        None => {
            let primary = monitors.iter().find(|m| m.primary).unwrap_or(&monitors[0]);
            let max_x = (primary.work.right - pet_w).max(primary.work.left);
            let max_y = (primary.work.bottom - pet_h).max(primary.work.top);
            (max_x, max_y)
        }
    };
    if !occupied.contains(&base) {
        return Some(base);
    }
    let step_x = (pet_w / 2).max(16);
    let max_span = monitors
        .iter()
        .map(|monitor| monitor.work.width())
        .max()
        .unwrap_or(0);
    let reach = ((max_span + step_x - 1) / step_x).max(1) as i32 + 1;
    let mut candidate = base;
    for attempt in 1..=reach * 2 {
        let distance = step_x * ((attempt + 1) / 2);
        let direction = if attempt % 2 == 1 { -1 } else { 1 };
        let (clamped_x, floor) =
            crate::pet::resolve_floor(monitors, base.0 + direction * distance, pet_w)?;
        candidate = (clamped_x, floor - pet_h);
        if !occupied.contains(&candidate) {
            return Some(candidate);
        }
    }
    Some(candidate)
}

/// Whether a stationary duck whose box is `[x, x + w)` faces left so it looks
/// toward the centre of the work area of the monitor it sits on. A centre in
/// the right half faces left; a centre in the left half faces right. A centre
/// exactly on the monitor's horizontal middle counts as the right half (faces
/// left), keeping the rule stable. The monitor is the one whose work area
/// contains the box centre horizontally, or the nearest work area when the
/// centre falls in a gap or past the desktop.
pub fn faces_left_toward_centre(monitors: &[MonitorInfo], x: i32, w: i32) -> bool {
    if monitors.is_empty() {
        return false;
    }
    let center_x = x + w / 2;
    let monitor = monitors
        .iter()
        .find(|m| center_x >= m.work.left && center_x < m.work.right)
        .or_else(|| {
            monitors.iter().min_by_key(|m| {
                if center_x < m.work.left {
                    m.work.left - center_x
                } else {
                    center_x - (m.work.right - 1)
                }
            })
        })
        .expect("monitors is not empty");
    let twice_center = 2 * center_x as i64;
    let twice_middle = monitor.work.left as i64 + monitor.work.right as i64;
    twice_center >= twice_middle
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

    #[test]
    fn spawn_position_keeps_full_box_inside_work_area_for_all_widths() {
        let works = [Rect::new(0, 0, 1920, 1040), Rect::new(-1280, 0, 0, 1024)];
        for work in works {
            for pet_w in [48, 96, 128] {
                for t in [-1.0, 0.0, 0.25, 0.5, 0.75, 1.0, 2.0] {
                    let (x, y) = spawn_position(work, pet_w, pet_w, t);
                    assert!(
                        x >= work.left && x + pet_w <= work.right,
                        "spawn x={x} width={pet_w} outside work {work:?} at t={t}"
                    );
                    assert!(y >= work.top && y + pet_w <= work.bottom);
                }
            }
        }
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
    fn full_monitor(left: i32, top: i32, right: i32, bottom: i32, primary: bool) -> MonitorInfo {
        MonitorInfo {
            monitor: Rect::new(left, top, right, bottom),
            work: Rect::new(left, top, right, bottom),
            primary,
        }
    }

    #[test]
    fn clamp_to_work_area_keeps_inside_and_clamps_outside_monitors() {
        let monitors = [
            full_monitor(0, 0, 1920, 1040, true),
            full_monitor(1920, 0, 3200, 1000, false),
        ];
        assert_eq!(
            clamp_to_work_area(&monitors, 300, 400, 128, 128),
            Some((300, 400))
        );
        assert_eq!(
            clamp_to_work_area(&monitors, -500, 400, 128, 128),
            Some((0, 400))
        );
        assert_eq!(
            clamp_to_work_area(&monitors, 1850, 1000, 128, 128),
            Some((1792, 912))
        );
        assert_eq!(clamp_to_work_area(&[], 0, 0, 128, 128), None);
    }

    #[test]
    fn restore_duck_keeps_onscreen_position_and_offsets_duplicate_fallbacks() {
        let monitors = [
            full_monitor(0, 0, 1920, 1040, true),
            full_monitor(-1280, 0, 0, 1024, false),
        ];
        let pet = 128;
        assert_eq!(
            restore_duck_position(&monitors, Some((300, 400)), pet, pet, &[]),
            Some((300, 400))
        );
        assert_eq!(
            restore_duck_position(&monitors, Some((-900, 200)), pet, pet, &[]),
            Some((-900, 200)),
            "a saved position on a secondary monitor stays there"
        );
        let first = restore_duck_position(&monitors, None, pet, pet, &[]).unwrap();
        assert_eq!(
            first,
            (1920 - pet, 1040 - pet),
            "bottom-right of primary work area"
        );
        let second = restore_duck_position(&monitors, None, pet, pet, &[first]).unwrap();
        assert_ne!(second, first, "several ducks must not overlap exactly");
        assert!(is_inside_work_area(
            &[monitors[0]],
            second.0,
            second.1,
            pet,
            pet
        ));
    }

    #[test]
    fn restore_duck_falls_back_to_primary_bottom_right_when_saved_spot_is_offscreen() {
        let monitors = [
            full_monitor(0, 0, 1920, 1040, true),
            full_monitor(1920, 0, 3200, 1000, false),
        ];
        let pet = 128;
        let fallback = restore_duck_position(&monitors, None, pet, pet, &[]).unwrap();
        for offscreen in [(5000, 5000), (-500, 200), (1900, 1000)] {
            assert_eq!(
                restore_duck_position(&monitors, Some(offscreen), pet, pet, &[]),
                Some(fallback),
                "saved position {offscreen:?} is outside every work area"
            );
        }
    }

    #[test]
    fn clamp_frame_x_keeps_wide_frames_inside_the_contiguous_desktop_span() {
        let monitors = [
            full_monitor(-500, 0, 500, 1040, false),
            full_monitor(500, 0, 1500, 1040, true),
        ];
        assert_eq!(
            clamp_frame_x(&monitors, 1000, 1400, 224),
            1276,
            "frame crossing the right desktop edge shifts fully inside"
        );
        assert_eq!(
            clamp_frame_x(&monitors, -400, -700, 464),
            -500,
            "frame crossing the left edge of a negative-origin monitor shifts inside"
        );
        assert_eq!(
            clamp_frame_x(&monitors, 300, 300, 128),
            300,
            "frame already inside stays untouched"
        );
        let single = [full_monitor(0, 0, 1000, 1040, true)];
        assert_eq!(
            clamp_frame_x(&single, 900, 900, 464),
            536,
            "wide GomuPistol frame stays inside a single monitor"
        );
        assert_eq!(
            clamp_frame_x(&single, 900, 900, 1200),
            0,
            "frame wider than the span aligns to its left edge"
        );
        assert_eq!(clamp_frame_x(&[], 0, 123, 464), 123);
    }

    #[test]
    fn restore_duck_offsets_identical_saved_positions() {
        let monitors = [full_monitor(0, 0, 1920, 1040, true)];
        let pet = 128;
        let first = restore_duck_position(&monitors, Some((400, 400)), pet, pet, &[]).unwrap();
        let second =
            restore_duck_position(&monitors, Some((400, 400)), pet, pet, &[first]).unwrap();
        assert_eq!(first, (400, 400));
        assert_ne!(second, first);
        assert!(is_inside_work_area(&monitors, second.0, second.1, pet, pet));
    }

    #[test]
    fn restore_arbolito_keeps_saved_spot_grounded_on_its_monitor_floor() {
        let monitors = [
            full_monitor(0, 0, 1920, 1040, true),
            full_monitor(-1280, 0, 0, 1024, false),
        ];
        let pet = 128;
        assert_eq!(
            restore_arbolito_position(&monitors, Some((300, 400)), pet, pet, &[]),
            Some((300, 912)),
            "a saved spot is grounded on the floor of its monitor"
        );
        assert_eq!(
            restore_arbolito_position(&monitors, Some((-900, 200)), pet, pet, &[]),
            Some((-900, 896)),
            "a saved spot on a secondary monitor stays grounded there"
        );
    }

    #[test]
    fn restore_arbolito_clamps_saved_spot_when_saved_monitor_is_gone() {
        let monitors = [full_monitor(0, 0, 1920, 1040, true)];
        let pet = 128;
        assert_eq!(
            restore_arbolito_position(&monitors, Some((5000, 5000)), pet, pet, &[]),
            Some((1792, 912)),
            "a spot past the right edge clamps inside the nearest monitor floor"
        );
        assert_eq!(
            restore_arbolito_position(&monitors, Some((-500, 200)), pet, pet, &[]),
            Some((0, 912)),
            "a spot past the left edge clamps inside the nearest monitor floor"
        );
    }

    #[test]
    fn restore_arbolito_falls_back_to_default_placement_and_offsets_duplicates() {
        let monitors = [
            full_monitor(0, 0, 1920, 1040, true),
            full_monitor(-1280, 0, 0, 1024, false),
        ];
        let pet = 128;
        let fallback = restore_arbolito_position(&monitors, None, pet, pet, &[]).unwrap();
        assert_eq!(fallback, (1920 - pet, 1040 - pet));
        assert_eq!(
            fallback,
            restore_duck_position(&monitors, None, pet, pet, &[]).unwrap(),
            "Arbolito shares the default bottom-right primary placement"
        );
        let duplicate =
            restore_arbolito_position(&monitors, Some((1792, 400)), pet, pet, &[fallback]).unwrap();
        assert_ne!(duplicate, fallback, "several trees must not overlap exactly");
        assert!(is_inside_work_area(&monitors, duplicate.0, duplicate.1, pet, pet));
        assert_eq!(duplicate.1 + pet, 1040, "offset duplicate stays grounded");
        assert_eq!(restore_arbolito_position(&[], None, pet, pet, &[]), None);
    }

    #[test]
    fn restore_arbolito_offsets_duplicates_at_clamped_left_edge() {
        let monitors = [full_monitor(0, 0, 1920, 1040, true)];
        let pet = 128;
        let first =
            restore_arbolito_position(&monitors, Some((-900, 200)), pet, pet, &[]).unwrap();
        assert_eq!(first, (0, 912));
        let second =
            restore_arbolito_position(&monitors, Some((-900, 200)), pet, pet, &[first]).unwrap();
        assert_ne!(second, first, "clamped left-edge duplicates must not overlap");
        assert!(is_inside_work_area(&monitors, second.0, second.1, pet, pet));
        assert_eq!(second.1 + pet, 1040, "offset duplicate stays grounded");

        let occupied = [(0, 912), (64, 912)];
        let restored =
            restore_arbolito_position(&monitors, Some((-500, 200)), pet, pet, &occupied).unwrap();
        assert!(
            !occupied.contains(&restored),
            "must never return an occupied spot when a free one exists: {restored:?}"
        );
        assert!(is_inside_work_area(&monitors, restored.0, restored.1, pet, pet));
        assert_eq!(restored.1 + pet, 1040, "restored duplicate stays grounded");
    }

    #[test]
    fn faces_left_toward_centre_picks_the_half_of_the_monitor_it_sits_on() {
        let monitors = [full_monitor(0, 0, 1920, 1040, true)];
        let pet = 128;
        // Box centre = x + 64; monitor middle is 960.
        assert!(!faces_left_toward_centre(&monitors, 0, pet));
        assert!(!faces_left_toward_centre(&monitors, 831, pet));
        assert!(
            faces_left_toward_centre(&monitors, 897, pet),
            "centre 961 is past the middle: faces left"
        );
        assert!(faces_left_toward_centre(&monitors, 1792, pet));
        assert!(
            faces_left_toward_centre(&monitors, 896, pet),
            "exact middle is stable and counts as the right half: faces left"
        );
        assert!(!faces_left_toward_centre(&[], 0, pet));
    }

    #[test]
    fn faces_left_toward_centre_uses_work_area_and_secondary_monitor_origin() {
        let monitors = [
            full_monitor(0, 0, 1920, 1040, true),
            full_monitor(-1280, 0, 0, 1024, false),
        ];
        let pet = 128;
        // Secondary work area [-1280, 0): middle -640.
        assert!(!faces_left_toward_centre(&monitors, -1280, pet));
        assert!(!faces_left_toward_centre(&monitors, -768, pet));
        assert!(faces_left_toward_centre(&monitors, -704, pet));
        assert!(faces_left_toward_centre(&monitors, -640, pet));
        assert!(faces_left_toward_centre(&monitors, -128, pet));
        // Primary monitor still uses its own span.
        assert!(!faces_left_toward_centre(&monitors, 100, pet));
        assert!(faces_left_toward_centre(&monitors, 1700, pet));

        // The work area, not the raw monitor bounds, defines the middle.
        let inset = [MonitorInfo {
            monitor: Rect::new(0, 0, 1920, 1080),
            work: Rect::new(100, 40, 1700, 1040),
            primary: true,
        }];
        // Work middle = (100 + 1700) / 2 = 900.
        assert!(!faces_left_toward_centre(&inset, 835, pet));
        assert!(faces_left_toward_centre(&inset, 836, pet));
    }
}
