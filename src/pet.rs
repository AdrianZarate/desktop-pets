use crate::behavior::{Behavior, BehaviorState};
use crate::monitors::{self, MonitorInfo};
use crate::sprite::Species;

pub const ANIMATION_INTERVAL_TICKS: u32 = 8;
pub const BLINK_INTERVAL_TICKS: u32 = 90;
pub const BLINK_DURATION_TICKS: u32 = 8;
pub const SLEEP_ANIMATION_INTERVAL_TICKS: u32 = 24;
pub const WALK_SPEED_PX_PER_TICK: i32 = 2;
pub const GRAVITY_ACCEL: i32 = 2;
pub const TERMINAL_VELOCITY: i32 = 30;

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

/// Floor under the pet's horizontal center, clamping the center to the
/// nearest monitor when it lies in a gap or outside the desktop. Returns the
/// clamped pet-left and that monitor's work-area bottom.
pub fn resolve_floor(monitors: &[MonitorInfo], x: i32, pet_w: i32) -> Option<(i32, i32)> {
    let center_x = x + pet_w / 2;
    monitors::nearest_floor(monitors, center_x).map(|(center, floor)| (center - pet_w / 2, floor))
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
    let direction = if facing_left { -1 } else { 1 };
    let proposed_x = x + direction * WALK_SPEED_PX_PER_TICK;
    let center_x = proposed_x + pet_w / 2;
    match monitors::floor_at_x(monitors, center_x) {
        Some(floor) => {
            let resting_y = floor - pet_h;
            WalkStep {
                x: proposed_x,
                y: if resting_y < y { resting_y } else { y },
                facing_left,
                turned: false,
            }
        }
        None => WalkStep {
            x,
            y,
            facing_left: !facing_left,
            turned: true,
        },
    }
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
        }
    }

    pub fn state(&self) -> BehaviorState {
        self.behavior.state()
    }

    /// Starts a mouse drag, preserving the cursor-to-pet grab offset.
    pub fn begin_drag(&mut self, cursor_x: i32, cursor_y: i32) {
        self.drag_offset = drag_offset(self.x, self.y, cursor_x, cursor_y);
        self.vy = 0;
        self.behavior.enter_dragged();
    }

    /// Moves the pet with the cursor while preserving the grab offset.
    pub fn drag_to(&mut self, cursor_x: i32, cursor_y: i32) {
        if self.behavior.state() != BehaviorState::Dragged {
            return;
        }
        let (x, y) = dragged_position(cursor_x, cursor_y, self.drag_offset);
        self.x = x;
        self.y = y;
    }

    /// Drops a dragged pet: clamps its center to the nearest monitor when over
    /// no monitor span, then enters Falling.
    pub fn release_drag(&mut self, monitors: &[MonitorInfo], pet_w: i32) {
        if self.behavior.state() != BehaviorState::Dragged {
            return;
        }
        if let Some((clamped_x, _floor)) = resolve_floor(monitors, self.x, pet_w) {
            self.x = clamped_x;
        }
        self.vy = 0;
        self.behavior.enter_falling();
    }

    /// Reconciles this pet after the monitor/work-area layout changed.
    pub fn adjust_to_monitors(
        &mut self,
        old_monitors: &[MonitorInfo],
        new_monitors: &[MonitorInfo],
        pet_w: i32,
        pet_h: i32,
    ) {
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
            }
        } else if self.behavior.state() == BehaviorState::Falling {
            self.vy = 0;
            self.behavior.land();
        }
    }

    pub fn advance(&mut self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) {
        self.tick = self.tick.wrapping_add(1);
        match self.behavior.state() {
            BehaviorState::Dragged => {
                // Behavior countdown pauses while held; frames still animate.
                return;
            }
            BehaviorState::Falling => {
                self.step_falling(monitors, pet_w, pet_h);
                return;
            }
            _ => {}
        }

        // A pet positioned above its floor (spawn or external move) falls.
        if self.is_above_floor(monitors, pet_w, pet_h) {
            self.vy = 0;
            self.behavior.enter_falling();
            self.step_falling(monitors, pet_w, pet_h);
            return;
        }

        let previous_state = self.behavior.state();
        if let Some(next_state) = self.behavior.tick() {
            // After looking around, Zoro turns around and walks the other way.
            if previous_state == BehaviorState::Lost && next_state == BehaviorState::Walk {
                self.facing_left = !self.facing_left;
            }
        }
        if self.behavior.state() == BehaviorState::Walk {
            let step = step_walk(monitors, self.x, self.y, self.facing_left, pet_w, pet_h);
            self.x = step.x;
            self.y = step.y;
            self.facing_left = step.facing_left;
            if self.is_above_floor(monitors, pet_w, pet_h) {
                self.vy = 0;
                self.behavior.enter_falling();
            }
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
        self.frame = animation_frame(self.behavior.state(), self.tick, frame_count);
    }
}

/// Picks the animation frame for a tick. Blinking states mostly show frame 0
/// and briefly blink to frame 1; walking and sleeping cycle their frames.
pub fn animation_frame(state: BehaviorState, tick: u32, frame_count: usize) -> usize {
    if frame_count <= 1 {
        return 0;
    }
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
        BehaviorState::Walk => ((tick / ANIMATION_INTERVAL_TICKS) as usize) % frame_count,
        BehaviorState::Sleep => ((tick / SLEEP_ANIMATION_INTERVAL_TICKS) as usize) % frame_count,
        BehaviorState::Dragged => ((tick / ANIMATION_INTERVAL_TICKS) as usize) % frame_count,
        BehaviorState::Falling => ((tick / 4) as usize) % frame_count,
        BehaviorState::EatMeat
        | BehaviorState::GomuPistol
        | BehaviorState::Laugh
        | BehaviorState::JumpForJoy
        | BehaviorState::SwordTraining
        | BehaviorState::Lost
        | BehaviorState::Meditate
        | BehaviorState::DrinkSake
        | BehaviorState::Bark
        | BehaviorState::Graze
        | BehaviorState::PeckCorn => ((tick / ANIMATION_INTERVAL_TICKS) as usize) % frame_count,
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
        let mut pet = Pet::new(10, 992, Species::Cat, 42, false);
        assert_eq!(
            (pet.x, pet.y, pet.species, pet.frame),
            (10, 992, Species::Cat, 0)
        );
        assert_eq!(pet.state(), BehaviorState::Idle);
        for _ in 0..=BLINK_INTERVAL_TICKS - BLINK_DURATION_TICKS {
            pet.advance(&monitors, 48, 48);
            pet.update_frame(2);
        }
        assert_eq!(pet.frame, 1);
        assert_eq!((pet.x, pet.y), (10, 992));
    }

    #[test]
    fn pet_walks_when_state_machine_enters_walk() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(500, 992, Species::Cat, 42, false);
        for _ in 0..130 {
            pet.advance(&monitors, 48, 48);
        }
        assert_eq!(pet.state(), BehaviorState::Sit);
        assert_eq!(pet.x, 500);
        pet.advance(&monitors, 48, 48);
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
        assert_eq!(resolve_floor(&monitors, 3000, 48), Some((1975, 1080)));
        assert_eq!(resolve_floor(&monitors, -3000, 48), Some((-24, 1000)));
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
                x: 975,
                y: 992,
                falling: false,
                changed: true,
            }
        );

        let mut pet = Pet::new(1500, 992, Species::Cat, 42, false);
        pet.adjust_to_monitors(&old, &new, 48, 48);
        assert_eq!((pet.x, pet.y), (975, 992));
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
        pet.release_drag(&new, 48);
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
        pet.release_drag(&monitors, 48);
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
        pet.release_drag(&monitors, 48);
        assert_eq!(pet.state(), BehaviorState::Falling);
        assert_eq!(pet.x, 1975);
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
}
