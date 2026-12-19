use crate::behavior::{Behavior, BehaviorState};
use crate::monitors::{self, MonitorInfo};
use crate::sprite::Species;

pub const ANIMATION_INTERVAL_TICKS: u32 = 8;
pub const BLINK_INTERVAL_TICKS: u32 = 90;
pub const BLINK_DURATION_TICKS: u32 = 8;
pub const SLEEP_ANIMATION_INTERVAL_TICKS: u32 = 24;
pub const WALK_SPEED_PX_PER_TICK: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalkStep {
    pub x: i32,
    pub y: i32,
    pub facing_left: bool,
    pub turned: bool,
}

/// Advances one walking tick. The pet faces the direction of travel and snaps
/// to the work-area bottom of the monitor under its center, turning around at
/// gaps or desktop edges.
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
        Some(floor) => WalkStep {
            x: proposed_x,
            y: floor - pet_h,
            facing_left,
            turned: false,
        },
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
            behavior: Behavior::new(behavior_seed),
        }
    }

    pub fn state(&self) -> BehaviorState {
        self.behavior.state()
    }

    pub fn advance(&mut self, monitors: &[MonitorInfo], pet_w: i32, pet_h: i32) {
        self.tick = self.tick.wrapping_add(1);
        self.behavior.tick();
        if self.behavior.state() == BehaviorState::Walk {
            let step = step_walk(monitors, self.x, self.y, self.facing_left, pet_w, pet_h);
            self.x = step.x;
            self.y = step.y;
            self.facing_left = step.facing_left;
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
                ((tick / ANIMATION_INTERVAL_TICKS) as usize) % frame_count
            }
        }
        BehaviorState::Walk => ((tick / ANIMATION_INTERVAL_TICKS) as usize) % frame_count,
        BehaviorState::Sleep => ((tick / SLEEP_ANIMATION_INTERVAL_TICKS) as usize) % frame_count,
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
    fn pet_starts_idle_and_keeps_position_until_walking() {
        let monitors = [monitor(0, 1920, 1040)];
        let mut pet = Pet::new(10, 20, Species::Cat, 42, false);
        assert_eq!(
            (pet.x, pet.y, pet.species, pet.frame),
            (10, 20, Species::Cat, 0)
        );
        assert_eq!(pet.state(), BehaviorState::Idle);
        for _ in 0..=BLINK_INTERVAL_TICKS - BLINK_DURATION_TICKS {
            pet.advance(&monitors, 48, 48);
            pet.update_frame(2);
        }
        assert_eq!(pet.frame, 1);
        assert_eq!((pet.x, pet.y), (10, 20));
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
    fn walk_moves_at_fixed_speed_and_snaps_to_floor() {
        let monitors = [monitor(0, 1920, 1040)];
        let right = step_walk(&monitors, 100, 500, false, 48, 48);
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
    fn walk_snaps_to_floor_of_monitor_with_different_work_area() {
        let monitors = [monitor(0, 1000, 1000), monitor(1000, 2000, 1080)];
        let crossing = step_walk(&monitors, 974, 952, false, 48, 48);
        assert_eq!(
            crossing,
            WalkStep {
                x: 976,
                y: 1032,
                facing_left: false,
                turned: false,
            }
        );
        let already_right = step_walk(&monitors, 1200, 952, false, 48, 48);
        assert_eq!(already_right.y, 1032);
        assert_eq!(already_right.x, 1202);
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
}
