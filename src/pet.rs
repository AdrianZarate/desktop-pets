use crate::sprite::Species;

pub const ANIMATION_INTERVAL_TICKS: u32 = 8;
pub const BLINK_INTERVAL_TICKS: u32 = 90;
pub const BLINK_DURATION_TICKS: u32 = 8;

#[derive(Clone, Copy, Debug)]
pub struct Pet {
    pub x: i32,
    pub y: i32,
    pub species: Species,
    pub facing_left: bool,
    pub frame: usize,
    pub tick: u32,
}

impl Pet {
    pub fn new(x: i32, y: i32, species: Species) -> Self {
        Self {
            x,
            y,
            species,
            facing_left: false,
            frame: 0,
            tick: 0,
        }
    }

    pub fn advance_animation(&mut self, frame_count: usize) {
        self.tick = self.tick.wrapping_add(1);
        self.frame = animation_frame(self.tick, frame_count);
    }
}

/// Picks the animation frame for a tick. With two frames (normal, blink), the
/// pet mostly shows frame 0 and briefly blinks to frame 1.
pub fn animation_frame(tick: u32, frame_count: usize) -> usize {
    if frame_count <= 1 {
        return 0;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blinks_briefly_on_two_frame_sprite() {
        assert_eq!(animation_frame(0, 2), 0);
        assert_eq!(animation_frame(50, 2), 0);
        assert_eq!(animation_frame(BLINK_INTERVAL_TICKS - 1, 2), 1);
        assert_eq!(animation_frame(BLINK_INTERVAL_TICKS, 2), 0);
    }

    #[test]
    fn cycles_evenly_for_multi_frame_sprites() {
        assert_eq!(animation_frame(0, 4), 0);
        assert_eq!(animation_frame(ANIMATION_INTERVAL_TICKS, 4), 1);
        assert_eq!(animation_frame(ANIMATION_INTERVAL_TICKS * 3, 4), 3);
    }

    #[test]
    fn pet_keeps_position_and_advances_frame() {
        let mut pet = Pet::new(10, 20, Species::Cat);
        assert_eq!(
            (pet.x, pet.y, pet.species, pet.frame),
            (10, 20, Species::Cat, 0)
        );
        for _ in 0..=BLINK_INTERVAL_TICKS - BLINK_DURATION_TICKS {
            pet.advance_animation(2);
        }
        assert_eq!(pet.frame, 1);
    }
}
