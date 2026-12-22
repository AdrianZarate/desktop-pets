use crate::behavior::{Behavior, BehaviorState, SHAMBLES_VANISH_FRAME};
use crate::monitors::{self, MonitorInfo, Rect};
use crate::sprite::Species;

pub const ANIMATION_INTERVAL_TICKS: u32 = 8;
pub const BLINK_INTERVAL_TICKS: u32 = 90;
pub const BLINK_DURATION_TICKS: u32 = 8;
pub const SLEEP_ANIMATION_INTERVAL_TICKS: u32 = 24;
pub const WALK_SPEED_PX_PER_TICK: i32 = 2;
/// Leclerc's F1 car is 2.5x faster than walking while driving rightwards.
pub const DRIVE_SPEED_PX_PER_TICK: i32 = 5;
/// Ticks after entering Shambles at which Law relocates to the new spot: the
/// middle of the vanish frame, so ticks before, on, and after the relocation
/// all draw the same fully invisible frame.
pub const SHAMBLES_REAPPEAR_TICK: u32 =
    SHAMBLES_VANISH_FRAME as u32 * ANIMATION_INTERVAL_TICKS + ANIMATION_INTERVAL_TICKS / 2;
pub const GRAVITY_ACCEL: i32 = 2;
pub const TERMINAL_VELOCITY: i32 = 30;
/// Cursor movement below this many pixels while holding a pet counts as a
/// click without drag (duck squash reaction).
pub const CLICK_DRAG_THRESHOLD_PX: i32 = 3;
/// Spiderman climbs the wall at this vertical speed (pixels per tick).
pub const SPIDERMAN_CLIMB_SPEED_PX_PER_TICK: i32 = 12;
/// Brief pause Spiderman holds at the top of the wall.
pub const SPIDERMAN_CLIMB_PAUSE_TICKS: u32 = 15;
/// Duration of Spiderman's web swing arc.
pub const SPIDERMAN_SWING_TICKS: u32 = 72;
/// Shortest and longest horizontal swing distance chosen by Spiderman.
pub const SPIDERMAN_SWING_MIN_DISTANCE_PX: i32 = 120;
pub const SPIDERMAN_SWING_MAX_DISTANCE_PX: i32 = 280;
/// Durations of Spiderman's upside-down hang: zip up to the top on the
/// upright web line, descend upside down, sway and climb back to the top.
pub const SPIDERMAN_HANG_ZIP_TICKS: u32 = 48;
pub const SPIDERMAN_HANG_DESCEND_TICKS: u32 = 32;
pub const SPIDERMAN_HANG_HOLD_TICKS: u32 = 40;
pub const SPIDERMAN_HANG_CLIMB_TICKS: u32 = 32;
/// Web anchor sits this far below the top edge of the work area.
pub const SPIDERMAN_WEB_ANCHOR_MARGIN_PX: i32 = 4;
/// Pet box top while hanging upside down, relative to the work-area top.
pub const SPIDERMAN_HANG_TOP_OFFSET_PX: i32 = 32;

/// Screen-space box of the runtime web frame for Spiderman's WebSwing and
/// HangUpsideDown moves: the pet window is enlarged to this box so it contains
/// both the pet and the full web line up to `anchor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebFrame {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub anchor: (i32, i32),
}

/// Scripted phases of Spiderman's movement gestures, driven by the pet from
/// the gesture timer and the state clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpiderMove {
    ClimbApproach {
        target_x: i32,
        edge_left: bool,
        rest_y: i32,
        top_y: i32,
    },
    ClimbUp {
        edge_left: bool,
        top_y: i32,
        rest_y: i32,
    },
    ClimbPause {
        edge_left: bool,
        top_y: i32,
        rest_y: i32,
        ticks_left: u32,
    },
    ClimbDown {
        edge_left: bool,
        top_y: i32,
        rest_y: i32,
    },
    Swing {
        start_x: i32,
        target_x: i32,
        rest_y: i32,
        arc_height: i32,
        total_ticks: u32,
    },
    Hang {
        rest_y: i32,
        top_y: i32,
        hang_y: i32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalkStep {
    pub x: i32,
    pub y: i32,
    pub facing_left: bool,
    pub turned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FallStep {
    pub x: i32,
    pub y: i32,
    pub vy: i32,
    pub landed: bool,
}

/// Advances one falling tick toward the work-area bottom `floor_y`.
/// Velocity accelerates up to `TERMINAL_VELOCITY`; landing clamps exactly to
/// `floor_y - pet_h` so a fall never overshoots the floor.
pub fn step_fall(x: i32, y: i32, vy: i32, pet_h: i32, floor_y: i32) -> FallStep {
    let resting_y = floor_y - pet_h;
    if y >= resting_y {
        return FallStep {
            x,
            y: resting_y,
            vy: 0,
            landed: true,
        };
    }
    let next_vy = (vy.max(0) + GRAVITY_ACCEL).min(TERMINAL_VELOCITY);
    let next_y = y + next_vy;
    if next_y >= resting_y {
        FallStep {
            x,
            y: resting_y,
            vy: 0,
            landed: true,
        }
    } else {
        FallStep {
            x,
            y: next_y,
            vy: next_vy,
            landed: false,
        }
    }
}

/// Offset from the cursor to the pet's top-left at grab time.
pub fn drag_offset(pet_x: i32, pet_y: i32, cursor_x: i32, cursor_y: i32) -> (i32, i32) {
    (pet_x - cursor_x, pet_y - cursor_y)
}

/// Pet top-left while dragged, keeping the initial grab offset.
pub fn dragged_position(cursor_x: i32, cursor_y: i32, offset: (i32, i32)) -> (i32, i32) {
    (cursor_x + offset.0, cursor_y + offset.1)
}

/// Floor under the pet's horizontal center, clamping the full pet box into
/// the contiguous desktop span nearest the center when it lies in a gap or
/// past an outer edge. Returns the clamped pet-left and that monitor's
/// work-area bottom.
pub fn resolve_floor(monitors: &[MonitorInfo], x: i32, pet_w: i32) -> Option<(i32, i32)> {
    let center_x = x + pet_w / 2;
    let (nearest_center, floor) = monitors::nearest_floor(monitors, center_x)?;
    let (left, right) = monitors::desktop_span_at_x(monitors, nearest_center)?;
    let max_x = right - pet_w;
    let clamped_x = if max_x < left {
        left
    } else {
        x.clamp(left, max_x)
    };
    Some((clamped_x, floor))
}

/// Result of reconciling a pet with a changed monitor layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitorAdjustment {
    pub x: i32,
    pub y: i32,
    pub falling: bool,
    pub changed: bool,
}

/// Pure reconciliation of a pet against a new monitor layout.
/// Dragged pets are left untouched until released.
pub fn adjust_for_monitors(
    old_monitors: &[MonitorInfo],
    new_monitors: &[MonitorInfo],
    x: i32,
    y: i32,
    pet_w: i32,
    pet_h: i32,
    dragged: bool,
) -> MonitorAdjustment {
    let unchanged = MonitorAdjustment {
        x,
        y,
        falling: false,
        changed: false,
    };
    if dragged
        || new_monitors.is_empty()
        || !monitors::monitor_lists_differ(old_monitors, new_monitors)
    {
        return unchanged;
    }
    let Some((clamped_x, floor)) = resolve_floor(new_monitors, x, pet_w) else {
        return unchanged;
    };
    let resting_y = floor - pet_h;
    let feet = y + pet_h;
    if feet > floor {
        MonitorAdjustment {
            x: clamped_x,
            y: resting_y,
            falling: false,
            changed: true,
        }
    } else if feet < floor {
        MonitorAdjustment {
            x: clamped_x,
            y,
            falling: true,
            changed: true,
        }
    } else {
        MonitorAdjustment {
            x: clamped_x,
            y,
            falling: false,
            changed: clamped_x != x,
        }
    }
}

/// Advances one walking tick. The pet faces the direction of travel, turns
/// around at gaps or desktop edges, and snaps up onto a higher floor. Walking
/// off a ledge onto a lower floor keeps the current y; the Pet then enters
/// Falling instead of snapping down instantaneously.
pub fn step_walk(
    monitors: &[MonitorInfo],
    x: i32,
    y: i32,
    facing_left: bool,
    pet_w: i32,
    pet_h: i32,
) -> WalkStep {
    step_move(
        monitors,
        x,
        y,
        facing_left,
        pet_w,
        pet_h,
        WALK_SPEED_PX_PER_TICK,
    )
}

/// Advances one horizontal movement tick at `speed` pixels. Keeps the walk
/// contract (turn at gaps/desktop edges, snap up onto higher floors).
pub fn step_move(
    monitors: &[MonitorInfo],
    x: i32,
    y: i32,
    facing_left: bool,
    pet_w: i32,
    pet_h: i32,
    speed: i32,
) -> WalkStep {
    step_move_with_frame(monitors, x, y, facing_left, (pet_w, pet_h), speed, pet_w)
}

/// Advances one movement tick ensuring the whole rendered frame box (base
/// canvas plus any forward extension of a wide frame) stays covered by the
/// contiguous desktop span. A step that would leave the desktop or enter a
/// gap turns the pet around; moving inward from a legacy partially-outside
/// position is still allowed.
fn step_move_with_frame(
    monitors: &[MonitorInfo],
    x: i32,
    y: i32,
    facing_left: bool,
    size: (i32, i32),
    speed: i32,
    frame_w: i32,
) -> WalkStep {
    let (pet_w, pet_h) = size;
    let direction = if facing_left { -1 } else { 1 };
    let speed = speed.max(1);
    let proposed_x = x + direction * speed;
    let box_w = frame_w.max(pet_w);
    let box_left = |pet_x: i32| {
        if facing_left && box_w > pet_w {
            pet_x + pet_w - box_w
        } else {
            pet_x
        }
    };
    let current_left = box_left(x);
    let proposed_left = box_left(proposed_x);
    let current_uncovered =
        monitors::desktop_uncovered_width(monitors, current_left, current_left + box_w);
    let proposed_uncovered =
        monitors::desktop_uncovered_width(monitors, proposed_left, proposed_left + box_w);
    let center_x = proposed_x + pet_w / 2;
    let floor = monitors::floor_at_x(monitors, center_x);
    let accepted =
        floor.is_some() && (proposed_uncovered == 0 || proposed_uncovered < current_uncovered);
    match (accepted, floor) {
        (true, Some(floor)) => {
            let resting_y = floor - pet_h;
            WalkStep {
                x: proposed_x,
                y: if resting_y < y { resting_y } else { y },
                facing_left,
                turned: false,
            }
        }
        _ => WalkStep {
            x,
            y,
            facing_left: !facing_left,
            turned: true,
        },
    }
}

/// Full screen-pixel width of Leclerc's wide F1 car Drive frames, cached
/// once. Used so the car turns before any part of the frame leaves the
/// desktop.
fn leclerc_drive_frame_width_px() -> i32 {
    use std::sync::OnceLock;
    static WIDTH: OnceLock<i32> = OnceLock::new();
    *WIDTH.get_or_init(|| {
        crate::sprite::frames_for(Species::Leclerc, BehaviorState::Drive)
            .iter()
            .map(|frame| (frame.width() * Species::Leclerc.scale()) as i32)
            .max()
            .unwrap_or(0)
    })
}

/// Target position of Law's Shambles relocation: `delta` pixels sideways from
/// `x`, clamped to the nearest monitor and snapped onto its floor.
pub fn shambles_target(
    monitors: &[MonitorInfo],
    x: i32,
    pet_w: i32,
    pet_h: i32,
    delta: i32,
) -> Option<(i32, i32)> {
    let (clamped_x, floor) = resolve_floor(monitors, x + delta, pet_w)?;
    Some((clamped_x, floor - pet_h))
}

#[derive(Clone, Debug)]
pub struct Pet {
    pub x: i32,
    pub y: i32,
    pub species: Species,
    pub facing_left: bool,
    pub frame: usize,
    pub tick: u32,
    pub behavior: Behavior,
    vy: i32,
    drag_offset: (i32, i32),
    drag_start_cursor: (i32, i32),
    drag_moved: bool,
    /// Chosen DuckThink phrase frame for the current gesture occurrence.
    duck_phrase: usize,
    /// Ticks spent in the current behavior state (0 on the tick it was
    /// entered), used as the relative clock for state-internal events.
    state_ticks: u32,
    /// Active Spiderman movement script, if any.
    spider_move: Option<SpiderMove>,
    /// Enlarged web frame geometry while Spiderman swings or hangs.
    web_frame: Option<WebFrame>,
}

impl Pet {
    pub fn new(x: i32, y: i32, species: Species, behavior_seed: u64, facing_left: bool) -> Self {
        Self {
            x,
            y,
            species,
            facing_left,
            frame: 0,
            tick: 0,
            behavior: Behavior::new(species, behavior_seed),
            vy: 0,
            drag_offset: (0, 0),
            drag_start_cursor: (0, 0),
            drag_moved: false,
            duck_phrase: 0,
            state_ticks: 0,
            spider_move: None,
            web_frame: None,
        }
    }

    pub fn state(&self) -> BehaviorState {
        self.behavior.state()
    }

    /// Starts a mouse drag, preserving the cursor-to-pet grab offset.
    pub fn begin_drag(&mut self, cursor_x: i32, cursor_y: i32) {
        self.drag_offset = drag_offset(self.x, self.y, cursor_x, cursor_y);
        self.drag_start_cursor = (cursor_x, cursor_y);
        self.drag_moved = false;
        self.vy = 0;
        // Grabbing Spiderman mid-move aborts the move; on release he falls
        // to the floor like every other pet.
        self.spider_move = None;
        self.web_frame = None;
        self.behavior.enter_dragged();
        self.state_ticks = 0;
    }

    /// Enlarged web frame geometry for the current WebSwing/HangUpsideDown
    /// tick, or None for every other state.
    pub fn web_frame(&self) -> Option<WebFrame> {
        self.web_frame
    }

    /// Moves the pet with the cursor while preserving the grab offset.
    pub fn drag_to(&mut self, cursor_x: i32, cursor_y: i32) {
        if self.behavior.state() != BehaviorState::Dragged {
            return;
        }
        let moved_x = (cursor_x - self.drag_start_cursor.0).abs();
        let moved_y = (cursor_y - self.drag_start_cursor.1).abs();
        if moved_x.max(moved_y) > CLICK_DRAG_THRESHOLD_PX {
            self.drag_moved = true;
        }
        let (x, y) = dragged_position(cursor_x, cursor_y, self.drag_offset);
        self.x = x;
        self.y = y;
    }

    /// Moves the pet with the cursor and keeps a dragged duck facing the
    /// centre of the monitor it is over, so crossing the middle flips it live.
    pub fn drag_to_with_monitors(
        &mut self,
        monitors: &[MonitorInfo],
        cursor_x: i32,
        cursor_y: i32,
        pet_w: i32,
    ) {
        self.drag_to(cursor_x, cursor_y);
        self.sync_duck_facing(monitors, pet_w);
    }

    /// Keeps a stationary duck facing the centre of the monitor it sits on.
    /// Other species keep the facing their movement gave them.
    pub fn sync_duck_facing(&mut self, monitors: &[MonitorInfo], pet_w: i32) {
        if self.species == Species::Duck {
            self.facing_left = monitors::faces_left_toward_centre(monitors, self.x, pet_w);
        }
    }

    /// Drops a dragged pet. Most species clamp to the nearest monitor span and
    /// enter Falling; the duck stays exactly where it was dropped (clamped to a
    /// monitor work area) or squashes in place when it was a click without drag.
    /// Returns `true` when the release was a duck click (no drag), so the app
    /// can acknowledge a pending health reminder on that click.
    pub fn release_drag(&mut self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) -> bool {
        self.release_drag_with(monitors, pet_w, pet_h, true)
    }

    /// Drops a dragged pet when the button-up was lost (pointer capture
    /// cancelled). This never counts as a click, so a duck neither squashes
    /// nor acknowledges a pending reminder.
    pub fn cancel_drag(&mut self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) {
        self.release_drag_with(monitors, pet_w, pet_h, false);
    }

    fn release_drag_with(
        &mut self,
        monitors: &[MonitorInfo],
        pet_w: i32,
        pet_h: i32,
        allow_click: bool,
    ) -> bool {
        if self.behavior.state() != BehaviorState::Dragged {
            return false;
        }
        if self.species == Species::Duck {
            self.vy = 0;
            if allow_click && !self.drag_moved {
                self.sync_duck_facing(monitors, pet_w);
                self.behavior.enter_squash();
                self.state_ticks = 0;
                return true;
            }
            if let Some((x, y)) =
                monitors::clamp_to_work_area(monitors, self.x, self.y, pet_w, pet_h)
            {
                self.x = x;
                self.y = y;
            }
            self.sync_duck_facing(monitors, pet_w);
            self.behavior.land();
            self.state_ticks = 0;
            return false;
        }
        if self.species == Species::Arbolito && allow_click && !self.drag_moved {
            // Clicking the tree without dragging shakes it only while it is
            // planted on a monitor floor; a mid-air click takes the normal
            // fall path below.
            let planted_on_floor = resolve_floor(monitors, self.x, pet_w)
                .is_some_and(|(clamped_x, floor)| clamped_x == self.x && self.y + pet_h == floor);
            if planted_on_floor {
                self.vy = 0;
                self.behavior.enter_shake();
                self.state_ticks = 0;
                return false;
            }
        }
        if let Some((clamped_x, _floor)) = resolve_floor(monitors, self.x, pet_w) {
            self.x = clamped_x;
        }
        self.vy = 0;
        self.behavior.enter_falling();
        self.state_ticks = 0;
        false
    }

    /// Marks whether this duck is showing a pending health reminder: while it
    /// is, the duck holds its attention animation and ordinary gestures and
    /// phrases stay suppressed until the user acknowledges the reminder.
    pub fn set_reminder_pending(&mut self, pending: bool) {
        if self.species != Species::Duck {
            return;
        }
        if pending {
            // Dragging and the acknowledgement squash keep playing; the
            // reminder comes back as soon as they finish.
            if !matches!(
                self.behavior.state(),
                BehaviorState::Dragged | BehaviorState::Squash | BehaviorState::DuckReminder
            ) {
                self.behavior.enter_reminder();
                self.state_ticks = 0;
            }
        } else {
            let previous_state = self.behavior.state();
            self.behavior.leave_reminder();
            if self.behavior.state() != previous_state {
                self.state_ticks = 0;
            }
        }
    }

    /// Reconciles this pet after the monitor/work-area layout changed.
    pub fn adjust_to_monitors(
        &mut self,
        old_monitors: &[MonitorInfo],
        new_monitors: &[MonitorInfo],
        pet_w: i32,
        pet_h: i32,
    ) {
        if self.species == Species::Duck {
            if self.behavior.state() == BehaviorState::Dragged {
                return;
            }
            if let Some((x, y)) =
                monitors::clamp_to_work_area(new_monitors, self.x, self.y, pet_w, pet_h)
            {
                self.x = x;
                self.y = y;
            }
            self.sync_duck_facing(new_monitors, pet_w);
            return;
        }
        if self.species == Species::Spiderman
            && (self.spider_move.is_some()
                || matches!(
                    self.behavior.state(),
                    BehaviorState::ClimbWall
                        | BehaviorState::WebSwing
                        | BehaviorState::HangUpsideDown
                ))
        {
            // A monitor change aborts any move in progress; the normal
            // reconciliation below then drops him to the new floor.
            self.spider_move = None;
            self.web_frame = None;
            self.behavior.force_scripted_state(BehaviorState::Idle);
            self.state_ticks = 0;
        }
        let dragged = self.behavior.state() == BehaviorState::Dragged;
        let adjustment = adjust_for_monitors(
            old_monitors,
            new_monitors,
            self.x,
            self.y,
            pet_w,
            pet_h,
            dragged,
        );
        if !adjustment.changed {
            return;
        }
        self.x = adjustment.x;
        self.y = adjustment.y;
        if adjustment.falling {
            if self.behavior.state() != BehaviorState::Falling {
                self.vy = 0;
                self.behavior.enter_falling();
                self.state_ticks = 0;
            }
        } else if self.behavior.state() == BehaviorState::Falling {
            self.vy = 0;
            self.behavior.land();
            self.state_ticks = 0;
        }
    }

    pub fn advance(&mut self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) {
        self.tick = self.tick.wrapping_add(1);
        match self.behavior.state() {
            BehaviorState::Dragged => {
                // Behavior countdown pauses while held; frames still animate
                // from the state clock.
                self.state_ticks = self.state_ticks.wrapping_add(1);
                return;
            }
            BehaviorState::Falling => {
                let previous_state = self.behavior.state();
                self.step_falling(monitors, pet_w, pet_h);
                if self.behavior.state() == previous_state {
                    self.state_ticks = self.state_ticks.wrapping_add(1);
                } else {
                    self.state_ticks = 0;
                }
                return;
            }
            _ => {}
        }

        if self.species == Species::Duck {
            if self.behavior.state() == BehaviorState::DuckReminder {
                // Pending health reminder: hold the attention animation and
                // suppress ordinary gestures and phrases until acknowledged.
                self.state_ticks = self.state_ticks.wrapping_add(1);
                return;
            }
            let previous_state = self.behavior.state();
            if let Some(next_state) = self.behavior.tick() {
                if next_state == BehaviorState::DuckThink {
                    let phrase_count = crate::sprite::DUCK_THINK_PHRASE_COUNT;
                    self.duck_phrase = if phrase_count == 0 {
                        0
                    } else {
                        (self.behavior.random_u64() % phrase_count as u64) as usize
                    };
                }
            }
            if self.behavior.state() == previous_state {
                self.state_ticks = self.state_ticks.wrapping_add(1);
            } else {
                self.state_ticks = 0;
            }
            return;
        }

        if self.species == Species::Spiderman && self.spider_move.is_some() {
            self.advance_spiderman_move();
            return;
        }

        // A pet positioned above its floor (spawn or external move) falls.
        if self.is_above_floor(monitors, pet_w, pet_h) {
            self.vy = 0;
            self.behavior.enter_falling();
            self.state_ticks = 0;
            self.step_falling(monitors, pet_w, pet_h);
            if self.behavior.state() != BehaviorState::Falling {
                self.state_ticks = 0;
            }
            return;
        }

        let previous_state = self.behavior.state();
        if let Some(next_state) = self.behavior.tick() {
            if self.species == Species::Spiderman && is_spiderman_move_state(next_state) {
                self.begin_spiderman_move(next_state, monitors, pet_w, pet_h);
                return;
            }
            // After looking around, Zoro turns around and walks the other way.
            if previous_state == BehaviorState::Lost && next_state == BehaviorState::Walk {
                self.facing_left = !self.facing_left;
            }
        }
        if self.species == Species::Leclerc {
            // Moving rightwards is always Drive, moving leftwards is always
            // Walk, no matter which of the two the behavior table picked.
            self.sync_leclerc_direction();
        }
        if self.behavior.state() == previous_state {
            self.state_ticks = self.state_ticks.wrapping_add(1);
        } else {
            self.state_ticks = 0;
        }
        if self.behavior.state() == BehaviorState::Shambles
            && self.state_ticks == SHAMBLES_REAPPEAR_TICK
        {
            self.relocate_from_shambles(monitors, pet_w, pet_h);
        }
        if matches!(
            self.behavior.state(),
            BehaviorState::Walk | BehaviorState::Drive
        ) {
            let movement_state = self.behavior.state();
            let step = if movement_state == BehaviorState::Drive {
                let frame_w = if self.species == Species::Leclerc {
                    leclerc_drive_frame_width_px()
                } else {
                    pet_w
                };
                step_move_with_frame(
                    monitors,
                    self.x,
                    self.y,
                    self.facing_left,
                    (pet_w, pet_h),
                    DRIVE_SPEED_PX_PER_TICK,
                    frame_w,
                )
            } else {
                step_walk(monitors, self.x, self.y, self.facing_left, pet_w, pet_h)
            };
            self.x = step.x;
            self.y = step.y;
            self.facing_left = step.facing_left;
            if self.species == Species::Leclerc {
                // Turning at an edge switches Drive into Walk and vice versa on
                // the very same tick; only a real state change restarts the
                // state clock so the cycle keeps advancing between turns.
                self.sync_leclerc_direction();
                if self.behavior.state() != movement_state {
                    self.state_ticks = 0;
                }
            }
            if self.is_above_floor(monitors, pet_w, pet_h) {
                self.vy = 0;
                self.behavior.enter_falling();
                self.state_ticks = 0;
            }
        }
    }

    /// Starts one of Spiderman's scripted movement moves chosen by the gesture
    /// timer: ClimbWall walks to the nearest work-area edge first when needed,
    /// WebSwing picks a target on the same monitor, and HangUpsideDown anchors
    /// its web above his current spot.
    fn begin_spiderman_move(
        &mut self,
        state: BehaviorState,
        monitors: &[MonitorInfo],
        pet_w: i32,
        pet_h: i32,
    ) {
        self.web_frame = None;
        let Some(work) = spiderman_work_area(monitors, self.x, pet_w) else {
            self.spider_move = None;
            self.behavior.force_scripted_state(BehaviorState::Walk);
            self.state_ticks = 0;
            return;
        };
        let max_x = (work.right - pet_w).max(work.left);
        let rest_y = (work.bottom - pet_h).max(work.top);
        self.x = self.x.clamp(work.left, max_x);
        self.y = rest_y;
        let anchor_y = (work.top + SPIDERMAN_WEB_ANCHOR_MARGIN_PX).min(rest_y);
        match state {
            BehaviorState::ClimbWall => {
                let left_distance = self.x - work.left;
                let right_distance = max_x - self.x;
                let edge_left = if left_distance < right_distance {
                    true
                } else if right_distance < left_distance {
                    false
                } else {
                    self.facing_left
                };
                let target_x = if edge_left { work.left } else { max_x };
                if self.x == target_x {
                    self.facing_left = edge_left;
                    self.behavior.force_scripted_state(BehaviorState::ClimbWall);
                    self.spider_move = Some(SpiderMove::ClimbUp {
                        edge_left,
                        top_y: work.top,
                        rest_y,
                    });
                } else {
                    self.facing_left = edge_left;
                    self.behavior.force_scripted_state(BehaviorState::Walk);
                    self.spider_move = Some(SpiderMove::ClimbApproach {
                        target_x,
                        edge_left,
                        rest_y,
                        top_y: work.top,
                    });
                }
                self.state_ticks = 0;
            }
            BehaviorState::WebSwing => {
                let span = max_x - work.left;
                if span <= 0 {
                    self.spider_move = None;
                    self.behavior.force_scripted_state(BehaviorState::Walk);
                    self.state_ticks = 0;
                    return;
                }
                let magnitude_range =
                    (SPIDERMAN_SWING_MAX_DISTANCE_PX - SPIDERMAN_SWING_MIN_DISTANCE_PX + 1) as u64;
                let magnitude = (SPIDERMAN_SWING_MIN_DISTANCE_PX
                    + (self.behavior.random_u64() % magnitude_range) as i32)
                    .clamp(1, span);
                let preferred_sign = if self.facing_left { -1 } else { 1 };
                let start_x = self.x;
                let mut target_x = (start_x + preferred_sign * magnitude).clamp(work.left, max_x);
                if (target_x - start_x).abs() < 32 {
                    target_x = (start_x - preferred_sign * magnitude).clamp(work.left, max_x);
                }
                if target_x == start_x {
                    let other = if start_x == work.left {
                        max_x
                    } else {
                        work.left
                    };
                    if other != start_x {
                        target_x = other;
                    }
                }
                if target_x == start_x {
                    self.spider_move = None;
                    self.behavior.force_scripted_state(BehaviorState::Walk);
                    self.state_ticks = 0;
                    return;
                }
                self.facing_left = target_x < start_x;
                let anchor_x = (start_x + target_x) / 2 + pet_w / 2;
                let available = (rest_y - anchor_y).max(0);
                let arc_height = (available * 3 / 4).max(0);
                let left = start_x.min(target_x);
                let right = start_x.max(target_x) + pet_w;
                self.web_frame = Some(WebFrame {
                    left,
                    top: anchor_y,
                    width: (right - left).max(1) as u32,
                    height: (work.bottom - anchor_y).max(1) as u32,
                    anchor: (anchor_x, anchor_y),
                });
                self.behavior.force_scripted_state(BehaviorState::WebSwing);
                self.spider_move = Some(SpiderMove::Swing {
                    start_x,
                    target_x,
                    rest_y,
                    arc_height,
                    total_ticks: SPIDERMAN_SWING_TICKS,
                });
                self.state_ticks = 0;
            }
            BehaviorState::HangUpsideDown => {
                let top_y = work.top;
                let hang_y = (work.top + SPIDERMAN_HANG_TOP_OFFSET_PX)
                    .min(rest_y)
                    .max(work.top);
                self.web_frame = Some(WebFrame {
                    left: self.x,
                    top: work.top,
                    width: pet_w.max(1) as u32,
                    height: (work.bottom - work.top).max(1) as u32,
                    anchor: (self.x + pet_w / 2, anchor_y),
                });
                self.behavior.force_scripted_state(BehaviorState::WebSwing);
                self.spider_move = Some(SpiderMove::Hang {
                    rest_y,
                    top_y,
                    hang_y,
                });
                self.state_ticks = 0;
            }
            _ => {}
        }
    }

    /// Advances one tick of the active Spiderman movement script.
    fn advance_spiderman_move(&mut self) {
        let Some(movement) = self.spider_move else {
            return;
        };
        self.state_ticks = self.state_ticks.wrapping_add(1);
        match movement {
            SpiderMove::ClimbApproach {
                target_x,
                edge_left,
                rest_y,
                top_y,
            } => {
                self.y = rest_y;
                let direction = if edge_left { -1 } else { 1 };
                let next_x = self.x + direction * WALK_SPEED_PX_PER_TICK;
                let arrived = if edge_left {
                    next_x <= target_x
                } else {
                    next_x >= target_x
                };
                if arrived {
                    self.x = target_x;
                    self.facing_left = edge_left;
                    self.behavior.force_scripted_state(BehaviorState::ClimbWall);
                    self.spider_move = Some(SpiderMove::ClimbUp {
                        edge_left,
                        top_y,
                        rest_y,
                    });
                    self.state_ticks = 0;
                } else {
                    self.x = next_x;
                    self.facing_left = edge_left;
                }
            }
            SpiderMove::ClimbUp {
                edge_left,
                top_y,
                rest_y,
            } => {
                self.y = (self.y - SPIDERMAN_CLIMB_SPEED_PX_PER_TICK).max(top_y);
                if self.y <= top_y {
                    self.y = top_y;
                    self.spider_move = Some(SpiderMove::ClimbPause {
                        edge_left,
                        top_y,
                        rest_y,
                        ticks_left: SPIDERMAN_CLIMB_PAUSE_TICKS,
                    });
                }
            }
            SpiderMove::ClimbPause {
                edge_left,
                top_y,
                rest_y,
                ticks_left,
            } => {
                self.y = top_y;
                if ticks_left <= 1 {
                    self.spider_move = Some(SpiderMove::ClimbDown {
                        edge_left,
                        top_y,
                        rest_y,
                    });
                } else {
                    self.spider_move = Some(SpiderMove::ClimbPause {
                        edge_left,
                        top_y,
                        rest_y,
                        ticks_left: ticks_left - 1,
                    });
                }
            }
            SpiderMove::ClimbDown {
                edge_left,
                top_y,
                rest_y,
            } => {
                let _ = top_y;
                self.y = (self.y + SPIDERMAN_CLIMB_SPEED_PX_PER_TICK).min(rest_y);
                if self.y >= rest_y {
                    self.y = rest_y;
                    self.finish_spiderman_move_to_walk(!edge_left);
                }
            }
            SpiderMove::Swing {
                start_x,
                target_x,
                rest_y,
                arc_height,
                total_ticks,
            } => {
                if self.state_ticks >= total_ticks {
                    self.x = target_x;
                    self.y = rest_y;
                    self.finish_spiderman_move_to_walk(target_x < start_x);
                } else {
                    let t = self.state_ticks as f64 / total_ticks as f64;
                    self.x = start_x + ((target_x - start_x) as f64 * t).round() as i32;
                    self.y = rest_y
                        - ((std::f64::consts::PI * t).sin() * arc_height as f64).round() as i32;
                    self.facing_left = target_x < start_x;
                }
            }
            SpiderMove::Hang {
                rest_y,
                top_y,
                hang_y,
            } => {
                if self.behavior.state() == BehaviorState::WebSwing {
                    // Zip up from the floor to the top anchor on the upright
                    // web frame.
                    let zip = SPIDERMAN_HANG_ZIP_TICKS;
                    let t = (self.state_ticks.min(zip) as f64) / zip as f64;
                    let distance = (rest_y - top_y).max(0);
                    self.y = rest_y - (distance as f64 * t).round() as i32;
                    if self.state_ticks >= zip {
                        self.y = top_y;
                        self.behavior
                            .force_scripted_state(BehaviorState::HangUpsideDown);
                        self.state_ticks = 0;
                    }
                } else {
                    // Descend upside down from the top anchor, sway at the
                    // hang depth, then climb back up the line to the top.
                    let descend = SPIDERMAN_HANG_DESCEND_TICKS;
                    let hold = SPIDERMAN_HANG_HOLD_TICKS;
                    let climb = SPIDERMAN_HANG_CLIMB_TICKS;
                    let total = descend + hold + climb;
                    let distance = (hang_y - top_y).max(0);
                    let ticks = self.state_ticks;
                    if ticks <= descend {
                        let t = ticks as f64 / descend as f64;
                        self.y = top_y + (distance as f64 * t).round() as i32;
                    } else if ticks <= descend + hold {
                        self.y = hang_y;
                    } else if ticks <= total {
                        let k = ticks - descend - hold;
                        let t = k as f64 / climb as f64;
                        self.y = hang_y - (distance as f64 * t).round() as i32;
                    } else {
                        // He lets go at the top and falls under normal gravity.
                        self.y = top_y;
                        self.vy = 0;
                        self.spider_move = None;
                        self.web_frame = None;
                        self.behavior.enter_falling();
                        self.state_ticks = 0;
                    }
                }
            }
        }
    }

    fn finish_spiderman_move_to_walk(&mut self, facing_left: bool) {
        self.facing_left = facing_left;
        self.spider_move = None;
        self.web_frame = None;
        self.behavior.force_scripted_state(BehaviorState::Walk);
        self.state_ticks = 0;
    }

    /// Keeps Leclerc's state coherent with his movement direction: Drive only
    /// rightwards (`facing_left == false`), Walk only leftwards.
    fn sync_leclerc_direction(&mut self) {
        match self.behavior.state() {
            BehaviorState::Walk if !self.facing_left => {
                self.behavior.force_state(BehaviorState::Drive)
            }
            BehaviorState::Drive if self.facing_left => {
                self.behavior.force_state(BehaviorState::Walk)
            }
            _ => {}
        }
    }

    /// Law's Shambles: on the reappear tick the pet teleports a short random
    /// distance along the floor, always landing on a valid monitor floor.
    fn relocate_from_shambles(&mut self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) {
        let magnitude = 48 + (self.behavior.random_u64() % 113) as i32;
        let sign = if self.behavior.random_u64() & 1 == 0 {
            1
        } else {
            -1
        };
        let mut delta = magnitude * sign;
        let mut target = shambles_target(monitors, self.x, pet_w, pet_h, delta);
        if target.is_some_and(|(new_x, _)| new_x == self.x) {
            // Blocked by a desktop edge in that direction: try the other way.
            delta = -delta;
            target = shambles_target(monitors, self.x, pet_w, pet_h, delta);
        }
        if let Some((new_x, new_y)) = target {
            self.x = new_x;
            self.y = new_y;
        }
    }

    fn is_above_floor(&self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) -> bool {
        resolve_floor(monitors, self.x, pet_w)
            .map(|(_x, floor)| self.y + pet_h < floor)
            .unwrap_or(false)
    }

    fn step_falling(&mut self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) {
        let Some((clamped_x, floor)) = resolve_floor(monitors, self.x, pet_w) else {
            self.vy = 0;
            self.behavior.land();
            return;
        };
        self.x = clamped_x;
        let step = step_fall(self.x, self.y, self.vy, pet_h, floor);
        self.x = step.x;
        self.y = step.y;
        self.vy = step.vy;
        if step.landed {
            self.behavior.land();
        }
    }

    pub fn update_frame(&mut self, frame_count: usize) {
        let state = self.behavior.state();
        self.frame = if state == BehaviorState::Shambles {
            shambles_frame(self.state_ticks, frame_count)
        } else if self.species == Species::Spiderman && state == BehaviorState::ClimbWall {
            // The descent is scheduled one tick before it moves: only play the
            // reversed cycle once he is actually below the top of the wall.
            let descending = match self.spider_move {
                Some(SpiderMove::ClimbDown { top_y, .. }) => self.y > top_y,
                _ => false,
            };
            climb_wall_frame(self.state_ticks, frame_count, descending)
        } else if state == BehaviorState::DuckThink {
            if frame_count == 0 {
                0
            } else {
                self.duck_phrase % frame_count
            }
        } else if self.species == Species::Arbolito {
            crate::sprite::arbolito_frame_index(
                state,
                self.state_ticks,
                self.tick,
                frame_count,
            )
        } else {
            // Every state animates from the ticks spent in that state, never
            // from the pet's global animation tick.
            animation_frame_inner(Some(self.species), state, self.state_ticks, frame_count)
        };
    }
}

/// Work area of the monitor Spiderman currently stands on.
fn spiderman_work_area(monitors: &[MonitorInfo], x: i32, pet_w: i32) -> Option<Rect> {
    monitors::work_area_at_x(monitors, x + pet_w / 2)
}

fn is_spiderman_move_state(state: BehaviorState) -> bool {
    matches!(
        state,
        BehaviorState::ClimbWall | BehaviorState::WebSwing | BehaviorState::HangUpsideDown
    )
}

/// ClimbWall frame from the state clock: ascending plays the 4-frame cycle
/// forward, descending plays the same cycle reversed.
fn climb_wall_frame(state_ticks: u32, frame_count: usize, descending: bool) -> usize {
    if frame_count == 0 {
        return 0;
    }
    let phase = (state_ticks / ANIMATION_INTERVAL_TICKS) as usize % frame_count;
    if descending {
        (frame_count - phase) % frame_count
    } else {
        phase
    }
}

/// Frame index for Law's Shambles from the ticks spent in the state. Shambles
/// plays its one-shot teleport sequence from the state clock (never the global
/// animation tick) and holds the final normal-Idle frame instead of looping,
/// so the relocation tick always shows the invisible vanish frame.
pub fn shambles_frame(state_ticks: u32, frame_count: usize) -> usize {
    if frame_count == 0 {
        return 0;
    }
    ((state_ticks / ANIMATION_INTERVAL_TICKS) as usize).min(frame_count - 1)
}

/// Frame index for a one-shot state: advances from frame 0 and holds the last
/// pose instead of wrapping. `HatBow` keeps its slower 16-tick poses.
fn oneshot_frame(state: BehaviorState, tick: u32, frame_count: usize) -> usize {
    let interval = match state {
        BehaviorState::HatBow => ANIMATION_INTERVAL_TICKS * 2,
        _ => ANIMATION_INTERVAL_TICKS,
    };
    ((tick / interval) as usize).min(frame_count - 1)
}

/// Picks the animation frame for a tick of a state's clock. Blinking states
/// mostly show frame 0 and briefly blink to frame 1; loops cycle their frames;
/// one-shot states play once and hold their final pose.
///
/// `species` only distinguishes the shared `Celebrate` state: Leclerc's
/// fist-pump/trophy/champagne sequence is a one-shot while Messi's arms-up
/// bounce loops. A `None` species (previews) uses the looping form.
pub fn animation_frame(state: BehaviorState, tick: u32, frame_count: usize) -> usize {
    animation_frame_inner(None, state, tick, frame_count)
}

fn animation_frame_inner(
    species: Option<Species>,
    state: BehaviorState,
    tick: u32,
    frame_count: usize,
) -> usize {
    if frame_count <= 1 {
        return 0;
    }
    let cyclic = ((tick / ANIMATION_INTERVAL_TICKS) as usize) % frame_count;
    match state {
        BehaviorState::Idle | BehaviorState::Sit => {
            if frame_count == 2 {
                let phase = tick % BLINK_INTERVAL_TICKS;
                if phase >= BLINK_INTERVAL_TICKS - BLINK_DURATION_TICKS {
                    1
                } else {
                    0
                }
            } else {
                // Multi-frame idle loops (Luffy/Zoro) play slower so their
                // characteristic gestures read clearly.
                ((tick / (ANIMATION_INTERVAL_TICKS * 2)) as usize) % frame_count
            }
        }
        BehaviorState::Walk => cyclic,
        BehaviorState::Sleep => ((tick / SLEEP_ANIMATION_INTERVAL_TICKS) as usize) % frame_count,
        BehaviorState::Falling => ((tick / 4) as usize) % frame_count,
        BehaviorState::Dragged
        | BehaviorState::EatMeat
        | BehaviorState::Laugh
        | BehaviorState::Meditate
        | BehaviorState::Bark
        | BehaviorState::Graze
        | BehaviorState::PeckCorn
        | BehaviorState::Cooking
        | BehaviorState::LoveStruck
        | BehaviorState::FoxFire
        | BehaviorState::SweepShrine
        | BehaviorState::Pout
        | BehaviorState::Room
        | BehaviorState::LeanOnSword
        | BehaviorState::Drive
        | BehaviorState::HeadTilt
        | BehaviorState::Nod
        | BehaviorState::Preen
        | BehaviorState::Quack
        | BehaviorState::DuckThink
        | BehaviorState::DuckReminder
        | BehaviorState::MeraMera
        | BehaviorState::ClimbWall
        | BehaviorState::WebSwing
        | BehaviorState::HangUpsideDown
        | BehaviorState::Shake => cyclic,
        BehaviorState::Celebrate => match species {
            Some(Species::Leclerc) => oneshot_frame(state, tick, frame_count),
            _ => cyclic,
        },
        // One-shot sequences: wind-up to final pose, holding the last frame so
        // the state never wraps back mid-sequence.
        BehaviorState::GomuPistol
        | BehaviorState::JumpForJoy
        | BehaviorState::SwordTraining
        | BehaviorState::Lost
        | BehaviorState::DrinkSake
        | BehaviorState::DiableJambe
        | BehaviorState::Shambles
        | BehaviorState::Shot
        | BehaviorState::FreeKickStance
        | BehaviorState::Siuuu
        | BehaviorState::Squash
        | BehaviorState::Hiken
        | BehaviorState::HatBow
        | BehaviorState::Pose
        | BehaviorState::WebShoot
        | BehaviorState::AstaSlash
        | BehaviorState::AstaBlackForm
        | BehaviorState::AstaShout => oneshot_frame(state, tick, frame_count),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitors::Rect;

    fn monitor(left: i32, right: i32, work_bottom: i32) -> MonitorInfo {
        MonitorInfo {
            monitor: Rect::new(left, 0, right, 1080),
            work: Rect::new(left, 40, right, work_bottom),
            primary: false,
        }
    }

    #[test]
    fn blinks_briefly_on_two_frame_sprite() {
        assert_eq!(animation_frame(BehaviorState::Idle, 0, 2), 0);
        assert_eq!(animation_frame(BehaviorState::Idle, 50, 2), 0);
        assert_eq!(
            animation_frame(BehaviorState::Idle, BLINK_INTERVAL_TICKS - 1, 2),
            1
        );
        assert_eq!(
            animation_frame(BehaviorState::Idle, BLINK_INTERVAL_TICKS, 2),
            0
        );
        assert_eq!(animation_frame(BehaviorState::Sit, 0, 2), 0);
        assert_eq!(
            animation_frame(BehaviorState::Sit, BLINK_INTERVAL_TICKS - 1, 2),
            1
        );
    }

    #[test]
    fn cycles_evenly_for_multi_frame_sprites() {
        assert_eq!(animation_frame(BehaviorState::Walk, 0, 4), 0);
        assert_eq!(
            animation_frame(BehaviorState::Walk, ANIMATION_INTERVAL_TICKS, 4),
            1
        );
        assert_eq!(
            animation_frame(BehaviorState::Walk, ANIMATION_INTERVAL_TICKS * 3, 4),
            3
        );
        assert_eq!(animation_frame(BehaviorState::Sleep, 0, 2), 0);
        assert_eq!(animation_frame(BehaviorState::Sleep, 24, 2), 1);
        assert_eq!(animation_frame(BehaviorState::Sleep, 48, 2), 0);
    }

    /// Plays the first `target` gesture that starts after `min_global_tick`
    /// through a real `Pet` and returns the state clock and displayed frame of
    /// every tick the gesture was on screen.
    fn record_gesture_frames(
        species: Species,
        target: BehaviorState,
        frame_count: usize,
        min_global_tick: u32,
    ) -> Vec<(u32, usize)> {
        let monitors = [monitor(0, 1920, 1040)];
        let scale = species.scale();
        let (base_w, base_h) = species.canvas_size();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let seed = seed_reaching(species, target);
        let mut pet = Pet::new(400, 1040 - pet_h, species, seed, false);
        let mut recording = false;
        let mut records = Vec::new();
        let mut previous = pet.state();
        for _ in 0..40_000 {
            pet.advance(&monitors, pet_w, pet_h);
            let entered = previous != pet.state() && pet.state() == target;
            pet.update_frame(frame_count);
            if entered && pet.tick >= min_global_tick {
                recording = true;
            }
            if recording {
                if pet.state() == target {
                    records.push((pet.state_ticks, pet.frame));
                } else {
                    break;
                }
            }
            previous = pet.state();
        }
        assert!(
            recording,
            "{species:?} never started {target:?} after global tick {min_global_tick}"
        );
        records
    }

    #[test]
    fn ace_hat_bow_plays_four_frames_once_from_the_hat_on_pose() {
        let frame_count = crate::sprite::frames_for(Species::Ace, BehaviorState::HatBow).len();
        assert_eq!(frame_count, 4, "HatBow must keep its four poses");
        let records = record_gesture_frames(Species::Ace, BehaviorState::HatBow, frame_count, 1000);
        let frames: Vec<usize> = records.iter().map(|&(_, frame)| frame).collect();
        assert_eq!(
            records.first().map(|&(state_tick, _)| state_tick),
            Some(0),
            "HatBow must start at its own state clock"
        );
        assert_eq!(
            frames.first().copied(),
            Some(0),
            "HatBow must open on the hat-on pose, never mid-bow: {frames:?}"
        );
        assert!(
            frames.windows(2).all(|pair| pair[0] <= pair[1]),
            "HatBow must not loop back to earlier poses: {frames:?}"
        );
        let mut distinct = frames.clone();
        distinct.dedup();
        assert_eq!(
            distinct,
            vec![0, 1, 2, 3],
            "HatBow must show all four poses in order: {frames:?}"
        );
        assert_eq!(
            frames.last().copied(),
            Some(3),
            "HatBow must end on the hat-back-on pose"
        );
        assert_eq!(frames.len(), 64, "HatBow lasts a fixed 64-tick bow");
    }

    #[test]
    fn ace_hiken_plays_ten_frames_once_from_the_wind_up() {
        let frame_count = crate::sprite::frames_for(Species::Ace, BehaviorState::Hiken).len();
        assert_eq!(frame_count, 10, "Hiken must keep its ten frames");
        let records = record_gesture_frames(Species::Ace, BehaviorState::Hiken, frame_count, 1000);
        let frames: Vec<usize> = records.iter().map(|&(_, frame)| frame).collect();
        assert_eq!(
            records.first().map(|&(state_tick, _)| state_tick),
            Some(0),
            "Hiken must start at its own state clock"
        );
        assert_eq!(
            frames.first().copied(),
            Some(0),
            "Hiken must open on its wind-up frame, never mid-throw: {frames:?}"
        );
        assert!(
            frames.windows(2).all(|pair| pair[0] <= pair[1]),
            "Hiken must not loop back to earlier frames: {frames:?}"
        );
        let expected: Vec<usize> = (0..frame_count)
            .flat_map(|frame| std::iter::repeat_n(frame, ANIMATION_INTERVAL_TICKS as usize))
            .collect();
        assert_eq!(frames, expected, "Hiken must play its 10 frames once");
        assert_eq!(frames.len(), 80, "Hiken lasts a fixed 80-tick throw");
    }

    #[test]
    fn meramera_keeps_looping_its_flames() {
        assert_eq!(animation_frame(BehaviorState::MeraMera, 0, 4), 0);
        assert_eq!(
            animation_frame(BehaviorState::MeraMera, ANIMATION_INTERVAL_TICKS * 4, 4),
            0
        );
        assert_eq!(
            animation_frame(BehaviorState::MeraMera, ANIMATION_INTERVAL_TICKS * 5, 4),
            1
        );
    }

    #[test]
    fn animation_frame_covers_dragged_and_falling() {
        for state in [BehaviorState::Dragged, BehaviorState::Falling] {
            for tick in 0..200 {
                assert!(animation_frame(state, tick, 2) < 2);
            }
        }
    }

    #[test]
    fn pet_starts_idle_and_keeps_position_until_walking() {
        let monitors = [monitor(0, 1920, 1040)];
        let blink_ticks = BLINK_INTERVAL_TICKS - BLINK_DURATION_TICKS + 1;
        let seed = (1..1000u64)
            .find(|&seed| Behavior::new(Species::Cat, seed).ticks_remaining() > blink_ticks)
            .expect("seed with a long enough initial pause");
        let mut pet = Pet::new(10, 992, Species::Cat, seed, false);
        assert_eq!(
            (pet.x, pet.y, pet.species, pet.frame),
            (10, 992, Species::Cat, 0)
        );
        assert_eq!(pet.state(), BehaviorState::Idle);
        for _ in 0..=BLINK_INTERVAL_TICKS - BLINK_DURATION_TICKS {
            pet.advance(&monitors, 48, 48);
            pet.update_frame(2);
        }
        assert_eq!(pet.state(), BehaviorState::Idle);
        assert_eq!(pet.frame, 1);
        assert_eq!((pet.x, pet.y), (10, 992));
    }

    #[test]
    fn pet_walks_when_state_machine_enters_walk() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 992, Species::Cat, 42, false);
        let mut saw_idle = false;
        for _ in 0..400 {
            if pet.state() == BehaviorState::Idle {
                saw_idle = true;
                assert_eq!(pet.x, 500, "resting pet stays in place");
            }
            pet.advance(&monitors, 48, 48);
            if pet.state() == BehaviorState::Walk {
                break;
            }
            assert_eq!(pet.x, 500, "pet only moves once walking");
        }
        assert!(saw_idle, "pet starts with an Idle pause");
        assert_eq!(pet.state(), BehaviorState::Walk);
        assert_eq!((pet.x, pet.y), (502, 992));
    }

    #[test]
    fn walk_moves_at_fixed_speed_on_flat_floor() {
        let monitors = [monitor(0, 1920, 1040)];
        let right = step_walk(&monitors, 100, 992, false, 48, 48);
        assert_eq!(
            right,
            WalkStep {
                x: 102,
                y: 992,
                facing_left: false,
                turned: false,
            }
        );
        let left = step_walk(&monitors, 100, 992, true, 48, 48);
        assert_eq!(
            left,
            WalkStep {
                x: 98,
                y: 992,
                facing_left: true,
                turned: false,
            }
        );
    }

    #[test]
    fn walk_turns_at_desktop_edges() {
        let monitors = [monitor(0, 1000, 1000)];
        let right_edge = step_walk(&monitors, 975, 952, false, 48, 48);
        assert_eq!(
            right_edge,
            WalkStep {
                x: 975,
                y: 952,
                facing_left: true,
                turned: true,
            }
        );
        let left_edge = step_walk(&monitors, -23, 952, true, 48, 48);
        assert_eq!(
            left_edge,
            WalkStep {
                x: -23,
                y: 952,
                facing_left: false,
                turned: true,
            }
        );
        let next = step_walk(
            &monitors,
            right_edge.x,
            right_edge.y,
            right_edge.facing_left,
            48,
            48,
        );
        assert_eq!(
            next,
            WalkStep {
                x: 973,
                y: 952,
                facing_left: true,
                turned: false,
            }
        );
    }

    #[test]
    fn walk_does_not_snap_down_to_lower_floor_but_snaps_up_to_higher_floor() {
        let monitors = [monitor(0, 1000, 1000), monitor(1000, 2000, 1080)];
        let lower = step_walk(&monitors, 974, 952, false, 48, 48);
        assert_eq!(
            lower,
            WalkStep {
                x: 976,
                y: 952,
                facing_left: false,
                turned: false,
            }
        );
        let still_above = step_walk(&monitors, 1200, 952, false, 48, 48);
        assert_eq!(still_above.y, 952);
        let higher = step_walk(&monitors, 977, 1032, true, 48, 48);
        assert_eq!(
            higher,
            WalkStep {
                x: 975,
                y: 952,
                facing_left: true,
                turned: false,
            }
        );
    }

    #[test]
    fn walk_turns_around_at_gap_between_monitors() {
        let monitors = [monitor(0, 1000, 1000), monitor(1100, 2000, 1000)];
        let turned = step_walk(&monitors, 975, 952, false, 48, 48);
        assert_eq!(
            turned,
            WalkStep {
                x: 975,
                y: 952,
                facing_left: true,
                turned: true,
            }
        );
        let back = step_walk(&monitors, turned.x, turned.y, turned.facing_left, 48, 48);
        assert_eq!(
            back,
            WalkStep {
                x: 973,
                y: 952,
                facing_left: true,
                turned: false,
            }
        );
    }

    fn assert_inside_desktop(x: i32, pet_w: i32, left: i32, right: i32) {
        assert!(
            x >= left && x + pet_w <= right,
            "pet box [{x}, {}) left desktop [{left}, {right})",
            x + pet_w
        );
    }

    #[test]
    fn walking_never_leaves_single_or_dual_desktop_edges_for_any_width() {
        let single = [monitor(0, 1000, 1000)];
        let dual = [monitor(-1280, 0, 1000), monitor(0, 1366, 1040)];
        let layouts: [(&[MonitorInfo], i32, i32); 2] = [(&single, 0, 1000), (&dual, -1280, 1366)];
        for (monitors, left, right) in layouts {
            for pet_w in [48, 96, 128] {
                let pet_h = pet_w;
                let floor = monitors[0].work.bottom;
                let start_x = left + (right - left - pet_w) / 2;
                let mut x = start_x;
                let mut y = floor - pet_h;
                let mut facing_left = false;
                let mut turned = false;
                for _ in 0..5000 {
                    let step = step_walk(monitors, x, y, facing_left, pet_w, pet_h);
                    x = step.x;
                    y = step.y;
                    facing_left = step.facing_left;
                    assert_inside_desktop(x, pet_w, left, right);
                    if step.turned {
                        turned = true;
                        break;
                    }
                    assert!(!facing_left);
                }
                assert!(turned, "width {pet_w} must turn at the right desktop edge");
                turned = false;
                for _ in 0..5000 {
                    let step = step_walk(monitors, x, y, facing_left, pet_w, pet_h);
                    x = step.x;
                    y = step.y;
                    facing_left = step.facing_left;
                    assert_inside_desktop(x, pet_w, left, right);
                    if step.turned {
                        turned = true;
                        break;
                    }
                    assert!(facing_left);
                }
                assert!(turned, "width {pet_w} must turn at the left desktop edge");
            }
        }
    }

    #[test]
    fn walking_crosses_horizontally_adjacent_monitors() {
        let monitors = [monitor(-1280, 0, 1040), monitor(0, 1366, 1040)];
        let pet_w = 128;
        let mut x = -300;
        let mut y = 1040 - 128;
        let mut facing_left = false;
        let mut crossed = false;
        for _ in 0..400 {
            let step = step_walk(&monitors, x, y, facing_left, pet_w, 128);
            assert_inside_desktop(step.x, pet_w, -1280, 1366);
            assert!(!step.turned, "adjacent monitors must not turn the pet");
            x = step.x;
            y = step.y;
            facing_left = step.facing_left;
            if x > 0 {
                crossed = true;
                break;
            }
        }
        assert!(
            crossed,
            "pet must walk across the seam between adjacent monitors"
        );
    }

    #[test]
    fn walking_turns_before_entering_a_gap_from_a_fully_inside_box() {
        let monitors = [monitor(0, 1000, 1040), monitor(1100, 2000, 1040)];
        let pet_w = 128;
        let mut x = 850;
        let y = 1040 - 128;
        let mut turned = false;
        for _ in 0..200 {
            let step = step_walk(&monitors, x, y, false, pet_w, 128);
            x = step.x;
            assert!(x + pet_w <= 1000, "pet box leaked into the gap at x={x}");
            if step.turned {
                turned = true;
                break;
            }
        }
        assert!(turned, "pet must turn before its box enters the gap");
    }

    #[test]
    fn leclerc_drive_keeps_the_wide_car_frame_inside_the_desktop_edge() {
        let monitors = [monitor(0, 400, 1040)];
        let species = Species::Leclerc;
        let scale = species.scale();
        let (base_w, base_h) = species.canvas_size();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let drive_frames = crate::sprite::frames_for(species, BehaviorState::Drive);
        let seed = seed_reaching(species, BehaviorState::Walk);
        let mut pet = Pet::new(100, 1040 - pet_h, species, seed, false);
        let mut saw_drive = false;
        let mut turned = false;
        for _ in 0..6000 {
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() == BehaviorState::Drive {
                saw_drive = true;
                pet.update_frame(drive_frames.len());
                let frame = &drive_frames[pet.frame];
                let frame_w = (frame.width() * scale) as i32;
                let frame_h = (frame.height() * scale) as i32;
                let (ox, _) = crate::sprite::frame_origin(
                    species,
                    pet.x,
                    pet.y,
                    frame_w as u32,
                    frame_h as u32,
                    pet.facing_left,
                );
                assert_inside_desktop(pet.x, pet_w, 0, 400);
                assert!(
                    ox >= 0 && ox + frame_w <= 400,
                    "Leclerc car frame [{ox}, {}) left desktop [0, 400)",
                    ox + frame_w
                );
            }
            if saw_drive && pet.facing_left {
                turned = true;
                break;
            }
        }
        assert!(saw_drive, "Leclerc must drive rightwards");
        assert!(turned, "Leclerc must turn at the right desktop edge");
    }

    #[test]
    fn monitor_change_keeps_the_full_box_inside_a_negative_origin_secondary() {
        let old = [monitor(-1920, 0, 1040)];
        let new = [monitor(-1280, 0, 1040)];
        let adjustment = adjust_for_monitors(&old, &new, -100, 912, 128, 128, false);
        assert_eq!(
            adjustment,
            MonitorAdjustment {
                x: -128,
                y: 912,
                falling: false,
                changed: true,
            }
        );
    }

    #[test]
    fn fall_accelerates_and_caps_at_terminal_velocity() {
        let first = step_fall(10, 100, 0, 48, 5000);
        assert_eq!(
            first,
            FallStep {
                x: 10,
                y: 100 + GRAVITY_ACCEL,
                vy: GRAVITY_ACCEL,
                landed: false,
            }
        );
        let second = step_fall(10, first.y, first.vy, 48, 5000);
        let expected_vy = (GRAVITY_ACCEL * 2).min(TERMINAL_VELOCITY);
        assert_eq!(second.vy, expected_vy);
        assert_eq!(second.y, first.y + expected_vy);
        assert!(!second.landed);

        let capped = step_fall(10, 100, TERMINAL_VELOCITY, 48, 5000);
        assert_eq!(capped.vy, TERMINAL_VELOCITY);
        assert_eq!(capped.y, 100 + TERMINAL_VELOCITY);
        assert!(!capped.landed);
    }

    #[test]
    fn fall_lands_exactly_on_floor_without_overshoot() {
        let floor_y = 1040;
        let pet_h = 48;
        let resting_y = floor_y - pet_h;
        let start_y = resting_y - 3;
        let landed = step_fall(50, start_y, 20, pet_h, floor_y);
        assert!(landed.landed);
        assert_eq!(landed.y, resting_y);
        assert_eq!(landed.y + pet_h, floor_y);
        assert_eq!(landed.vy, 0);

        let at_floor = step_fall(50, resting_y, 0, pet_h, floor_y);
        assert!(at_floor.landed);
        assert_eq!(at_floor.y, resting_y);
        assert_eq!(at_floor.vy, 0);
    }

    #[test]
    fn resolve_floor_picks_monitor_under_pet_and_clamps_outside_spans() {
        let monitors = [monitor(0, 1000, 1000), monitor(1000, 2000, 1080)];
        assert_eq!(resolve_floor(&monitors, 200, 48), Some((200, 1000)));
        assert_eq!(resolve_floor(&monitors, 1500, 48), Some((1500, 1080)));
        assert_eq!(resolve_floor(&monitors, 3000, 48), Some((1952, 1080)));
        assert_eq!(resolve_floor(&monitors, -3000, 48), Some((0, 1000)));
    }

    #[test]
    fn monitor_change_snaps_pet_below_new_floor_up() {
        let old = [monitor(0, 1920, 1040)];
        let new = [monitor(0, 1920, 1000)];
        let adjustment = adjust_for_monitors(&old, &new, 100, 992, 48, 48, false);
        assert_eq!(
            adjustment,
            MonitorAdjustment {
                x: 100,
                y: 952,
                falling: false,
                changed: true,
            }
        );

        let mut pet = Pet::new(100, 992, Species::Cat, 42, false);
        pet.adjust_to_monitors(&old, &new, 48, 48);
        assert_eq!((pet.x, pet.y), (100, 952));
        assert_ne!(pet.state(), BehaviorState::Falling);
        for _ in 0..50 {
            pet.advance(&new, 48, 48);
        }
        assert_eq!(
            pet.y + 48,
            1000,
            "stays on the new floor, never falls through"
        );
    }

    #[test]
    fn monitor_change_makes_pet_above_new_floor_fall() {
        let old = [monitor(0, 1920, 1000)];
        let new = [monitor(0, 1920, 1080)];
        let adjustment = adjust_for_monitors(&old, &new, 100, 952, 48, 48, false);
        assert_eq!(
            adjustment,
            MonitorAdjustment {
                x: 100,
                y: 952,
                falling: true,
                changed: true,
            }
        );

        let mut pet = Pet::new(100, 952, Species::Cat, 42, false);
        pet.adjust_to_monitors(&old, &new, 48, 48);
        assert_eq!(pet.state(), BehaviorState::Falling);
        for _ in 0..200 {
            pet.advance(&new, 48, 48);
            if pet.state() == BehaviorState::Idle {
                break;
            }
        }
        assert_eq!(pet.state(), BehaviorState::Idle);
        assert_eq!(pet.y + 48, 1080);
    }

    #[test]
    fn monitor_change_clamps_pet_from_removed_monitor_to_nearest() {
        let old = [monitor(0, 1920, 1040)];
        let new = [monitor(0, 1000, 1040)];
        let adjustment = adjust_for_monitors(&old, &new, 1500, 992, 48, 48, false);
        assert_eq!(
            adjustment,
            MonitorAdjustment {
                x: 952,
                y: 992,
                falling: false,
                changed: true,
            }
        );

        let mut pet = Pet::new(1500, 992, Species::Cat, 42, false);
        pet.adjust_to_monitors(&old, &new, 48, 48);
        assert_eq!((pet.x, pet.y), (952, 992));
    }

    #[test]
    fn monitor_change_leaves_dragged_pet_untouched() {
        let old = [monitor(0, 1920, 1040)];
        let new = [monitor(0, 1920, 1000)];
        let adjustment = adjust_for_monitors(&old, &new, 100, 992, 48, 48, true);
        assert_eq!(
            adjustment,
            MonitorAdjustment {
                x: 100,
                y: 992,
                falling: false,
                changed: false,
            }
        );

        let mut pet = Pet::new(100, 992, Species::Cat, 42, false);
        pet.begin_drag(100, 992);
        pet.adjust_to_monitors(&old, &new, 48, 48);
        assert_eq!(pet.state(), BehaviorState::Dragged);
        assert_eq!((pet.x, pet.y), (100, 992));
        pet.release_drag(&new, 48, 48);
        for _ in 0..200 {
            pet.advance(&new, 48, 48);
            if pet.state() == BehaviorState::Idle {
                break;
            }
        }
        assert_eq!(pet.y + 48, 1000, "released pet lands on the updated floor");
    }

    #[test]
    fn identical_monitor_lists_leave_pet_unchanged() {
        let monitors = [monitor(0, 1920, 1040)];
        let adjustment = adjust_for_monitors(&monitors, &monitors, 100, 200, 48, 48, false);
        assert_eq!(
            adjustment,
            MonitorAdjustment {
                x: 100,
                y: 200,
                falling: false,
                changed: false,
            }
        );
    }

    #[test]
    fn drag_keeps_grab_offset_and_pauses_behavior_timer() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(100, 992, Species::Cat, 42, false);
        pet.advance(&monitors, 48, 48);
        let offset = drag_offset(pet.x, pet.y, 110, 1000);
        assert_eq!(offset, (-10, -8));
        assert_eq!(dragged_position(200, 500, offset), (190, 492));

        pet.begin_drag(110, 1000);
        assert_eq!(pet.state(), BehaviorState::Dragged);
        let remaining = pet.behavior.ticks_remaining();
        pet.drag_to(200, 500);
        assert_eq!((pet.x, pet.y), (190, 492));
        for _ in 0..50 {
            pet.advance(&monitors, 48, 48);
        }
        assert_eq!(pet.state(), BehaviorState::Dragged);
        assert_eq!((pet.x, pet.y), (190, 492));
        assert_eq!(pet.behavior.ticks_remaining(), remaining);
    }

    #[test]
    fn drag_release_falls_to_floor_and_returns_to_idle() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(100, 992, Species::Cat, 42, false);
        pet.begin_drag(100, 992);
        pet.drag_to(500, 400);
        pet.release_drag(&monitors, 48, 48);
        assert_eq!(pet.state(), BehaviorState::Falling);
        assert_eq!(pet.x, 500);
        for _ in 0..200 {
            pet.advance(&monitors, 48, 48);
            if pet.state() == BehaviorState::Idle {
                break;
            }
        }
        assert_eq!(pet.state(), BehaviorState::Idle);
        assert_eq!(pet.y + 48, 1040);
        assert_eq!(pet.vy, 0);
    }

    #[test]
    fn release_outside_monitors_clamps_to_nearest_monitor_floor() {
        let monitors = [monitor(0, 1000, 1000), monitor(1000, 2000, 1080)];
        let mut pet = Pet::new(2500, 200, Species::Cat, 42, false);
        pet.begin_drag(2500, 200);
        pet.release_drag(&monitors, 48, 48);
        assert_eq!(pet.state(), BehaviorState::Falling);
        assert_eq!(pet.x, 1952);
        for _ in 0..200 {
            pet.advance(&monitors, 48, 48);
            if pet.state() == BehaviorState::Idle {
                break;
            }
        }
        assert_eq!(pet.state(), BehaviorState::Idle);
        assert_eq!(pet.y + 48, 1080);
    }

    #[test]
    fn pet_spawned_above_floor_falls_to_floor() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 200, Species::Cat, 42, false);
        pet.advance(&monitors, 48, 48);
        assert_eq!(pet.state(), BehaviorState::Falling);
        assert!(pet.y > 200);
        for _ in 0..200 {
            pet.advance(&monitors, 48, 48);
            if pet.state() == BehaviorState::Idle {
                break;
            }
        }
        assert_eq!(pet.state(), BehaviorState::Idle);
        assert_eq!(pet.y + 48, 1040);
    }

    #[test]
    fn walking_off_a_ledge_enters_falling() {
        let monitors = [monitor(0, 1000, 1000), monitor(1000, 2000, 1080)];
        let mut pet = Pet::new(973, 952, Species::Cat, 42, false);
        let mut fell = false;
        for _ in 0..140 {
            pet.advance(&monitors, 48, 48);
            if pet.state() == BehaviorState::Falling {
                fell = true;
                break;
            }
        }
        assert!(fell, "walking over a lower floor must start falling");
        for _ in 0..200 {
            pet.advance(&monitors, 48, 48);
            if pet.state() == BehaviorState::Idle {
                break;
            }
        }
        assert_eq!(pet.state(), BehaviorState::Idle);
        assert_eq!(pet.y + 48, 1080);
    }

    fn seed_reaching(species: Species, target: BehaviorState) -> u64 {
        for seed in 1..=5000u64 {
            let mut behavior = Behavior::new(species, seed);
            for _ in 0..6000 {
                if behavior.tick() == Some(target) {
                    return seed;
                }
            }
        }
        panic!("no seed reached {target:?} for {species:?}");
    }

    #[test]
    fn zoro_lost_stops_then_turns_around_and_walks_the_other_way() {
        let monitors = [monitor(0, 1920, 1040)];
        let pet_h = Species::Zoro.canvas_size().1 as i32 * Species::Zoro.scale() as i32;
        let seed = seed_reaching(Species::Zoro, BehaviorState::Lost);
        let mut pet = Pet::new(900, 1040 - pet_h, Species::Zoro, seed, false);
        let mut entered_lost = false;
        for _ in 0..6000 {
            pet.advance(&monitors, 128, 128);
            if pet.state() == BehaviorState::Lost {
                entered_lost = true;
                break;
            }
        }
        assert!(entered_lost, "Zoro must enter Lost");
        let lost_x = pet.x;
        let before_facing = pet.facing_left;
        let mut saw_walk = false;
        for _ in 0..400 {
            pet.advance(&monitors, 128, 128);
            if pet.state() == BehaviorState::Lost {
                assert_eq!(pet.x, lost_x, "Zoro stops while looking around");
            }
            if pet.state() == BehaviorState::Walk {
                saw_walk = true;
                break;
            }
        }
        assert!(saw_walk, "Lost must lead back to Walk");
        assert_eq!(pet.facing_left, !before_facing, "Zoro turns around");
        let walk_x = pet.x;
        let direction = if pet.facing_left { -1 } else { 1 };
        for _ in 0..5 {
            pet.advance(&monitors, 128, 128);
        }
        let moved = pet.x - walk_x;
        assert!(
            moved * direction > 0,
            "Zoro must walk the other way after turning: moved {moved}, direction {direction}"
        );
    }

    #[test]
    fn luffy_jump_for_joy_keeps_feet_anchored_to_the_floor() {
        let monitors = [monitor(0, 1920, 1040)];
        let pet_h = Species::Luffy.canvas_size().1 as i32 * Species::Luffy.scale() as i32;
        let seed = seed_reaching(Species::Luffy, BehaviorState::JumpForJoy);
        let mut pet = Pet::new(500, 1040 - pet_h, Species::Luffy, seed, false);
        let mut anchor_x = None;
        let mut saw_jump = false;
        for _ in 0..6000 {
            pet.advance(&monitors, 128, 128);
            let state = pet.state();
            if state == BehaviorState::JumpForJoy {
                saw_jump = true;
                let x = *anchor_x.get_or_insert(pet.x);
                assert_eq!(pet.x, x, "no horizontal drift while jumping");
                assert_eq!(pet.y + pet_h, 1040, "hop stays anchored on the floor");
            } else if saw_jump {
                assert_eq!(pet.y + pet_h, 1040, "on the floor after landing");
                if state != BehaviorState::Walk {
                    assert_eq!(
                        pet.x,
                        anchor_x.expect("anchor"),
                        "still in place after landing"
                    );
                }
                break;
            }
        }
        assert!(saw_jump, "Luffy must jump for joy");
    }

    #[test]
    fn wide_frame_drag_keeps_the_body_under_the_cursor() {
        let scale = Species::Luffy.scale();
        let (base_w, base_h) = Species::Luffy.canvas_size();
        let wide = crate::sprite::frames_for(Species::Luffy, BehaviorState::GomuPistol)
            .into_iter()
            .max_by_key(|frame| frame.width())
            .expect("gomu pistol frame");
        assert!(wide.width() > base_w);
        // Only opaque pixels accept the drag: the punch row is opaque out to
        // the fist, then transparent again for the click-through area.
        let row = 38;
        let rightmost = (0..wide.width())
            .rev()
            .find(|&x| wide.pixel(x, row).a == 255)
            .expect("opaque arm pixel");
        assert!(rightmost > base_w);
        assert_eq!(wide.pixel(rightmost + 1, row).a, 0);
        let torso = wide.pixel(32, 40);
        assert_eq!(torso.a, 255, "torso must stay clickable");

        let mut pet = Pet::new(100, 900, Species::Luffy, 42, false);
        pet.begin_drag(110, 905);
        pet.drag_to(300, 500);
        assert_eq!((pet.x, pet.y), (290, 495));
        for facing_left in [false, true] {
            let (ox, oy) = crate::sprite::frame_origin(
                Species::Luffy,
                pet.x,
                pet.y,
                wide.width() * scale,
                wide.height() * scale,
                facing_left,
            );
            let anchor_x = if facing_left {
                (wide.width() * scale) as i32 - (base_w * scale) as i32 / 2
            } else {
                (base_w * scale) as i32 / 2
            };
            let anchor = (ox + anchor_x, oy + (wide.height() * scale) as i32);
            assert_eq!(
                anchor,
                (
                    pet.x + (base_w * scale) as i32 / 2,
                    pet.y + (base_h * scale) as i32
                ),
                "wide frame must keep the body anchored (facing_left={facing_left})"
            );
        }
    }

    #[test]
    fn leclerc_drives_rightwards_and_walks_leftwards() {
        assert_eq!(DRIVE_SPEED_PX_PER_TICK, 5);
        assert_eq!(DRIVE_SPEED_PX_PER_TICK * 2, WALK_SPEED_PX_PER_TICK * 5);
        let monitors = [monitor(0, 6000, 1040)];
        let (base_w, base_h) = Species::Leclerc.canvas_size();
        let scale = Species::Leclerc.scale();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let mut saw_drive = false;
        let mut saw_walk = false;
        let mut saw_celebrate = false;
        for seed in 1..=8u64 {
            let mut pet = Pet::new(
                2000,
                1040 - pet_h,
                Species::Leclerc,
                seed * 7919,
                seed % 2 == 0,
            );
            for _ in 0..6000 {
                let before_x = pet.x;
                let before_state = pet.state();
                pet.advance(&monitors, pet_w, pet_h);
                let dx = pet.x - before_x;
                let state = pet.state();
                if state == BehaviorState::Drive {
                    assert!(!pet.facing_left, "Drive only moves rightwards");
                    saw_drive = true;
                }
                if state == BehaviorState::Walk {
                    assert!(pet.facing_left, "Walk only moves leftwards");
                    saw_walk = true;
                }
                if dx > 0 {
                    assert_eq!(state, BehaviorState::Drive, "rightward movement is Drive");
                    assert_eq!(dx, DRIVE_SPEED_PX_PER_TICK, "Drive moves faster");
                }
                if dx < 0 {
                    assert_eq!(state, BehaviorState::Walk, "leftward movement is Walk");
                    assert_eq!(dx, -WALK_SPEED_PX_PER_TICK);
                    assert!(!pet.facing_left || dx < 0);
                }
                if state == BehaviorState::Celebrate && before_state != BehaviorState::Celebrate {
                    assert!(
                        matches!(
                            before_state,
                            BehaviorState::Idle | BehaviorState::Walk | BehaviorState::Drive
                        ),
                        "Celebrate must start from the walk/pause loop, came from {before_state:?}"
                    );
                    if before_state == BehaviorState::Walk {
                        assert!(pet.facing_left);
                    }
                    if before_state == BehaviorState::Drive {
                        assert!(!pet.facing_left);
                    }
                    saw_celebrate = true;
                }
            }
        }
        assert!(saw_drive, "Leclerc must drive rightwards");
        assert!(saw_walk, "Leclerc must walk leftwards");
        assert!(saw_celebrate, "Leclerc must celebrate");
    }

    #[test]
    fn leclerc_switches_between_drive_and_walk_when_turning_at_edges() {
        let monitors = [monitor(0, 400, 1040)];
        let (base_w, base_h) = Species::Leclerc.canvas_size();
        let scale = Species::Leclerc.scale();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let seed = 42;
        let mut pet = Pet::new(240, 1040 - pet_h, Species::Leclerc, seed, false);
        let mut turned_right = None;
        let mut entered_drive = false;
        for _ in 0..10_000 {
            let before_facing = pet.facing_left;
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() == BehaviorState::Drive {
                entered_drive = true;
            }
            if entered_drive && !before_facing && pet.facing_left {
                turned_right = Some(pet.state());
                break;
            }
        }
        assert!(entered_drive, "Leclerc must drive rightwards first");
        assert_eq!(
            turned_right,
            Some(BehaviorState::Walk),
            "turning at the right edge switches Drive into Walk"
        );
        let mut turned_left = None;
        for _ in 0..10_000 {
            let before_facing = pet.facing_left;
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() == BehaviorState::Walk {
                assert!(pet.facing_left);
            }
            if before_facing && !pet.facing_left {
                turned_left = Some(pet.state());
                break;
            }
        }
        assert_eq!(
            turned_left,
            Some(BehaviorState::Drive),
            "turning at the left edge switches Walk into Drive"
        );
    }

    #[test]
    fn shambles_target_stays_within_a_monitor_span_and_its_floor() {
        let monitors = [monitor(0, 1000, 1000), monitor(1100, 2000, 1080)];
        let pet_w = 128;
        let pet_h = 128;
        for x in [100, 400, 850, 1100, 1500, 1850, 3000, -500] {
            for delta in [-160, -64, 48, 96, 160] {
                let (new_x, new_y) =
                    shambles_target(&monitors, x, pet_w, pet_h, delta).expect("shambles target");
                let (clamped_x, floor) = resolve_floor(&monitors, new_x, pet_w).unwrap();
                assert_eq!(clamped_x, new_x, "relocated pet off the desktop span");
                assert_eq!(new_y + pet_h, floor, "relocated pet must rest on the floor");
                let center = new_x + pet_w / 2;
                assert!(
                    monitors
                        .iter()
                        .any(|m| center >= m.work.left && center < m.work.right),
                    "center {center} outside every monitor"
                );
            }
        }
    }

    #[test]
    fn law_shambles_relocates_on_the_vanish_frame_only() {
        let monitors = [monitor(0, 1600, 1040)];
        let (base_w, base_h) = Species::Law.canvas_size();
        let scale = Species::Law.scale();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let seed = seed_reaching(Species::Law, BehaviorState::Shambles);
        let mut pet = Pet::new(600, 1040 - pet_h, Species::Law, seed, false);
        let frames = crate::sprite::frames_for(Species::Law, BehaviorState::Shambles);
        let frame_count = frames.len();
        let opaque = |index: usize| {
            let frame = &frames[index];
            let mut count = 0usize;
            for y in 0..frame.height() {
                for x in 0..frame.width() {
                    if frame.pixel(x, y).a == 255 {
                        count += 1;
                    }
                }
            }
            count
        };
        let mut saw_shambles = false;
        let mut old_x = 0i32;
        let mut new_x = 0i32;
        let mut relocation_tick = None;
        let mut relocation_frame = None;
        let mut records: Vec<(u32, usize, i32)> = Vec::new();
        for _ in 0..20_000 {
            let before_state = pet.state();
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() == BehaviorState::Shambles {
                pet.update_frame(frame_count);
                if before_state != BehaviorState::Shambles {
                    saw_shambles = true;
                    old_x = pet.x;
                }
                let tick_in_state = pet.state_ticks;
                records.push((tick_in_state, pet.frame, pet.x));
                if pet.x != old_x && relocation_tick.is_none() {
                    relocation_tick = Some(tick_in_state);
                    relocation_frame = Some(pet.frame);
                    new_x = pet.x;
                }
            } else if saw_shambles {
                break;
            }
        }
        assert!(saw_shambles, "Law must enter Shambles");
        let tick = relocation_tick.expect("Shambles must relocate");
        let frame = relocation_frame.expect("relocation frame");
        assert_eq!(tick, SHAMBLES_REAPPEAR_TICK);
        assert_eq!(
            frame, SHAMBLES_VANISH_FRAME,
            "relocation must show the vanish frame"
        );
        assert!(
            opaque(frame) < opaque(0) && opaque(frame) < opaque(4),
            "vanish frame must be much emptier than the visible frames"
        );
        assert_ne!(new_x, old_x);
        for &(state_tick, shown_frame, x) in &records {
            if state_tick < tick {
                assert_eq!(x, old_x, "tick {state_tick} must stay at the old spot");
                assert!(
                    shown_frame <= SHAMBLES_VANISH_FRAME,
                    "tick {state_tick} cannot skip past the vanish frame"
                );
            } else if state_tick > tick {
                assert_eq!(x, new_x, "tick {state_tick} must stay at the new spot");
            }
        }
        let at = |wanted: u32| {
            records
                .iter()
                .find(|&&(state_tick, _, _)| state_tick == wanted)
                .unwrap_or_else(|| panic!("missing Shambles tick {wanted}"))
        };
        let before = at(tick - 1);
        let on = at(tick);
        let after = at(tick + 1);
        assert_eq!(
            (before.1, on.1, after.1),
            (
                SHAMBLES_VANISH_FRAME,
                SHAMBLES_VANISH_FRAME,
                SHAMBLES_VANISH_FRAME
            ),
            "ticks before, on and after the relocation must all show the vanish frame"
        );
        assert_eq!(before.2, old_x, "tick before relocation stays at old spot");
        assert_eq!(on.2, new_x, "relocation tick is already at the new spot");
        assert_eq!(after.2, new_x, "tick after relocation stays at new spot");
        let first_tick = records[0].0;
        assert_eq!(first_tick, 0, "state clock starts at zero on entry");
        assert_eq!(records[0].1, 0, "Shambles always starts on the cast flash");
        let visible_frames: Vec<usize> = records
            .iter()
            .filter(|&&(state_tick, _, _)| state_tick < tick)
            .map(|&(_, shown_frame, _)| shown_frame)
            .collect();
        assert!(
            visible_frames.windows(2).all(|pair| pair[0] <= pair[1]),
            "fade-out frames must only advance with the state clock: {visible_frames:?}"
        );
    }

    #[test]
    fn law_shambles_relocates_along_the_floor_once_per_state() {
        let monitors = [monitor(0, 1600, 1040), monitor(1600, 2600, 1000)];
        let (base_w, base_h) = Species::Law.canvas_size();
        let scale = Species::Law.scale();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let seed = seed_reaching(Species::Law, BehaviorState::Shambles);
        let mut pet = Pet::new(600, 1040 - pet_h, Species::Law, seed, false);
        let mut shambles_entries = 0u32;
        let mut relocations = 0u32;
        let mut in_shambles = false;
        let mut shambles_x = 0i32;
        for _ in 0..20_000 {
            let before_state = pet.state();
            let before_x = pet.x;
            pet.advance(&monitors, pet_w, pet_h);
            let state = pet.state();
            if state == BehaviorState::Shambles {
                if before_state != BehaviorState::Shambles {
                    shambles_entries += 1;
                    in_shambles = false;
                    shambles_x = pet.x;
                }
                let (clamped_x, floor) = resolve_floor(&monitors, pet.x, pet_w).unwrap();
                assert_eq!(clamped_x, pet.x, "Shambles teleported off the desktop");
                assert_eq!(
                    pet.y + pet_h,
                    floor,
                    "Shambles must keep the pet on a valid floor"
                );
                if pet.x != before_x {
                    assert!(!in_shambles, "Shambles must relocate only once per state");
                    let moved = (pet.x - before_x).abs();
                    assert!(
                        moved > 0 && moved <= 160,
                        "relocation must be a short distance, moved {moved}"
                    );
                    assert_ne!(pet.x, shambles_x);
                    in_shambles = true;
                    relocations += 1;
                }
            } else {
                assert!(
                    !matches!(state, BehaviorState::Room | BehaviorState::LeanOnSword)
                        || pet.x == before_x
                );
            }
        }
        assert!(shambles_entries > 0, "Law must use Shambles");
        assert!(relocations > 0, "Shambles must relocate the pet");
    }

    #[test]
    fn animation_frame_covers_every_state() {
        for state in BehaviorState::ALL {
            for tick in 0..200 {
                assert!(animation_frame(state, tick, 3) < 3, "{state:?} tick {tick}");
                assert_eq!(animation_frame(state, tick, 0), 0);
            }
        }
    }
    #[test]
    fn duck_never_moves_or_falls_over_a_long_simulation_without_drag() {
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let mut pet = Pet::new(400, 200, Species::Duck, 42, false);
        // Even spawned away from the floor, the duck stays exactly there.
        assert_eq!((pet.x, pet.y), (400, 200));
        for step in 0..60_000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_eq!(
                (pet.x, pet.y),
                (400, 200),
                "duck moved at step {step} in state {:?}",
                pet.state()
            );
            assert!(
                !matches!(
                    pet.state(),
                    BehaviorState::Walk
                        | BehaviorState::Falling
                        | BehaviorState::Sit
                        | BehaviorState::Sleep
                ),
                "duck entered {:?} at step {step}",
                pet.state()
            );
            let state = pet.state();
            assert!(BehaviorState::DUCK_STATES.contains(&state), "{state:?}");
        }
    }

    #[test]
    fn duck_drop_stays_where_dropped_without_falling_and_clamps_to_work_area() {
        let monitors = [monitor(301, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let mut pet = Pet::new(400, 600, Species::Duck, 42, false);
        pet.begin_drag(400, 600);
        pet.drag_to(600, 300);
        assert_eq!((pet.x, pet.y), (600, 300));
        pet.release_drag(&monitors, pet_w, pet_h);
        assert_ne!(pet.state(), BehaviorState::Falling);
        assert_eq!((pet.x, pet.y), (600, 300), "stays exactly where dropped");
        for _ in 0..3000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_ne!(pet.state(), BehaviorState::Falling);
            assert_eq!((pet.x, pet.y), (600, 300));
        }
        // Dropping outside the work area clamps into the nearest work area.
        pet.begin_drag(pet.x, pet.y);
        pet.drag_to(5000, -400);
        pet.release_drag(&monitors, pet_w, pet_h);
        assert_ne!(pet.state(), BehaviorState::Falling);
        let work = monitors[0].work;
        assert!(
            pet.x >= work.left && pet.x + pet_w <= work.right,
            "x {}",
            pet.x
        );
        assert!(
            pet.y >= work.top && pet.y + pet_h <= work.bottom,
            "y {}",
            pet.y
        );
        let dropped = (pet.x, pet.y);
        for _ in 0..1000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_eq!((pet.x, pet.y), dropped);
            assert_ne!(pet.state(), BehaviorState::Falling);
        }
    }

    #[test]
    fn duck_click_without_drag_squashes_with_quack_bubble_and_returns_to_idle() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 500, Species::Duck, 42, false);
        pet.begin_drag(510, 510);
        pet.release_drag(&monitors, 128, 128);
        assert_eq!(
            pet.state(),
            BehaviorState::Squash,
            "click without drag starts the squash animation"
        );
        assert_eq!((pet.x, pet.y), (500, 500), "click keeps the duck in place");
        let squash_frames = crate::sprite::frames_for(Species::Duck, BehaviorState::Squash);
        assert!(!squash_frames.is_empty());
        assert!(squash_frames.iter().all(crate::sprite::Sprite::has_overlay));
        let mut returned_to_idle = false;
        for _ in 0..600 {
            pet.advance(&monitors, 128, 128);
            assert_eq!((pet.x, pet.y), (500, 500));
            assert_ne!(pet.state(), BehaviorState::Falling);
            if pet.state() == BehaviorState::Idle {
                returned_to_idle = true;
                break;
            }
        }
        assert!(returned_to_idle, "squash animation must return to Idle");
    }

    #[test]
    fn duck_pending_reminder_holds_attention_and_blocks_gestures_and_phrases() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 500, Species::Duck, 42, false);
        pet.set_reminder_pending(true);
        for step in 0..6000 {
            pet.advance(&monitors, 128, 128);
            assert_eq!(
                pet.state(),
                BehaviorState::DuckReminder,
                "step {step}: a pending reminder suppresses ordinary gestures"
            );
            pet.update_frame(4);
            assert!(pet.frame < 4);
        }
        // Acknowledged: ordinary gestures come back.
        pet.set_reminder_pending(false);
        let mut saw_ordinary_gesture = false;
        for _ in 0..4000 {
            pet.advance(&monitors, 128, 128);
            assert_ne!(pet.state(), BehaviorState::DuckReminder);
            if matches!(
                pet.state(),
                BehaviorState::HeadTilt
                    | BehaviorState::Nod
                    | BehaviorState::Preen
                    | BehaviorState::Quack
                    | BehaviorState::DuckThink
            ) {
                saw_ordinary_gesture = true;
                break;
            }
        }
        assert!(
            saw_ordinary_gesture,
            "the duck must resume its ordinary gestures after the reminder is acknowledged"
        );
    }

    #[test]
    fn duck_cancel_without_drag_is_not_a_click_and_keeps_the_reminder_pending() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 500, Species::Duck, 42, false);
        pet.set_reminder_pending(true);
        pet.advance(&monitors, 128, 128);
        assert_eq!(pet.state(), BehaviorState::DuckReminder);
        pet.begin_drag(500, 500);
        pet.cancel_drag(&monitors, 128, 128);
        assert_ne!(
            pet.state(),
            BehaviorState::Squash,
            "losing pointer capture without a button-up is not a click"
        );
        assert_eq!((pet.x, pet.y), (500, 500));
        pet.set_reminder_pending(true);
        pet.advance(&monitors, 128, 128);
        assert_eq!(
            pet.state(),
            BehaviorState::DuckReminder,
            "a cancelled drag does not acknowledge the reminder"
        );
    }

    #[test]
    fn duck_pending_reminder_still_drags_and_returns_to_the_reminder_after_drop() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 500, Species::Duck, 42, false);
        pet.set_reminder_pending(true);
        pet.advance(&monitors, 128, 128);
        assert_eq!(pet.state(), BehaviorState::DuckReminder);
        pet.begin_drag(500, 500);
        assert_eq!(pet.state(), BehaviorState::Dragged, "dragging still works");
        pet.drag_to(640, 360);
        let clicked = pet.release_drag(&monitors, 128, 128);
        assert!(!clicked, "a drag is not a click");
        assert_eq!((pet.x, pet.y), (640, 360), "duck stays where dropped");
        pet.set_reminder_pending(true);
        pet.advance(&monitors, 128, 128);
        assert_eq!(
            pet.state(),
            BehaviorState::DuckReminder,
            "the reminder comes back after the drag"
        );
    }

    #[test]
    fn duck_click_while_a_reminder_is_pending_reports_the_click_and_squashes() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 500, Species::Duck, 42, false);
        pet.set_reminder_pending(true);
        pet.advance(&monitors, 128, 128);
        pet.begin_drag(510, 510);
        let clicked = pet.release_drag(&monitors, 128, 128);
        assert!(clicked, "a click without drag acknowledges the reminder");
        assert_eq!(
            pet.state(),
            BehaviorState::Squash,
            "a squash with ¡Cuac! plays as the acknowledgement confirmation"
        );
        pet.set_reminder_pending(false);
        let mut returned_to_idle = false;
        for _ in 0..600 {
            pet.advance(&monitors, 128, 128);
            assert_ne!(pet.state(), BehaviorState::DuckReminder);
            if pet.state() == BehaviorState::Idle {
                returned_to_idle = true;
                break;
            }
        }
        assert!(
            returned_to_idle,
            "the acknowledgement squash returns to Idle"
        );
    }

    #[test]
    fn duck_monitor_change_clamps_in_place_without_falling() {
        let old = [monitor(0, 1920, 700)];
        let new = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(300, 600, Species::Duck, 42, false);
        pet.adjust_to_monitors(&old, &new, 128, 128);
        assert_ne!(pet.state(), BehaviorState::Falling);
        assert_eq!((pet.x, pet.y), (300, 600), "still inside the new work area");
        for _ in 0..100 {
            pet.advance(&new, 128, 128);
            assert_eq!((pet.x, pet.y), (300, 600));
        }
    }

    fn every_species() -> [Species; 18] {
        [
            Species::Cat,
            Species::Dog,
            Species::Cow,
            Species::Horse,
            Species::Chicken,
            Species::Luffy,
            Species::Zoro,
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
            Species::Duck,
            Species::Ace,
            Species::Spiderman,
            Species::Arbolito,
            Species::Asta,
        ]
    }

    fn one_shot_states(species: Species) -> &'static [BehaviorState] {
        use BehaviorState::*;
        match species {
            Species::Luffy => &[GomuPistol, JumpForJoy],
            Species::Zoro => &[SwordTraining, Lost, DrinkSake],
            Species::Sanji => &[DiableJambe],
            Species::Law => &[Shambles],
            Species::Messi => &[Shot],
            Species::Cristiano => &[FreeKickStance, Shot, Siuuu],
            Species::Leclerc => &[Celebrate],
            Species::Ace => &[Hiken, HatBow],
            Species::Spiderman => &[Pose, WebShoot],
            Species::Asta => &[AstaSlash, AstaBlackForm, AstaShout],
            _ => &[],
        }
    }

    /// Simulates a real `Pet` until it enters `target` at global tick >= 1000
    /// and records `(state_ticks, displayed_frame)` for every tick it stays.
    fn record_state_frames(
        species: Species,
        target: BehaviorState,
        frame_count: usize,
        min_global_tick: u32,
        stop_after_first: bool,
    ) -> Vec<(u32, usize)> {
        let monitors = [monitor(0, 6000, 1040)];
        let scale = species.scale();
        let (base_w, base_h) = species.canvas_size();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let facing_left = species == Species::Leclerc && target == BehaviorState::Walk;
        let seed = if species == Species::Leclerc && target == BehaviorState::Drive {
            seed_reaching(species, BehaviorState::Walk)
        } else {
            seed_reaching(species, target)
        };
        let mut pet = Pet::new(2500, 1040 - pet_h, species, seed, facing_left);
        let mut previous = pet.state();
        let mut recording = false;
        let mut records = Vec::new();
        for _ in 0..60_000 {
            pet.advance(&monitors, pet_w, pet_h);
            let entered = previous != pet.state() && pet.state() == target;
            pet.update_frame(frame_count);
            if entered && pet.tick >= min_global_tick {
                recording = true;
            }
            if recording {
                if pet.state() == target {
                    records.push((pet.state_ticks, pet.frame));
                    if stop_after_first {
                        break;
                    }
                } else {
                    break;
                }
            }
            previous = pet.state();
        }
        assert!(
            recording,
            "{species:?} never entered {target:?} at global tick >= {min_global_tick}"
        );
        records
    }

    fn assert_oneshot_records(
        label: &str,
        frame_count: usize,
        records: &[(u32, usize)],
        duration: (u32, u32),
    ) {
        assert!(!records.is_empty(), "{label}: no frames recorded");
        assert_eq!(
            records[0],
            (0, 0),
            "{label}: must start on state tick 0 and frame 0, got {:?}",
            records.first()
        );
        let frames: Vec<usize> = records.iter().map(|&(_, frame)| frame).collect();
        assert!(
            frames.windows(2).all(|pair| pair[0] <= pair[1]),
            "{label}: one-shot must never loop back: {frames:?}"
        );
        let mut seen = vec![false; frame_count];
        for &frame in &frames {
            seen[frame] = true;
        }
        assert!(
            seen.iter().all(|&visited| visited),
            "{label}: must visit every frame 0..{frame_count}: {frames:?}"
        );
        assert_eq!(
            frames.last().copied(),
            Some(frame_count - 1),
            "{label}: must end on its final pose: {frames:?}"
        );
        assert!(
            (duration.0 as usize..=duration.1 as usize).contains(&records.len()),
            "{label}: lasted {} ticks, expected {}..={} (frames: {frames:?})",
            records.len(),
            duration.0,
            duration.1
        );
    }

    #[test]
    fn every_oneshot_gesture_plays_once_from_frame_zero_to_its_last_frame() {
        for species in every_species() {
            for &state in one_shot_states(species) {
                let frame_count = crate::sprite::frames_for(species, state).len();
                assert!(
                    frame_count >= 2,
                    "{species:?} {state:?} needs animation frames"
                );
                let records = record_state_frames(species, state, frame_count, 1000, false);
                let label = format!("{species:?} {state:?}");
                assert_oneshot_records(&label, frame_count, &records, state.duration_range());
            }
        }

        // The duck squash is input-driven: enter it with a click at a large
        // global tick and verify the whole one-shot plays once.
        let frame_count = crate::sprite::frames_for(Species::Duck, BehaviorState::Squash).len();
        assert_eq!(frame_count, 4, "Squash must keep its four poses");
        let monitors = [monitor(0, 6000, 1040)];
        let mut pet = Pet::new(500, 500, Species::Duck, 42, false);
        for _ in 0..1100 {
            pet.advance(&monitors, 128, 128);
        }
        assert!(pet.tick >= 1000, "click must happen at a large global tick");
        let (px, py) = (pet.x, pet.y);
        pet.begin_drag(px + 10, py + 10);
        assert!(pet.release_drag(&monitors, 128, 128), "click must squash");
        assert_eq!(pet.state(), BehaviorState::Squash);
        pet.update_frame(frame_count);
        let mut records = vec![(pet.state_ticks, pet.frame)];
        for _ in 0..1000 {
            if pet.state() != BehaviorState::Squash {
                break;
            }
            pet.advance(&monitors, 128, 128);
            pet.update_frame(frame_count);
            if pet.state() == BehaviorState::Squash {
                records.push((pet.state_ticks, pet.frame));
            }
        }
        assert_oneshot_records(
            "Duck Squash",
            frame_count,
            &records,
            BehaviorState::Squash.duration_range(),
        );
    }

    #[test]
    fn every_loop_state_enters_on_frame_zero_at_a_large_global_tick() {
        for species in every_species() {
            for &state in species.states() {
                if matches!(
                    state,
                    BehaviorState::Dragged
                        | BehaviorState::Falling
                        | BehaviorState::DuckReminder
                        | BehaviorState::DuckThink
                        | BehaviorState::Squash
                        | BehaviorState::Shake
                ) || (species == Species::Arbolito && state == BehaviorState::Idle)
                {
                    // Arbolito starts in Idle at global tick 0 and never
                    // transitions back into it; its light loop is verified in
                    // `arbolito_never_walks_and_stays_where_it_starts_on_the_floor`.
                    continue;
                }
                if one_shot_states(species).contains(&state) {
                    continue;
                }
                let frame_count = crate::sprite::frames_for(species, state).len();
                assert!(frame_count >= 2, "{species:?} {state:?} needs frames");
                let records = record_state_frames(species, state, frame_count, 1000, true);
                assert_eq!(
                    records[0],
                    (0, 0),
                    "{species:?} {state:?} loop must start on frame 0 when entered at a large global tick"
                );
            }
        }
    }

    #[test]
    fn input_driven_and_reminder_loops_start_on_frame_zero_and_advance() {
        for species in every_species() {
            let monitors = [monitor(0, 6000, 1040)];
            let scale = species.scale();
            let (base_w, base_h) = species.canvas_size();
            let pet_w = (base_w * scale) as i32;
            let pet_h = (base_h * scale) as i32;
            let mut pet = Pet::new(2500, 1040 - pet_h, species, 42, false);
            for _ in 0..1100 {
                pet.advance(&monitors, pet_w, pet_h);
            }
            assert!(pet.tick >= 1000);

            let dragged_count = crate::sprite::frames_for(species, BehaviorState::Dragged).len();
            let (px, py) = (pet.x, pet.y);
            pet.begin_drag(px, py);
            assert_eq!(pet.state(), BehaviorState::Dragged);
            pet.update_frame(dragged_count);
            assert_eq!(
                (pet.state_ticks, pet.frame),
                (0, 0),
                "{species:?} Dragged must start on frame 0"
            );
            for _ in 0..ANIMATION_INTERVAL_TICKS {
                pet.advance(&monitors, pet_w, pet_h);
            }
            pet.update_frame(dragged_count);
            assert_eq!(
                pet.frame,
                1 % dragged_count,
                "{species:?} Dragged must keep animating from its state clock"
            );

            if species != Species::Duck {
                let falling_count =
                    crate::sprite::frames_for(species, BehaviorState::Falling).len();
                let (px, py) = (pet.x, pet.y);
                pet.begin_drag(px, py);
                let (px, _) = (pet.x, pet.y);
                pet.drag_to(px, 100);
                pet.release_drag(&monitors, pet_w, pet_h);
                assert_eq!(pet.state(), BehaviorState::Falling);
                pet.update_frame(falling_count);
                assert_eq!(
                    (pet.state_ticks, pet.frame),
                    (0, 0),
                    "{species:?} Falling must start on frame 0"
                );
                for _ in 0..4 {
                    pet.advance(&monitors, pet_w, pet_h);
                }
                pet.update_frame(falling_count);
                assert_eq!(
                    pet.frame,
                    1 % falling_count,
                    "{species:?} Falling must keep animating from its state clock"
                );
            }
        }

        let monitors = [monitor(0, 6000, 1040)];
        let mut duck = Pet::new(500, 500, Species::Duck, 42, false);
        for _ in 0..1100 {
            duck.advance(&monitors, 128, 128);
        }
        assert!(duck.tick >= 1000);
        let reminder_count =
            crate::sprite::frames_for(Species::Duck, BehaviorState::DuckReminder).len();
        duck.set_reminder_pending(true);
        assert_eq!(duck.state(), BehaviorState::DuckReminder);
        duck.update_frame(reminder_count);
        assert_eq!(
            (duck.state_ticks, duck.frame),
            (0, 0),
            "DuckReminder must start on frame 0"
        );
        for _ in 0..ANIMATION_INTERVAL_TICKS {
            duck.advance(&monitors, 128, 128);
        }
        duck.update_frame(reminder_count);
        assert_eq!(
            duck.frame,
            1 % reminder_count,
            "DuckReminder must keep its attention loop animating"
        );
    }

    #[test]
    fn spiderman_lands_in_pose_after_release_and_resumes_after_the_pose() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let mut pet = Pet::new(300, 300, Species::Spiderman, 7919, false);
        let gesture_before = pet.behavior.gesture_ticks_remaining();
        pet.begin_drag(360, 360);
        pet.drag_to(900, 320);
        pet.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(pet.state(), Falling);
        for _ in 0..200 {
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() != Falling {
                break;
            }
        }
        assert_eq!(pet.state(), Pose, "mid-air release must land in the crouch Pose");
        assert_eq!(pet.state_ticks, 0, "the landing Pose starts its clock at 0");
        assert_eq!(pet.y + pet_h, 1040, "he lands on the floor");
        assert_eq!(pet.vy, 0);
        assert_eq!(
            pet.behavior.gesture_ticks_remaining(),
            gesture_before,
            "landing must not change the gesture timer"
        );
        let pose_count = crate::sprite::frames_for(Species::Spiderman, Pose).len();
        pet.update_frame(pose_count);
        assert_eq!(pet.frame, 0, "the landing Pose starts on frame 0");
        let pose_ticks = Pose.duration_range();
        let mut ticks = 0u32;
        while pet.state() == Pose {
            pet.advance(&monitors, pet_w, pet_h);
            ticks += 1;
            assert!(
                ticks <= pose_ticks.1,
                "Pose must end within its duration {pose_ticks:?}"
            );
            if pet.state() == Pose {
                pet.update_frame(pose_count);
                assert_eq!(pet.frame, animation_frame(Pose, pet.state_ticks, pose_count));
            }
        }
        assert!(
            (pose_ticks.0..=pose_ticks.1).contains(&ticks),
            "landing Pose lasted {ticks} ticks, expected {pose_ticks:?}"
        );
        assert!(
            matches!(pet.state(), Idle | Walk),
            "must resume normal behavior after the Pose, got {:?}",
            pet.state()
        );
        assert_eq!(
            pet.behavior.gesture_ticks_remaining(),
            gesture_before - ticks,
            "the landing Pose must not reset or shorten the gesture timer"
        );
    }

    #[test]
    fn spiderman_lands_in_pose_after_hang_upside_down_release() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1000, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let rest_y = 1000 - pet_h;
        let seed = seed_reaching(Species::Spiderman, HangUpsideDown);
        let mut pet = Pet::new(400, rest_y, Species::Spiderman, seed, false);
        let mut released = false;
        let mut gesture_at_release = 0;
        for _ in 0..20000 {
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() == Falling {
                released = true;
                gesture_at_release = pet.behavior.gesture_ticks_remaining();
                assert!(
                    pet.web_frame().is_none(),
                    "the web frame is dropped when he lets go"
                );
                break;
            }
        }
        assert!(
            released,
            "HangUpsideDown must end by letting go into Falling"
        );
        let mut landed = false;
        for _ in 0..500 {
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() != Falling {
                landed = true;
                break;
            }
        }
        assert!(landed, "the release from the hang must land");
        assert_eq!(pet.state(), Pose, "letting go at the top must land in Pose");
        assert_eq!(pet.state_ticks, 0);
        assert_eq!(pet.y + pet_h, 1000);
        assert_eq!(
            pet.behavior.gesture_ticks_remaining(),
            gesture_at_release,
            "the hang landing must not change the gesture timer"
        );
        let pose_count = crate::sprite::frames_for(Species::Spiderman, Pose).len();
        pet.update_frame(pose_count);
        assert_eq!(pet.frame, 0, "hang landing Pose starts on frame 0");
        let pose_ticks = Pose.duration_range();
        let mut ticks = 0u32;
        while pet.state() == Pose {
            pet.advance(&monitors, pet_w, pet_h);
            ticks += 1;
            assert!(ticks <= pose_ticks.1);
        }
        assert!((pose_ticks.0..=pose_ticks.1).contains(&ticks));
        assert!(
            matches!(pet.state(), Idle | Walk),
            "must resume normal behavior after the hang landing Pose, got {:?}",
            pet.state()
        );
    }

    #[test]
    fn non_spiderman_species_still_land_in_idle_without_pose() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1920, 1040)];
        for species in [Species::Cat, Species::Dog, Species::Ace] {
            let pet_w = species.canvas_size().0 as i32 * species.scale() as i32;
            let pet_h = species.canvas_size().1 as i32 * species.scale() as i32;
            let mut pet = Pet::new(300, 300, species, 42, false);
            pet.begin_drag(360, 360);
            pet.drag_to(600, 320);
            let gesture_before = pet.behavior.gesture_ticks_remaining();
            pet.release_drag(&monitors, pet_w, pet_h);
            assert_eq!(pet.state(), Falling);
            let mut never_pose = true;
            for _ in 0..200 {
                pet.advance(&monitors, pet_w, pet_h);
                if pet.state() == Pose {
                    never_pose = false;
                }
                if pet.state() != Falling {
                    break;
                }
            }
            assert_eq!(pet.state(), Idle, "{species:?} must still land in Idle");
            assert!(never_pose, "{species:?} must never land in Pose");
            assert_eq!(
                pet.behavior.gesture_ticks_remaining(),
                gesture_before,
                "{species:?} landing must keep its gesture timer"
            );
        }
    }

    #[test]
    fn spiderman_states_follow_the_s35_state_clock_classification() {
        // One-shot in-place gestures hold their final pose instead of wrapping.
        for state in [BehaviorState::Pose, BehaviorState::WebShoot] {
            assert_eq!(
                animation_frame(state, 0, 4),
                0,
                "{state:?} opens on frame 0"
            );
            assert_eq!(
                animation_frame(state, ANIMATION_INTERVAL_TICKS, 4),
                1,
                "{state:?} advances on its state clock"
            );
            assert_eq!(
                animation_frame(state, ANIMATION_INTERVAL_TICKS * 3, 4),
                3,
                "{state:?} reaches its final pose"
            );
            assert_eq!(
                animation_frame(state, ANIMATION_INTERVAL_TICKS * 20, 4),
                3,
                "{state:?} must hold its final pose, never wrap"
            );
        }
        // Movement cycles loop but start on frame 0 when entered.
        for state in [
            BehaviorState::ClimbWall,
            BehaviorState::WebSwing,
            BehaviorState::HangUpsideDown,
        ] {
            assert_eq!(
                animation_frame(state, 0, 4),
                0,
                "{state:?} opens on frame 0"
            );
            assert_eq!(
                animation_frame(state, ANIMATION_INTERVAL_TICKS, 4),
                1,
                "{state:?} advances on its state clock"
            );
            assert_eq!(
                animation_frame(state, ANIMATION_INTERVAL_TICKS * 4, 4),
                0,
                "{state:?} loops its cycle"
            );
        }
    }

    #[test]
    fn cancel_drag_resumes_on_frame_zero_at_a_large_global_tick() {
        let monitors = [monitor(0, 6000, 1040)];
        let mut pet = Pet::new(2500, 992, Species::Cat, 42, false);
        for _ in 0..1100 {
            pet.advance(&monitors, 48, 48);
        }
        assert!(
            pet.tick >= 1000,
            "cancel must happen at a large global tick"
        );
        let (px, py) = (pet.x, pet.y);
        pet.begin_drag(px, py);
        assert_eq!(pet.state(), BehaviorState::Dragged);
        for _ in 0..ANIMATION_INTERVAL_TICKS + 4 {
            pet.advance(&monitors, 48, 48);
        }
        assert_eq!(pet.state(), BehaviorState::Dragged);
        assert!(pet.state_ticks > 0, "drag must advance the state clock");

        pet.cancel_drag(&monitors, 48, 48);
        assert_eq!(pet.state(), BehaviorState::Falling);
        let falling_frames = crate::sprite::frames_for(Species::Cat, BehaviorState::Falling).len();
        pet.update_frame(falling_frames);
        assert_eq!(
            (pet.state_ticks, pet.frame),
            (0, 0),
            "cancel_drag must restart the resumed state on frame 0"
        );
    }

    #[test]
    fn duck_think_keeps_its_chosen_phrase_frame_per_occurrence() {
        let frame_count = crate::sprite::frames_for(Species::Duck, BehaviorState::DuckThink).len();
        let records = record_state_frames(
            Species::Duck,
            BehaviorState::DuckThink,
            frame_count,
            1000,
            false,
        );
        assert_eq!(records[0].0, 0, "DuckThink phrase starts on state tick 0");
        let phrase = records[0].1;
        assert!(phrase < frame_count);
        assert!(
            records.iter().all(|&(_, frame)| frame == phrase),
            "DuckThink must hold one chosen phrase frame: {records:?}"
        );
    }

    #[test]
    fn duck_think_selects_each_remaining_phrase_equally() {
        let phrase_count = crate::sprite::DUCK_THINK_PHRASE_COUNT;
        assert_eq!(
            phrase_count,
            crate::sprite::frames_for(Species::Duck, BehaviorState::DuckThink).len(),
            "DuckThink phrase count must match its frame count"
        );
        let monitors = [monitor(0, 6000, 1040)];
        let scale = Species::Duck.scale();
        let (base_w, base_h) = Species::Duck.canvas_size();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let mut seen = vec![0usize; phrase_count];
        for seed in 1..=300u64 {
            let mut pet = Pet::new(2500, 1040 - pet_h, Species::Duck, seed, false);
            let mut previous = pet.state();
            for _ in 0..120_000 {
                pet.advance(&monitors, pet_w, pet_h);
                if previous != pet.state() && pet.state() == BehaviorState::DuckThink {
                    assert!(
                        pet.duck_phrase < phrase_count,
                        "seed {seed} chose DuckThink phrase {} outside 0..{phrase_count}",
                        pet.duck_phrase
                    );
                    seen[pet.duck_phrase] += 1;
                    break;
                }
                previous = pet.state();
            }
        }
        let total: usize = seen.iter().sum();
        assert_eq!(total, 300, "every seed must reach DuckThink: {seen:?}");
        let expected = total / phrase_count;
        assert!(
            seen.iter().all(|&count| count.abs_diff(expected) <= expected / 4),
            "each DuckThink phrase must be equally likely: {seen:?}"
        );
    }

    #[test]
    fn leclerc_drive_cycle_advances_and_turn_restarts_walk_on_frame_zero() {
        let monitors = [monitor(0, 6000, 1040)];
        let scale = Species::Leclerc.scale();
        let (base_w, base_h) = Species::Leclerc.canvas_size();
        let pet_w = (base_w * scale) as i32;
        let pet_h = (base_h * scale) as i32;
        let drive_count = crate::sprite::frames_for(Species::Leclerc, BehaviorState::Drive).len();
        let walk_count = crate::sprite::frames_for(Species::Leclerc, BehaviorState::Walk).len();
        let seed = seed_reaching(Species::Leclerc, BehaviorState::Walk);
        let mut pet = Pet::new(2500, 1040 - pet_h, Species::Leclerc, seed, false);
        let mut entered = false;
        let mut samples = Vec::new();
        for _ in 0..2000 {
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() == BehaviorState::Drive && !entered {
                assert_eq!(pet.state_ticks, 0, "Drive entry starts its state clock");
                entered = true;
            }
            if entered && pet.state() == BehaviorState::Drive {
                pet.update_frame(drive_count);
                samples.push((pet.state_ticks, pet.frame));
                if samples.len() == 40 {
                    break;
                }
            }
        }
        assert!(entered, "Leclerc must drive");
        assert_eq!(samples.len(), 40);
        assert_eq!(samples[0], (0, 0));
        let state_ticks: Vec<u32> = samples.iter().map(|&(tick, _)| tick).collect();
        assert_eq!(
            state_ticks,
            (0..40).collect::<Vec<u32>>(),
            "Drive state clock must advance every moving tick without resetting"
        );
        for &(tick, frame) in &samples {
            assert_eq!(
                frame,
                ((tick / ANIMATION_INTERVAL_TICKS) as usize) % drive_count,
                "Drive frame must follow its state clock at tick {tick}: {samples:?}"
            );
        }
        assert!(
            samples.iter().any(|&(_, frame)| frame == 1),
            "Leclerc's car cycle must actually animate: {samples:?}"
        );

        let narrow = [monitor(0, 400, 1040)];
        let mut pet = Pet::new(240, 1040 - pet_h, Species::Leclerc, 42, false);
        let mut saw_turn = false;
        for _ in 0..5000 {
            let before = pet.state();
            pet.advance(&narrow, pet_w, pet_h);
            if before == BehaviorState::Drive && pet.state() == BehaviorState::Walk {
                pet.update_frame(walk_count);
                assert_eq!(
                    (pet.state_ticks, pet.frame),
                    (0, 0),
                    "turning into Walk must start the new state on frame 0"
                );
                for step in 0..ANIMATION_INTERVAL_TICKS {
                    pet.advance(&narrow, pet_w, pet_h);
                    pet.update_frame(walk_count);
                    assert_eq!(pet.state(), BehaviorState::Walk, "still walking left");
                    if step + 1 == ANIMATION_INTERVAL_TICKS {
                        assert_eq!(
                            pet.frame,
                            1 % walk_count,
                            "Walk must keep cycling after the turn"
                        );
                    }
                }
                saw_turn = true;
                break;
            }
        }
        assert!(saw_turn, "Leclerc must turn from Drive into Walk");
    }

    #[test]
    fn duck_drop_faces_toward_the_centre_of_its_monitor() {
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let mut duck = Pet::new(100, 300, Species::Duck, 42, false);
        duck.begin_drag(100, 300);
        duck.drag_to_with_monitors(&monitors, 1200, 300, pet_w);
        assert!(
            duck.facing_left,
            "duck dragged into the right half faces left while held"
        );
        duck.release_drag(&monitors, pet_w, pet_h);
        assert_eq!((duck.x, duck.y), (1200, 300));
        assert!(
            duck.facing_left,
            "duck dropped in the right half faces left"
        );

        let mut duck = Pet::new(1200, 300, Species::Duck, 42, true);
        duck.begin_drag(1200, 300);
        duck.drag_to_with_monitors(&monitors, 100, 300, pet_w);
        assert!(!duck.facing_left);
        duck.release_drag(&monitors, pet_w, pet_h);
        assert_eq!((duck.x, duck.y), (100, 300));
        assert!(
            !duck.facing_left,
            "duck dropped in the left half faces right"
        );
    }

    #[test]
    fn duck_dragging_across_the_middle_flips_live() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut duck = Pet::new(100, 300, Species::Duck, 42, false);
        duck.begin_drag(100, 300);
        duck.drag_to_with_monitors(&monitors, 200, 300, 128);
        assert!(!duck.facing_left, "left half faces right");
        duck.drag_to_with_monitors(&monitors, 1200, 300, 128);
        assert_eq!(duck.state(), BehaviorState::Dragged);
        assert!(duck.facing_left, "crossing into the right half flips left");
        duck.drag_to_with_monitors(&monitors, 400, 300, 128);
        assert!(
            !duck.facing_left,
            "crossing back into the left half flips right again"
        );
        duck.release_drag(&monitors, 128, 128);
        assert!(!duck.facing_left);
    }

    #[test]
    fn duck_monitor_change_re_evaluates_facing() {
        let old = [monitor(0, 1920, 1040)];
        let new = [monitor(0, 1280, 1040)];
        let mut duck = Pet::new(700, 500, Species::Duck, 42, false);
        // Centre 764: left half on the 1920 monitor, right half on the 1280 one.
        duck.adjust_to_monitors(&old, &new, 128, 128);
        assert_eq!((duck.x, duck.y), (700, 500));
        assert!(
            duck.facing_left,
            "monitor change re-evaluates the duck toward the new centre"
        );
        duck.adjust_to_monitors(&new, &old, 128, 128);
        assert!(
            !duck.facing_left,
            "widening the monitor flips the duck back toward the new centre"
        );

        let monitors = [monitor(0, 1920, 1040), monitor(-1280, 0, 1024)];
        let mut secondary = Pet::new(-200, 500, Species::Duck, 42, false);
        secondary.adjust_to_monitors(&monitors, &monitors, 128, 128);
        assert_eq!((secondary.x, secondary.y), (-200, 500));
        assert!(
            secondary.facing_left,
            "the duck on the negative-origin monitor faces its own centre (right half)"
        );
    }

    #[test]
    fn non_duck_species_keep_their_walking_facing() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut cat = Pet::new(1200, 800, Species::Cat, 42, false);
        cat.begin_drag(1200, 800);
        cat.drag_to_with_monitors(&monitors, 1300, 800, 48);
        assert!(!cat.facing_left, "a dragged cat keeps its facing");
        cat.release_drag(&monitors, 48, 48);
        assert!(
            !cat.facing_left,
            "only the duck faces the monitor centre when dropped"
        );
        let old = [monitor(0, 1920, 1040)];
        let new = [monitor(0, 1280, 1040)];
        cat.adjust_to_monitors(&old, &new, 48, 48);
        assert!(
            !cat.facing_left,
            "only the duck re-evaluates facing on monitor changes"
        );

        let mut cat_left = Pet::new(1200, 800, Species::Cat, 42, true);
        cat_left.begin_drag(1200, 800);
        cat_left.drag_to_with_monitors(&monitors, 100, 800, 48);
        assert!(cat_left.facing_left);
        cat_left.cancel_drag(&monitors, 48, 48);
        assert!(cat_left.facing_left);
    }

    fn assert_box_inside_some_work_area(
        monitors: &[MonitorInfo],
        x: i32,
        y: i32,
        pet_w: i32,
        pet_h: i32,
    ) {
        let inside = monitors.iter().any(|m| {
            let work = m.work;
            x >= work.left && y >= work.top && x + pet_w <= work.right && y + pet_h <= work.bottom
        });
        assert!(
            inside,
            "pet box [{x},{y} {pet_w}x{pet_h}] outside every work area: {monitors:?}"
        );
    }

    #[test]
    fn spiderman_movement_moves_only_start_from_the_gesture_timer() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let min_timer =
            crate::behavior::GESTURE_TIMER_SECONDS.0 * crate::behavior::TICKS_PER_SECOND;
        let max_timer =
            crate::behavior::GESTURE_TIMER_SECONDS.1 * crate::behavior::TICKS_PER_SECOND;
        for target in [ClimbWall, WebSwing, HangUpsideDown] {
            let seed = seed_reaching(Species::Spiderman, target);
            let mut pet = Pet::new(600, 1040 - pet_h, Species::Spiderman, seed, false);
            let mut first_movement = None;
            for _ in 0..max_timer + 2500 {
                pet.advance(&monitors, pet_w, pet_h);
                if matches!(pet.state(), ClimbWall | WebSwing | HangUpsideDown) {
                    first_movement = Some((pet.tick, pet.state()));
                    break;
                }
            }
            let (tick, state) =
                first_movement.unwrap_or_else(|| panic!("Spiderman never started {target:?}"));
            assert!(
                tick >= min_timer,
                "{state:?} started at tick {tick}, before the 25 s gesture timer ({min_timer})"
            );
            assert!(
                tick <= max_timer + 2000,
                "{state:?} started too late at tick {tick}"
            );
        }
    }

    #[test]
    fn spiderman_climb_wall_reaches_top_pauses_and_returns_to_floor() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1000, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let rest_y = 1000 - pet_h;
        let top_y = monitors[0].work.top;
        let max_x = 1000 - pet_w;
        let count = crate::sprite::frames_for(Species::Spiderman, ClimbWall).len();
        let mut verified = [false, false];
        for seed in 1..=80u64 {
            let mut pet = Pet::new(400, rest_y, Species::Spiderman, seed, false);
            let mut entered = false;
            let mut edge_x = 0;
            for _ in 0..20000 {
                pet.advance(&monitors, pet_w, pet_h);
                assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
                if pet.state() == ClimbWall {
                    entered = true;
                    edge_x = pet.x;
                    break;
                }
            }
            if !entered {
                continue;
            }
            assert!(
                edge_x == 0 || edge_x == max_x,
                "ClimbWall must start at a work-area edge, got x={edge_x}"
            );
            let side = if edge_x == 0 { 0 } else { 1 };
            if verified[side] {
                continue;
            }
            let mut saw_top = false;
            let mut hold = 0u32;
            let mut max_hold = 0u32;
            let mut returned_walk = false;
            let mut min_y = rest_y;
            let mut records = Vec::new();
            let mut check = |pet: &mut Pet| -> bool {
                assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
                if pet.state() == ClimbWall {
                    assert_eq!(pet.x, edge_x, "climb stays on the wall edge");
                    if edge_x == 0 {
                        assert!(pet.facing_left, "left wall flips the sprite");
                    } else {
                        assert!(!pet.facing_left, "right wall keeps the sprite unflipped");
                    }
                    min_y = min_y.min(pet.y);
                    if pet.y == top_y {
                        saw_top = true;
                        hold += 1;
                        max_hold = max_hold.max(hold);
                    } else {
                        hold = 0;
                    }
                    pet.update_frame(count);
                    records.push((pet.state_ticks, pet.frame, pet.y));
                    false
                } else {
                    assert_eq!(pet.state(), Walk, "climb must resume walking");
                    assert_eq!(pet.x, edge_x, "climb ends back at the wall edge");
                    assert_eq!(pet.y, rest_y, "climb ends on the floor");
                    returned_walk = true;
                    true
                }
            };
            let _ = check(&mut pet);
            for _ in 0..20000 {
                pet.advance(&monitors, pet_w, pet_h);
                if check(&mut pet) {
                    break;
                }
            }
            assert!(saw_top, "ClimbWall must reach the top of the work area");
            assert!(min_y <= top_y + 8, "climb top {min_y} vs work top {top_y}");
            assert!(
                max_hold >= 5,
                "ClimbWall must pause at the top, held {max_hold}"
            );
            assert!(returned_walk, "ClimbWall must return to the floor and walk");
            assert_eq!(records.first().copied(), Some((0, 0, rest_y)));
            assert!(
                records.windows(2).all(|pair| pair[0].0 < pair[1].0),
                "ClimbWall state clock must advance every tick"
            );
            verified[side] = true;
            if verified.iter().all(|&done| done) {
                break;
            }
        }
        assert!(
            verified.iter().all(|&done| done),
            "ClimbWall must work on both the left and right walls: {verified:?}"
        );

        // Starting mid-screen he walks to the nearest edge before climbing.
        let seed = seed_reaching(Species::Spiderman, ClimbWall);
        let mut pet = Pet::new(400, rest_y, Species::Spiderman, seed, false);
        let mut edge = None;
        for _ in 0..20000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
            if pet.state() == ClimbWall {
                edge = Some(pet.x);
                break;
            }
        }
        let edge = edge.expect("Spiderman must reach a wall edge and climb");
        assert!(
            edge == 0 || edge == 1000 - pet_w,
            "ClimbWall must start at a work-area edge, got x={edge}"
        );
    }

    #[test]
    fn spiderman_web_swing_arcs_and_lands_on_same_monitor_at_a_different_x() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1000, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let rest_y = 1000 - pet_h;
        let seed = seed_reaching(Species::Spiderman, WebSwing);
        let mut pet = Pet::new(400, rest_y, Species::Spiderman, seed, false);
        let count = crate::sprite::frames_for(Species::Spiderman, WebSwing).len();
        let mut start = None;
        let mut saw_air = false;
        let mut left = None;
        for _ in 0..20000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
            let state = pet.state();
            if state == WebSwing {
                if start.is_none() {
                    start = Some(pet.x);
                }
                if pet.y < rest_y {
                    saw_air = true;
                }
                pet.update_frame(count);
                assert_eq!(
                    pet.frame,
                    animation_frame(WebSwing, pet.state_ticks, count),
                    "WebSwing frame must come from its state clock"
                );
            } else if let Some(start_x) = start {
                left = Some((state, pet.x, pet.y, start_x));
                break;
            }
        }
        let (state, x, y, start_x) = left.expect("WebSwing must end");
        assert_eq!(state, Walk, "WebSwing must resume walking");
        assert!(saw_air, "WebSwing must rise off the floor along an arc");
        assert_eq!(y, rest_y, "WebSwing must land on the floor");
        assert_ne!(x, start_x, "WebSwing must land at a different floor spot");
        assert!(
            x >= 0 && x + pet_w <= 1000,
            "WebSwing must stay on the same monitor, landed at x={x}"
        );
        assert_eq!(
            pet.facing_left,
            x < start_x,
            "WebSwing faces the direction of travel"
        );
    }

    #[test]
    fn spiderman_hang_upside_down_zips_to_top_descends_hangs_climbs_up_and_falls() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1000, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let rest_y = 1000 - pet_h;
        let top_y = monitors[0].work.top;
        let seed = seed_reaching(Species::Spiderman, HangUpsideDown);
        let mut pet = Pet::new(400, rest_y, Species::Spiderman, seed, false);
        let count = crate::sprite::frames_for(Species::Spiderman, HangUpsideDown).len();

        // Zip up to the top on the upright web frame before hanging upside down.
        let mut started = false;
        for _ in 0..20000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
            if matches!(pet.spider_move, Some(SpiderMove::Hang { .. })) {
                started = true;
                break;
            }
        }
        assert!(started, "Spiderman never started HangUpsideDown");
        assert_eq!(
            pet.state(),
            WebSwing,
            "hang starts by zipping up on the upright web frame"
        );
        let anchor_x = pet.x;
        assert!(
            pet.web_frame().is_some(),
            "the web line is drawn while zipping up"
        );

        let mut zip_min_y = pet.y;
        let mut first_hang_y = None;
        let mut max_hang_y = top_y;
        let mut hold = 0u32;
        let mut max_hold = 0u32;
        let mut reached_top_after_hang = false;
        let mut last_hang_y = top_y;
        let mut release = None;
        while release.is_none() {
            let state = pet.state();
            if state == WebSwing {
                assert!(
                    matches!(pet.spider_move, Some(SpiderMove::Hang { .. })),
                    "zip up must keep the hang script active"
                );
                assert_eq!(pet.x, anchor_x);
                assert!(pet.web_frame().is_some());
                zip_min_y = zip_min_y.min(pet.y);
            } else if state == HangUpsideDown {
                assert_eq!(
                    pet.x, anchor_x,
                    "HangUpsideDown stays above the same spot"
                );
                assert!(
                    pet.web_frame().is_some(),
                    "the web line is drawn while hanging upside down"
                );
                first_hang_y.get_or_insert(pet.y);
                if pet.y > max_hang_y {
                    max_hang_y = pet.y;
                    hold = 1;
                } else if pet.y == max_hang_y {
                    hold += 1;
                } else {
                    hold = 0;
                }
                max_hold = max_hold.max(hold);
                if max_hang_y > top_y && pet.y == top_y {
                    reached_top_after_hang = true;
                }
                last_hang_y = pet.y;
                pet.update_frame(count);
                assert_eq!(
                    pet.frame,
                    animation_frame(HangUpsideDown, pet.state_ticks, count),
                    "HangUpsideDown frame must come from its state clock"
                );
            } else if state == Falling {
                release = Some((pet.x, pet.y));
                assert!(
                    pet.web_frame().is_none(),
                    "the web line disappears when he lets go"
                );
                break;
            } else {
                panic!("unexpected state {state:?} during the hang sequence");
            }
            pet.advance(&monitors, pet_w, pet_h);
            assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
        }

        let (release_x, release_y) = release.expect("HangUpsideDown must end by letting go");
        assert_eq!(release_x, anchor_x, "he falls from the same spot");
        assert_eq!(release_y, top_y, "he lets go only after climbing back to the top");
        assert!(
            zip_min_y > top_y,
            "the zip up must move toward the top before hanging, min y={zip_min_y}"
        );
        assert_eq!(
            first_hang_y,
            Some(top_y),
            "he reaches the top before turning upside down"
        );
        assert!(
            max_hang_y > top_y && max_hang_y <= top_y + 64,
            "he descends from the top to a hang depth in the upper area, depth y={max_hang_y}"
        );
        assert!(
            max_hold >= 20,
            "HangUpsideDown must hang a while, held {max_hold}"
        );
        assert!(
            reached_top_after_hang,
            "he climbs back up the line to the top after hanging"
        );
        assert_eq!(last_hang_y, top_y, "the last upside-down pose is at the top");

        // Letting go enters the normal Falling state and lands on the floor.
        let falling_count = crate::sprite::frames_for(Species::Spiderman, Falling).len();
        let mut landed = false;        for _ in 0..500 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
            if pet.state() == Falling {
                pet.update_frame(falling_count);
                assert_eq!(
                    pet.frame,
                    animation_frame(Falling, pet.state_ticks, falling_count),
                    "Falling animates from its state clock"
                );
                assert!(pet.y >= top_y && pet.y <= rest_y);
            } else {
                assert_eq!(pet.state(), Pose, "falling lands into the landing Pose");
                assert_eq!(pet.x, anchor_x);
                assert_eq!(pet.y, rest_y, "HangUpsideDown falls back to the floor");
                landed = true;
                break;
            }
        }
        assert!(landed, "the release must fall to the floor");

        let mut resumed = false;
        for _ in 0..2000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
            if pet.state() == Walk {
                resumed = true;
                break;
            }
        }
        assert!(resumed, "Spiderman must resume walking after landing");
    }

    #[test]
    fn spiderman_moves_stay_inside_work_area_on_single_dual_and_negative_origin_layouts() {
        use BehaviorState::*;
        let single = [monitor(0, 1000, 1000)];
        let dual = [monitor(-1280, 0, 1040), monitor(0, 1366, 1040)];
        let dual_mixed = [monitor(-1280, 0, 1000), monitor(0, 1366, 1040)];
        let pet_h = 128;
        fn check_layout(monitors: &[MonitorInfo], starts: &[(i32, i32)]) {
            let pet_w = 128;
            let pet_h = 128;
            for &(sx, sy) in starts {
                for target in [ClimbWall, WebSwing, HangUpsideDown] {
                    let seed = seed_reaching(Species::Spiderman, target);
                    let mut pet = Pet::new(sx, sy, Species::Spiderman, seed, false);
                    let mut saw_move = false;
                    for _ in 0..15000 {
                        pet.advance(monitors, pet_w, pet_h);
                        let inside_desktop = crate::monitors::desktop_uncovered_width(
                            monitors,
                            pet.x,
                            pet.x + pet_w,
                        ) == 0;
                        assert!(
                            inside_desktop,
                            "pet box x=[{}, {}) leaves the desktop: {monitors:?}",
                            pet.x,
                            pet.x + pet_w
                        );
                        if matches!(pet.state(), ClimbWall | WebSwing | HangUpsideDown) {
                            saw_move = true;
                            assert_box_inside_some_work_area(monitors, pet.x, pet.y, pet_w, pet_h);
                        }
                        if let Some(web) = pet.web_frame() {
                            let web_right = web.left + web.width as i32;
                            let web_bottom = web.top + web.height as i32;
                            assert!(web.anchor.0 >= web.left && web.anchor.0 < web_right);
                            assert!(web.anchor.1 >= web.top && web.anchor.1 < web_bottom);
                            assert!(pet.x >= web.left && pet.x + pet_w <= web_right);
                            assert!(pet.y >= web.top && pet.y + pet_h <= web_bottom);
                            let inside_some_work = monitors.iter().any(|m| {
                                let w = m.work;
                                web.left >= w.left
                                    && web.top >= w.top
                                    && web_right <= w.right
                                    && web_bottom <= w.bottom
                            });
                            assert!(
                                inside_some_work,
                                "web frame [{},{},{},{}) outside every work area: {monitors:?}",
                                web.left, web.top, web_right, web_bottom
                            );
                        }
                    }
                    assert!(
                        saw_move,
                        "Spiderman at ({sx},{sy}) never performed {target:?}"
                    );
                }
            }
        }
        check_layout(&single, &[(200, 1000 - pet_h), (700, 1000 - pet_h)]);
        check_layout(&dual, &[(-600, 1040 - pet_h), (600, 1040 - pet_h)]);
        check_layout(&dual_mixed, &[(-600, 1000 - pet_h), (600, 1040 - pet_h)]);
    }

    #[test]
    fn spiderman_dragged_mid_move_falls_to_floor_like_other_pets() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1000, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let rest_y = 1000 - pet_h;
        for target in [ClimbWall, WebSwing, HangUpsideDown] {
            let seed = seed_reaching(Species::Spiderman, target);
            let mut pet = Pet::new(400, rest_y, Species::Spiderman, seed, false);
            let mut airborne = false;
            for _ in 0..20000 {
                pet.advance(&monitors, pet_w, pet_h);
                if pet.state() == target && pet.y < rest_y - 16 {
                    airborne = true;
                    break;
                }
            }
            assert!(airborne, "{target:?} never got airborne");
            let (cx, cy) = (pet.x + pet_w / 2, pet.y + pet_h / 2);
            pet.begin_drag(cx, cy);
            assert_eq!(pet.state(), Dragged);
            let drag_dx = if cx > 500 { -150 } else { 150 };
            let drag_y = monitors[0].work.top + 8 + pet_h / 2;
            pet.drag_to(cx + drag_dx, drag_y);
            let dragged = (pet.x, pet.y);
            pet.release_drag(&monitors, pet_w, pet_h);
            assert_eq!(
                pet.state(),
                Falling,
                "releasing a drag mid-{target:?} must fall like other pets"
            );
            assert_eq!(
                (pet.x, pet.y),
                dragged,
                "release starts the fall in place for {target:?}"
            );
            for _ in 0..400 {
                pet.advance(&monitors, pet_w, pet_h);
                assert_box_inside_some_work_area(&monitors, pet.x, pet.y, pet_w, pet_h);
                if pet.state() == Pose {
                    break;
                }
            }
            assert_eq!(pet.state(), Pose, "mid-{target:?} release must land in Pose");
            assert_eq!(pet.y + pet_h, 1000, "lands on the floor");
            assert_eq!(pet.vy, 0);
        }
    }

    #[test]
    fn spiderman_monitor_change_mid_move_aborts_to_the_floor() {
        use BehaviorState::*;
        let old = [monitor(0, 1920, 1040)];
        let new = [monitor(0, 1280, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let rest_y = 1040 - pet_h;
        for target in [ClimbWall, WebSwing, HangUpsideDown] {
            let seed = seed_reaching(Species::Spiderman, target);
            let mut pet = Pet::new(800, rest_y, Species::Spiderman, seed, false);
            let mut airborne = false;
            for _ in 0..20000 {
                pet.advance(&old, pet_w, pet_h);
                if pet.state() == target && pet.y + pet_h < 1000 {
                    airborne = true;
                    break;
                }
            }
            assert!(airborne, "{target:?} never got airborne");
            pet.adjust_to_monitors(&old, &new, pet_w, pet_h);
            assert!(
                !matches!(pet.state(), ClimbWall | WebSwing | HangUpsideDown),
                "monitor change must abort {target:?}, got {:?}",
                pet.state()
            );
            assert_box_inside_some_work_area(&new, pet.x, pet.y, pet_w, pet_h);
            for _ in 0..500 {
                pet.advance(&new, pet_w, pet_h);
                assert_box_inside_some_work_area(&new, pet.x, pet.y, pet_w, pet_h);
                if pet.state() == Pose {
                    break;
                }
            }
            assert_eq!(pet.state(), Pose, "aborted {target:?} must land in Pose");
            assert_eq!(pet.y + pet_h, 1000, "aborted move lands on the new floor");
            assert!(pet.x >= 0 && pet.x + pet_w <= 1280);
        }
    }

    #[test]
    fn spiderman_movement_frames_follow_the_state_clock() {
        use BehaviorState::*;
        let monitors = [monitor(0, 1000, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let rest_y = 1000 - pet_h;
        for target in [ClimbWall, WebSwing, HangUpsideDown] {
            let seed = seed_reaching(Species::Spiderman, target);
            let mut pet = Pet::new(400, rest_y, Species::Spiderman, seed, false);
            let count = crate::sprite::frames_for(Species::Spiderman, target).len();
            let mut records = Vec::new();
            let mut entered = false;
            for _ in 0..20000 {
                pet.advance(&monitors, pet_w, pet_h);
                if pet.state() == target {
                    entered = true;
                    pet.update_frame(count);
                    records.push((pet.state_ticks, pet.frame, pet.y));
                } else if entered {
                    break;
                }
            }
            assert!(records.len() > 20, "{target:?} too short: {records:?}");
            let expected_start_y = if target == HangUpsideDown {
                monitors[0].work.top
            } else {
                rest_y
            };
            assert_eq!(
                records[0],
                (0, 0, expected_start_y),
                "{target:?} must start on frame 0"
            );
            for pair in records.windows(2) {
                assert_eq!(
                    pair[1].0,
                    pair[0].0 + 1,
                    "{target:?} state clock must advance every tick"
                );
            }
            if target == ClimbWall {
                let mut previous_y = records[0].2;
                for &(state_tick, frame, y) in &records {
                    let phase = (state_tick / ANIMATION_INTERVAL_TICKS) as usize % count;
                    let expected = if y > previous_y {
                        (count - phase) % count
                    } else {
                        phase
                    };
                    assert_eq!(
                        frame, expected,
                        "ClimbWall frame at state tick {state_tick} (y={y}, prev={previous_y})"
                    );
                    previous_y = y;
                }
            } else {
                for &(state_tick, frame, _) in &records {
                    assert_eq!(
                        frame,
                        animation_frame(target, state_tick, count),
                        "{target:?} frame at state tick {state_tick}"
                    );
                }
            }
        }
    }

    #[test]
    fn spiderman_climb_wall_frame_direction_follows_actual_descent() {
        let monitors = [monitor(0, 1000, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let top_y = monitors[0].work.top;
        let rest_y = 1000 - pet_h;
        let count = crate::sprite::frames_for(Species::Spiderman, BehaviorState::ClimbWall).len();
        assert!(count > 2, "forward and reversed cycles must differ");
        let mut pet = Pet::new(0, top_y, Species::Spiderman, 1, true);
        pet.behavior.force_scripted_state(BehaviorState::ClimbWall);
        pet.state_ticks = ANIMATION_INTERVAL_TICKS; // phase 1: forward != reversed
        pet.spider_move = Some(SpiderMove::ClimbPause {
            edge_left: true,
            top_y,
            rest_y,
            ticks_left: 1,
        });
        // The tick that ends the top pause only schedules the descent: he is
        // still standing at the top, so the frame stays on the forward cycle.
        pet.advance(&monitors, pet_w, pet_h);
        assert!(matches!(pet.spider_move, Some(SpiderMove::ClimbDown { .. })));
        assert_eq!(pet.y, top_y);
        pet.update_frame(count);
        let phase = (pet.state_ticks / ANIMATION_INTERVAL_TICKS) as usize % count;
        assert_eq!(phase, 1 % count, "setup must land on a distinguishable phase");
        assert_eq!(
            pet.frame, phase,
            "the top-pause tick that schedules the descent must keep the forward frame"
        );
        // The reversed cycle starts only on the first tick in which y moves down.
        pet.advance(&monitors, pet_w, pet_h);
        assert!(pet.y > top_y, "the descent must move the pet down");
        pet.update_frame(count);
        let phase = (pet.state_ticks / ANIMATION_INTERVAL_TICKS) as usize % count;
        assert_eq!(
            pet.frame,
            (count - phase) % count,
            "the first descending tick must play the reversed cycle"
        );
    }

    #[test]
    fn cat_sleep_keeps_its_slow_interval_on_the_state_clock() {
        let records = record_state_frames(Species::Cat, BehaviorState::Sleep, 2, 1000, false);
        assert_eq!(records[0], (0, 0));
        for &(state_tick, frame) in &records {
            assert_eq!(
                frame,
                ((state_tick / SLEEP_ANIMATION_INTERVAL_TICKS) as usize) % 2,
                "cat Sleep must keep its slow 24-tick interval: tick {state_tick}"
            );
        }
    }
    #[test]
    fn arbolito_never_walks_and_stays_where_it_starts_on_the_floor() {
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let start = (400, 1040 - pet_h);
        let mut pet = Pet::new(start.0, start.1, Species::Arbolito, 42, false);
        assert_eq!(pet.state(), BehaviorState::Idle);
        let frame_count = crate::sprite::frames_for(Species::Arbolito, BehaviorState::Idle).len();
        pet.update_frame(frame_count);
        assert_eq!(pet.frame, 0, "Arbolito Idle opens on frame 0");
        for _ in 0..ANIMATION_INTERVAL_TICKS {
            pet.advance(&monitors, pet_w, pet_h);
        }
        pet.update_frame(frame_count);
        assert_eq!(pet.frame, 1, "Arbolito lights advance on the tree clock");
        let start = (pet.x, pet.y);
        for step in ANIMATION_INTERVAL_TICKS..60_000 {
            pet.advance(&monitors, pet_w, pet_h);
            let state = pet.state();
            assert_eq!(
                (pet.x, pet.y),
                start,
                "Arbolito moved at step {step} in state {state:?}"
            );
            assert!(
                !matches!(
                    state,
                    BehaviorState::Walk
                        | BehaviorState::Sit
                        | BehaviorState::Sleep
                        | BehaviorState::Falling
                ),
                "Arbolito entered {state:?} at step {step}"
            );
            assert_eq!(state, BehaviorState::Idle, "Arbolito idle step {step}");
        }
    }

    #[test]
    fn arbolito_drop_mid_screen_falls_to_that_monitors_floor() {
        let monitors = [monitor(0, 1920, 1040), monitor(1920, 3200, 1000)];
        let pet_w = 128;
        let pet_h = 128;
        let mut pet = Pet::new(1000, 200, Species::Arbolito, 42, false);
        pet.begin_drag(1000, 200);
        pet.drag_to(2300, 300);
        pet.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(
            pet.state(),
            BehaviorState::Falling,
            "a dropped Arbolito falls with gravity"
        );
        let mut landed = false;
        for _ in 0..2000 {
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() != BehaviorState::Falling {
                landed = true;
                break;
            }
        }
        assert!(landed, "Arbolito must land");
        assert_eq!(pet.state(), BehaviorState::Idle);
        assert_eq!(pet.x, 2300, "horizontal drop position is kept");
        assert_eq!(
            pet.y + pet_h,
            1000,
            "must land on the floor of the monitor it was dropped over"
        );
        let landed_at = (pet.x, pet.y);
        for _ in 0..3000 {
            pet.advance(&monitors, pet_w, pet_h);
            assert_eq!((pet.x, pet.y), landed_at);
            assert_eq!(pet.state(), BehaviorState::Idle);
        }

        let mut primary = Pet::new(900, 300, Species::Arbolito, 42, false);
        primary.begin_drag(900, 300);
        primary.drag_to(900, 400);
        primary.release_drag(&monitors, pet_w, pet_h);
        for _ in 0..2000 {
            primary.advance(&monitors, pet_w, pet_h);
            if primary.state() != BehaviorState::Falling {
                break;
            }
        }
        assert_eq!(primary.state(), BehaviorState::Idle);
        assert_eq!(
            primary.y + pet_h,
            1040,
            "dropped over the primary monitor lands on its floor"
        );
    }

    #[test]
    fn arbolito_click_plays_shake_then_returns_to_idle() {
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let mut pet = Pet::new(500, 1040 - pet_h, Species::Arbolito, 42, false);
        let frame_count = crate::sprite::frames_for(Species::Arbolito, BehaviorState::Shake).len();
        assert_eq!(frame_count, 4, "Shake has four short sway frames");
        pet.begin_drag(510, 920);
        pet.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(
            pet.state(),
            BehaviorState::Shake,
            "click without drag plays Shake"
        );
        assert_eq!(
            (pet.x, pet.y),
            (500, 1040 - pet_h),
            "Shake stays in place"
        );
        pet.update_frame(frame_count);
        let mut observed = vec![pet.frame];
        let mut returned = false;
        for _ in 0..600 {
            pet.advance(&monitors, pet_w, pet_h);
            pet.update_frame(frame_count);
            assert_ne!(pet.state(), BehaviorState::Falling);
            if pet.state() == BehaviorState::Shake {
                assert_eq!((pet.x, pet.y), (500, 1040 - pet_h));
                observed.push(pet.frame);
            } else {
                assert_eq!(pet.state(), BehaviorState::Idle);
                returned = true;
                break;
            }
        }
        assert!(returned, "Shake must return to Idle");
        assert_eq!(observed[0], 0, "Shake starts on frame 0");
        for frame in 0..frame_count {
            assert!(
                observed.contains(&frame),
                "Shake must play all frames 0..{frame_count}: {observed:?}"
            );
        }
    }

    #[test]
    fn arbolito_drag_release_falls_instead_of_staying_like_the_duck() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 500, Species::Arbolito, 42, false);
        pet.begin_drag(500, 500);
        pet.drag_to(700, 300);
        pet.release_drag(&monitors, 128, 128);
        assert_eq!(pet.state(), BehaviorState::Falling);
    }

    #[test]
    fn arbolito_click_shakes_only_on_the_floor_and_air_click_lands() {
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let floor_y = 1040;
        let mut on_floor = Pet::new(500, floor_y - pet_h, Species::Arbolito, 42, false);
        on_floor.begin_drag(510, 920);
        on_floor.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(
            on_floor.state(),
            BehaviorState::Shake,
            "a click on the floor makes Arbolito shake"
        );

        let mut falling = Pet::new(500, 200, Species::Arbolito, 42, false);
        falling.begin_drag(500, 200);
        falling.drag_to(700, 300);
        falling.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(falling.state(), BehaviorState::Falling);
        falling.advance(&monitors, pet_w, pet_h);
        assert_eq!(falling.state(), BehaviorState::Falling);
        assert!(
            falling.y + pet_h < floor_y,
            "tree must still be mid-air before the click"
        );
        let (air_x, air_y) = (falling.x, falling.y);
        falling.begin_drag(air_x, air_y);
        falling.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(
            falling.state(),
            BehaviorState::Falling,
            "a click while mid-air must follow the normal fall path, not Shake"
        );
        let mut landed = false;
        for _ in 0..2000 {
            falling.advance(&monitors, pet_w, pet_h);
            assert_ne!(
                falling.state(),
                BehaviorState::Shake,
                "Arbolito must not shake while falling"
            );
            if falling.state() == BehaviorState::Idle {
                landed = true;
                break;
            }
        }
        assert!(landed, "clicked mid-air Arbolito must land");
        assert_eq!(
            falling.y + pet_h,
            floor_y,
            "must end on the floor, never idle above it"
        );
    }

    #[test]
    fn arbolito_lights_keep_advancing_across_clicks_and_drops() {
        use crate::behavior::TICKS_PER_SECOND;
        let monitors = [monitor(0, 1920, 1040)];
        let pet_w = 128;
        let pet_h = 128;
        let idle_frames =
            crate::sprite::frames_for(Species::Arbolito, BehaviorState::Idle).len();
        assert_eq!(idle_frames, 12, "three patterns of four twinkle phases");
        let mut pet = Pet::new(500, 1040 - pet_h, Species::Arbolito, 42, false);
        pet.update_frame(idle_frames);
        let first_pattern = pet.frame / 4;
        assert_eq!(first_pattern, 0, "lights start on the first pattern");

        for _ in 0..5 * TICKS_PER_SECOND {
            pet.advance(&monitors, pet_w, pet_h);
        }
        pet.begin_drag(pet.x + 10, pet.y + 10);
        pet.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(pet.state(), BehaviorState::Shake);
        let mut resumed = false;
        for _ in 0..200 {
            pet.advance(&monitors, pet_w, pet_h);
            if pet.state() == BehaviorState::Idle {
                resumed = true;
                break;
            }
        }
        assert!(resumed, "Shake returns to Idle");
        pet.update_frame(idle_frames);
        assert_ne!(
            pet.frame, 0,
            "twinkle phase continues across Idle->Shake->Idle instead of restarting"
        );

        while pet.tick < 10 * TICKS_PER_SECOND {
            pet.advance(&monitors, pet_w, pet_h);
        }
        pet.begin_drag(pet.x, pet.y);
        pet.drag_to(pet.x, 300);
        pet.release_drag(&monitors, pet_w, pet_h);
        assert_eq!(pet.state(), BehaviorState::Falling);
        while pet.state() != BehaviorState::Idle {
            pet.advance(&monitors, pet_w, pet_h);
        }
        assert_eq!(pet.y + pet_h, 1040, "drop lands on the floor");
        while pet.tick < 20 * TICKS_PER_SECOND {
            pet.advance(&monitors, pet_w, pet_h);
        }
        pet.update_frame(idle_frames);
        let final_pattern = pet.frame / 4;
        assert_eq!(
            final_pattern, 1,
            "20 s on the tree clock reaches the chase pattern"
        );
        assert_ne!(final_pattern, first_pattern);
    }

}
