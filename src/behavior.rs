use crate::sprite::Species;

/// Milliseconds between simulation ticks (~30 FPS), shared with the frame loop.
pub const FRAME_INTERVAL_MS: u32 = 33;
/// Simulation ticks per real second, derived from the frame interval.
pub const TICKS_PER_SECOND: u32 = 1000 / FRAME_INTERVAL_MS;
/// Walk (and Leclerc Drive) segment length in seconds.
pub const WALK_DURATION_SECONDS: (u32, u32) = (8, 20);
/// Idle/Sit pause length in seconds.
pub const PAUSE_DURATION_SECONDS: (u32, u32) = (2, 5);
/// Per-pet gesture timer interval in seconds.
pub const GESTURE_TIMER_SECONDS: (u32, u32) = (25, 40);
/// Number of Shambles animation frames: cast flash, fade-out, vanish,
/// fade-in, and the final normal Idle pose.
pub const SHAMBLES_FRAME_COUNT: usize = 5;
/// Index of the fully invisible vanish frame in the Shambles sequence.
pub const SHAMBLES_VANISH_FRAME: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BehaviorState {
    Idle,
    Walk,
    Sit,
    Sleep,
    Dragged,
    Falling,
    EatMeat,
    GomuPistol,
    Laugh,
    JumpForJoy,
    SwordTraining,
    Lost,
    Meditate,
    DrinkSake,
    /// Dog replacement for Sleep: barking with a "¡Guau!" bubble.
    Bark,
    /// Cow and horse replacement for Sleep: grazing on grass at their feet.
    Graze,
    /// Chicken replacement for Sleep: pecking corn kernels off the ground.
    PeckCorn,
    /// Sanji: flaming spinning kick.
    DiableJambe,
    /// Sanji: frying pan with flames and a food flip.
    Cooking,
    /// Sanji: heart eyes, noodle dance and floating hearts.
    LoveStruck,
    /// Tomoe: blue-violet kitsunebi orbiting his hand.
    FoxFire,
    /// Tomoe: sweeping the shrine with a broom and leaves.
    SweepShrine,
    /// Tomoe: turns his head away with a "¡Hmph!" bubble.
    Pout,
    /// Law: translucent blue dome expanding around him with a "ROOM" bubble.
    Room,
    /// Law: blue flash, vanishes and reappears a short distance along the floor.
    Shambles,
    /// Law: leaning on his nodachi Kikoku.
    LeanOnSword,
    /// Messi and Cristiano: kicks the ball (Messi's ball flies off and returns).
    Shot,
    /// Messi, Cristiano and Leclerc: arms up celebration.
    Celebrate,
    /// Cristiano: legs apart, deep breath before the free kick.
    FreeKickStance,
    /// Cristiano: jump with spin, lands arms out with a "¡SIUUU!" bubble.
    Siuuu,
    /// Leclerc: driving the red F1 car rightwards, faster than walking.
    Drive,
    /// Duck: tilting its head sideways as if listening.
    HeadTilt,
    /// Duck: nodding its head.
    Nod,
    /// Duck: preening its feathers.
    Preen,
    /// Duck: opening its beak with a "¡Cuac!" bubble.
    Quack,
    /// Duck: showing a short thinking phrase bubble.
    DuckThink,
    /// Duck: squashed reaction when clicked without dragging.
    Squash,
    /// Duck: pending health reminder bubble that stays until the user clicks
    /// the duck (never picked by the gesture timer).
    DuckReminder,
    /// Ace: Hiken (fire fist) thrown forward with wide flame frames.
    Hiken,
    /// Ace: Mera Mera, flames swirling around his raised arms.
    MeraMera,
    /// Ace: takes off his cowboy hat and bows politely.
    HatBow,
    /// Spiderman: classic low crouch with one hand on the floor.
    Pose,
    /// Spiderman: shoots a web line forward from his wrist.
    WebShoot,
    /// Spiderman: climbs a vertical wall (driven by the movement loop).
    ClimbWall,
    /// Spiderman: hangs from his web line and swings in an arc.
    WebSwing,
    /// Spiderman: hangs upside down from a web line held by his feet.
    HangUpsideDown,
    /// Arbolito: short click sway with all lights flashing bright.
    Shake,
    /// Asta: swings the oversized Demon-Slayer sword in an anti-magic slash.
    AstaSlash,
    /// Asta: powers up with a dark anti-magic aura.
    AstaBlackForm,
    /// Asta: throws his fist up and shouts with determined energy.
    AstaShout,
}

impl BehaviorState {
    /// Every state defined by the app (superset of any single species set).
    pub const ALL: [BehaviorState; 50] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Sit,
        BehaviorState::Sleep,
        BehaviorState::Dragged,
        BehaviorState::Falling,
        BehaviorState::EatMeat,
        BehaviorState::GomuPistol,
        BehaviorState::Laugh,
        BehaviorState::JumpForJoy,
        BehaviorState::SwordTraining,
        BehaviorState::Lost,
        BehaviorState::Meditate,
        BehaviorState::DrinkSake,
        BehaviorState::Bark,
        BehaviorState::Graze,
        BehaviorState::PeckCorn,
        BehaviorState::DiableJambe,
        BehaviorState::Cooking,
        BehaviorState::LoveStruck,
        BehaviorState::FoxFire,
        BehaviorState::SweepShrine,
        BehaviorState::Pout,
        BehaviorState::Room,
        BehaviorState::Shambles,
        BehaviorState::LeanOnSword,
        BehaviorState::Shot,
        BehaviorState::Celebrate,
        BehaviorState::FreeKickStance,
        BehaviorState::Siuuu,
        BehaviorState::Drive,
        BehaviorState::HeadTilt,
        BehaviorState::Nod,
        BehaviorState::Preen,
        BehaviorState::Quack,
        BehaviorState::DuckThink,
        BehaviorState::Squash,
        BehaviorState::DuckReminder,
        BehaviorState::Hiken,
        BehaviorState::MeraMera,
        BehaviorState::HatBow,
        BehaviorState::Pose,
        BehaviorState::WebShoot,
        BehaviorState::ClimbWall,
        BehaviorState::WebSwing,
        BehaviorState::HangUpsideDown,
        BehaviorState::Shake,
        BehaviorState::AstaSlash,
        BehaviorState::AstaBlackForm,
        BehaviorState::AstaShout,
    ];

    /// The cat is the only animal that still sleeps.
    pub const CAT_STATES: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Sit,
        BehaviorState::Sleep,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const DOG_STATES: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Sit,
        BehaviorState::Bark,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const COW_STATES: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Sit,
        BehaviorState::Graze,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const HORSE_STATES: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Sit,
        BehaviorState::Graze,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const CHICKEN_STATES: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Sit,
        BehaviorState::PeckCorn,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const LUFFY_STATES: [BehaviorState; 8] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::EatMeat,
        BehaviorState::GomuPistol,
        BehaviorState::Laugh,
        BehaviorState::JumpForJoy,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const ZORO_STATES: [BehaviorState; 8] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::SwordTraining,
        BehaviorState::Lost,
        BehaviorState::Meditate,
        BehaviorState::DrinkSake,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const SANJI_STATES: [BehaviorState; 7] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::DiableJambe,
        BehaviorState::Cooking,
        BehaviorState::LoveStruck,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const TOMOE_STATES: [BehaviorState; 7] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::FoxFire,
        BehaviorState::SweepShrine,
        BehaviorState::Pout,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const LAW_STATES: [BehaviorState; 7] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Room,
        BehaviorState::Shambles,
        BehaviorState::LeanOnSword,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const MESSI_STATES: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Shot,
        BehaviorState::Celebrate,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const CRISTIANO_STATES: [BehaviorState; 7] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::FreeKickStance,
        BehaviorState::Shot,
        BehaviorState::Siuuu,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub const LECLERC_STATES: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Drive,
        BehaviorState::Celebrate,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    /// Duck never walks, sits, sleeps or falls: it only stays in place with
    /// its own in-place animations, plus input-driven dragging and clicking.
    /// DuckReminder is forced by the wall-clock health reminders, not by the
    /// gesture timer.
    pub const DUCK_STATES: [BehaviorState; 9] = [
        BehaviorState::Idle,
        BehaviorState::Dragged,
        BehaviorState::Squash,
        BehaviorState::HeadTilt,
        BehaviorState::Nod,
        BehaviorState::Preen,
        BehaviorState::Quack,
        BehaviorState::DuckThink,
        BehaviorState::DuckReminder,
    ];

    /// Ace walks and rests like the other characters and never sits or sleeps.
    pub const ACE_STATES: [BehaviorState; 7] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Hiken,
        BehaviorState::MeraMera,
        BehaviorState::HatBow,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    /// Spiderman walks and rests like the other characters and never sits or
    /// sleeps. His gesture pool includes the in-place Pose/WebShoot and the
    /// movement moves ClimbWall, WebSwing and HangUpsideDown, which the pet
    /// drives as scripted sequences.
    pub const SPIDERMAN_STATES: [BehaviorState; 9] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Pose,
        BehaviorState::WebShoot,
        BehaviorState::ClimbWall,
        BehaviorState::WebSwing,
        BehaviorState::HangUpsideDown,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    /// Arbolito never walks, sits or sleeps: it stays still (idle lights),
    /// can be dragged, falls to the floor when dropped, and plays Shake when
    /// clicked without dragging.
    pub const ARBOLITO_STATES: [BehaviorState; 4] = [
        BehaviorState::Idle,
        BehaviorState::Dragged,
        BehaviorState::Falling,
        BehaviorState::Shake,
    ];

    /// Asta walks, rests, and uses three anti-magic gestures; he never sits or sleeps.
    pub const ASTA_STATES: [BehaviorState; 7] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::AstaSlash,
        BehaviorState::AstaBlackForm,
        BehaviorState::AstaShout,
        BehaviorState::Dragged,
        BehaviorState::Falling,
    ];

    pub fn index(self) -> usize {
        match self {
            BehaviorState::Idle => 0,
            BehaviorState::Walk => 1,
            BehaviorState::Sit => 2,
            BehaviorState::Sleep => 3,
            BehaviorState::Dragged => 4,
            BehaviorState::Falling => 5,
            BehaviorState::EatMeat => 6,
            BehaviorState::GomuPistol => 7,
            BehaviorState::Laugh => 8,
            BehaviorState::JumpForJoy => 9,
            BehaviorState::SwordTraining => 10,
            BehaviorState::Lost => 11,
            BehaviorState::Meditate => 12,
            BehaviorState::DrinkSake => 13,
            BehaviorState::Bark => 14,
            BehaviorState::Graze => 15,
            BehaviorState::PeckCorn => 16,
            BehaviorState::DiableJambe => 17,
            BehaviorState::Cooking => 18,
            BehaviorState::LoveStruck => 19,
            BehaviorState::FoxFire => 20,
            BehaviorState::SweepShrine => 21,
            BehaviorState::Pout => 22,
            BehaviorState::Room => 23,
            BehaviorState::Shambles => 24,
            BehaviorState::LeanOnSword => 25,
            BehaviorState::Shot => 26,
            BehaviorState::Celebrate => 27,
            BehaviorState::FreeKickStance => 28,
            BehaviorState::Siuuu => 29,
            BehaviorState::Drive => 30,
            BehaviorState::HeadTilt => 31,
            BehaviorState::Nod => 32,
            BehaviorState::Preen => 33,
            BehaviorState::Quack => 34,
            BehaviorState::DuckThink => 35,
            BehaviorState::Squash => 36,
            BehaviorState::DuckReminder => 37,
            BehaviorState::Hiken => 38,
            BehaviorState::MeraMera => 39,
            BehaviorState::HatBow => 40,
            BehaviorState::Pose => 41,
            BehaviorState::WebShoot => 42,
            BehaviorState::ClimbWall => 43,
            BehaviorState::WebSwing => 44,
            BehaviorState::HangUpsideDown => 45,
            BehaviorState::Shake => 46,
            BehaviorState::AstaSlash => 47,
            BehaviorState::AstaBlackForm => 48,
            BehaviorState::AstaShout => 49,
        }
    }

    pub fn duration_range(self) -> (u32, u32) {
        let tps = TICKS_PER_SECOND;
        match self {
            BehaviorState::Idle | BehaviorState::Sit => (
                PAUSE_DURATION_SECONDS.0 * tps,
                PAUSE_DURATION_SECONDS.1 * tps,
            ),
            BehaviorState::Walk | BehaviorState::Drive => {
                (WALK_DURATION_SECONDS.0 * tps, WALK_DURATION_SECONDS.1 * tps)
            }
            // Calm gestures keep their longer durations.
            BehaviorState::Sleep => (4 * tps, 10 * tps),
            BehaviorState::Dragged | BehaviorState::Falling => (0, 0),
            BehaviorState::EatMeat => (70, 110),
            // 10 frames x 8 ticks: wind-up, long stretch, hold at full
            // extension, then the snap back.
            BehaviorState::GomuPistol => (80, 80),
            BehaviorState::Laugh => (56, 72),
            BehaviorState::JumpForJoy => (45, 55),
            BehaviorState::SwordTraining => (56, 72),
            BehaviorState::Lost => (64, 72),
            BehaviorState::Meditate => (96, 140),
            BehaviorState::DrinkSake => (56, 72),
            BehaviorState::Bark | BehaviorState::Graze | BehaviorState::PeckCorn => {
                (2 * tps, 4 * tps)
            }
            BehaviorState::DiableJambe => (56, 72),
            BehaviorState::Cooking => (70, 110),
            BehaviorState::LoveStruck => (56, 72),
            BehaviorState::FoxFire => (56, 72),
            BehaviorState::SweepShrine => (70, 110),
            BehaviorState::Pout => (48, 64),
            BehaviorState::Room => (56, 72),
            // Long enough for the vanish frames and the reappear relocation.
            BehaviorState::Shambles => (40, 56),
            BehaviorState::LeanOnSword => (70, 110),
            BehaviorState::Shot => (56, 72),
            BehaviorState::Celebrate => (56, 72),
            // Short wind-up: FreeKickStance always leads into Shot.
            BehaviorState::FreeKickStance => (32, 40),
            BehaviorState::Siuuu => (56, 72),
            BehaviorState::HeadTilt
            | BehaviorState::Nod
            | BehaviorState::Preen
            | BehaviorState::Quack
            | BehaviorState::DuckThink => (2 * tps, 4 * tps),
            // Four 8-tick poses: squash, deeper squash, rebound, neutral quack.
            BehaviorState::Squash => (32, 32),
            // Pending health reminder: holds until the user acknowledges it.
            BehaviorState::DuckReminder => (0, 0),
            // Long fire-fist throw with a hold at full extension.
            BehaviorState::Hiken => (80, 80),
            BehaviorState::MeraMera => (56, 72),
            // Fixed one-shot: four 16-tick poses, ending on the hat-back-on frame.
            BehaviorState::HatBow => (64, 64),
            // One-shot crouch pose that holds its final low crouch.
            BehaviorState::Pose => (56, 72),
            // One-shot web shot with a hold at full extension.
            BehaviorState::WebShoot => (48, 64),
            // Movement cycles driven by Spiderman's wall/swing/hang moves.
            BehaviorState::ClimbWall => (56, 72),
            BehaviorState::WebSwing => (56, 72),
            BehaviorState::HangUpsideDown => (56, 72),
            // Fixed one-shot shake: four 8-tick poses for a short click sway.
            BehaviorState::Shake => (32, 32),
            BehaviorState::AstaSlash => (64, 80),
            BehaviorState::AstaBlackForm => (64, 80),
            BehaviorState::AstaShout => (56, 72),
        }
    }
}

/// Per-species duration range. All species share the walk (8-20 s) and pause
/// (2-5 s) loop ranges; gestures keep their own ranges, with the calm ones
/// (cat Sleep, Zoro Meditate) longer.
pub fn duration_range_for(_species: Species, state: BehaviorState) -> (u32, u32) {
    state.duration_range()
}

#[derive(Clone, Debug)]
pub struct Xorshift64 {
    state: u64,
}

impl Xorshift64 {
    pub const fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        Self { state }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn gen_range(&mut self, min: u32, max: u32) -> u32 {
        let span = (max - min + 1) as u64;
        min + (self.next_u64() % span) as u32
    }
}

#[derive(Clone, Debug)]
pub struct Behavior {
    species: Species,
    state: BehaviorState,
    ticks_left: u32,
    rng: Xorshift64,
    gesture_ticks_left: u32,
    in_gesture: bool,
}

impl Behavior {
    pub fn new(species: Species, seed: u64) -> Self {
        let mut rng = Xorshift64::new(seed);
        let state = BehaviorState::Idle;
        let ticks_left = pick_duration(species, state, &mut rng);
        let gesture_ticks_left = pick_gesture_timer(&mut rng);
        Self {
            species,
            state,
            ticks_left,
            rng,
            gesture_ticks_left,
            in_gesture: false,
        }
    }

    pub fn state(&self) -> BehaviorState {
        self.state
    }

    #[cfg(test)]
    pub fn ticks_remaining(&self) -> u32 {
        self.ticks_left
    }

    #[cfg(test)]
    pub fn gesture_ticks_remaining(&self) -> u32 {
        self.gesture_ticks_left
    }

    /// Enters the mouse-drag state; the behavior and gesture countdowns pause
    /// until landing, which resumes the walk/pause loop with the same timer.
    pub fn enter_dragged(&mut self) {
        self.state = BehaviorState::Dragged;
        self.in_gesture = false;
    }

    /// Enters gravity-driven falling; the countdowns stay paused.
    pub fn enter_falling(&mut self) {
        self.state = BehaviorState::Falling;
        self.in_gesture = false;
    }

    /// Lands from falling and starts a fresh Idle pause without resetting the
    /// gesture timer. Spiderman instead plays his one-shot landing Pose from
    /// frame 0, then resumes the normal loop with the same untouched gesture
    /// timer.
    pub fn land(&mut self) {
        if self.species == Species::Spiderman {
            self.state = BehaviorState::Pose;
            self.ticks_left = pick_duration(self.species, BehaviorState::Pose, &mut self.rng);
        } else {
            self.state = BehaviorState::Idle;
            self.ticks_left = pick_duration(self.species, BehaviorState::Idle, &mut self.rng);
        }
        self.in_gesture = false;
    }

    /// Enters the duck's click reaction: a short squash animation that then
    /// returns to the stationary idle loop without touching the gesture timer.
    pub fn enter_squash(&mut self) {
        self.state = BehaviorState::Squash;
        self.ticks_left = duration_range_for(self.species, BehaviorState::Squash).0;
        self.in_gesture = false;
    }

    /// Enters Arbolito's click reaction: a short stationary shake whose
    /// lights flash bright, then returns to the idle light loop.
    pub fn enter_shake(&mut self) {
        self.state = BehaviorState::Shake;
        self.ticks_left = duration_range_for(self.species, BehaviorState::Shake).0;
        self.in_gesture = false;
    }

    /// Holds the duck in the pending health reminder attention animation. The
    /// behavior countdown (gestures and phrases) pauses until acknowledged.
    pub fn enter_reminder(&mut self) {
        self.state = BehaviorState::DuckReminder;
        self.in_gesture = false;
        self.ticks_left = 0;
    }

    /// Leaves the reminder attention animation and restarts the ordinary idle
    /// loop without touching the gesture timer.
    pub fn leave_reminder(&mut self) {
        if self.state != BehaviorState::DuckReminder {
            return;
        }
        self.state = BehaviorState::Idle;
        self.ticks_left = pick_duration(self.species, BehaviorState::Idle, &mut self.rng);
        self.in_gesture = false;
    }

    /// Forces a state change with a fresh duration, used by direction-driven
    /// rules (Leclerc switches between Walk and Drive).
    pub fn force_state(&mut self, next: BehaviorState) {
        self.state = next;
        self.ticks_left = pick_duration(self.species, next, &mut self.rng);
    }

    /// Forces a scripted state change (Spiderman's approach, movement phases
    /// and return to walking) without marking it as a timer gesture. The
    /// gesture timer keeps the interval already picked when the move began.
    pub fn force_scripted_state(&mut self, next: BehaviorState) {
        self.state = next;
        self.in_gesture = false;
        self.ticks_left = pick_duration(self.species, next, &mut self.rng);
    }

    /// Draws a deterministic random number from the behavior's own generator,
    /// used by pet-level rules (Law's Shambles relocation).
    pub fn random_u64(&mut self) -> u64 {
        self.rng.next_u64()
    }

    pub fn tick(&mut self) -> Option<BehaviorState> {
        // Dragged, Falling and the reminder bubble are driven by mouse input
        // or the wall-clock reminder schedule, not by time.
        if matches!(
            self.state,
            BehaviorState::Dragged | BehaviorState::Falling | BehaviorState::DuckReminder
        ) {
            return None;
        }

        if self.species == Species::Arbolito {
            return match self.state {
                BehaviorState::Idle
                | BehaviorState::Dragged
                | BehaviorState::Falling => None,
                BehaviorState::Shake => {
                    self.ticks_left = self.ticks_left.saturating_sub(1);
                    if self.ticks_left > 0 {
                        None
                    } else {
                        self.state = BehaviorState::Idle;
                        self.ticks_left = pick_duration(self.species, self.state, &mut self.rng);
                        Some(self.state)
                    }
                }
                _ => {
                    self.state = BehaviorState::Idle;
                    self.ticks_left = pick_duration(self.species, self.state, &mut self.rng);
                    Some(self.state)
                }
            };
        }

        if self.species == Species::Duck && self.state == BehaviorState::Squash {
            self.ticks_left = self.ticks_left.saturating_sub(1);
            if self.ticks_left > 0 {
                return None;
            }
            self.state = BehaviorState::Idle;
            self.ticks_left = pick_duration(self.species, self.state, &mut self.rng);
            return Some(self.state);
        }

        if self.in_gesture {
            self.ticks_left = self.ticks_left.saturating_sub(1);
            if self.ticks_left > 0 {
                return None;
            }
            if self.species == Species::Cristiano && self.state == BehaviorState::FreeKickStance {
                // The free-kick stance is the wind-up of the same gesture.
                self.state = BehaviorState::Shot;
                self.ticks_left = pick_duration(self.species, self.state, &mut self.rng);
                return Some(self.state);
            }
            self.in_gesture = false;
            if self.species == Species::Duck {
                self.state = BehaviorState::Idle;
                self.ticks_left = pick_duration(self.species, self.state, &mut self.rng);
                return Some(self.state);
            }
            self.state = BehaviorState::Walk;
            self.ticks_left = pick_duration(self.species, self.state, &mut self.rng);
            return Some(self.state);
        }

        let state_finished = if self.ticks_left > 0 {
            self.ticks_left -= 1;
            self.ticks_left == 0
        } else {
            true
        };
        if self.gesture_ticks_left > 0 {
            self.gesture_ticks_left -= 1;
        }
        if self.gesture_ticks_left == 0 {
            let gesture = choose_gesture(self.species, &mut self.rng);
            self.state = gesture;
            self.in_gesture = true;
            self.ticks_left = pick_duration(self.species, gesture, &mut self.rng);
            self.gesture_ticks_left = pick_gesture_timer(&mut self.rng);
            return Some(gesture);
        }
        if state_finished {
            let next = if self.species == Species::Duck {
                BehaviorState::Idle
            } else if matches!(self.state, BehaviorState::Walk | BehaviorState::Drive) {
                choose_pause(self.species, &mut self.rng)
            } else {
                BehaviorState::Walk
            };
            self.state = next;
            self.ticks_left = pick_duration(self.species, next, &mut self.rng);
            return Some(next);
        }
        None
    }
}

fn pick_duration(species: Species, state: BehaviorState, rng: &mut Xorshift64) -> u32 {
    let (min, max) = duration_range_for(species, state);
    rng.gen_range(min, max)
}

fn pick_gesture_timer(rng: &mut Xorshift64) -> u32 {
    let tps = TICKS_PER_SECOND;
    rng.gen_range(GESTURE_TIMER_SECONDS.0 * tps, GESTURE_TIMER_SECONDS.1 * tps)
}

fn gesture_states(species: Species) -> &'static [BehaviorState] {
    use BehaviorState::*;
    match species {
        Species::Cat => &[Sleep],
        Species::Dog => &[Bark],
        Species::Cow | Species::Horse => &[Graze],
        Species::Chicken => &[PeckCorn],
        Species::Luffy => &[EatMeat, GomuPistol, Laugh, JumpForJoy],
        Species::Zoro => &[SwordTraining, Lost, Meditate, DrinkSake],
        Species::Sanji => &[DiableJambe, Cooking, LoveStruck],
        Species::Tomoe => &[FoxFire, SweepShrine, Pout],
        Species::Law => &[Room, Shambles, LeanOnSword],
        Species::Messi => &[Shot, Celebrate],
        // FreeKickStance always chains into Shot as one gesture.
        Species::Cristiano => &[FreeKickStance, Siuuu],
        Species::Leclerc => &[Celebrate],
        Species::Duck => &[HeadTilt, Nod, Preen, Quack, DuckThink],
        Species::Ace => &[Hiken, MeraMera, HatBow],
        Species::Spiderman => &[Pose, WebShoot, ClimbWall, WebSwing, HangUpsideDown],
        Species::Arbolito => &[],
        Species::Asta => &[AstaSlash, AstaBlackForm, AstaShout],
    }
}

fn choose_gesture(species: Species, rng: &mut Xorshift64) -> BehaviorState {
    let states = gesture_states(species);
    states[rng.gen_range(0, states.len() as u32 - 1) as usize]
}

fn choose_pause(species: Species, rng: &mut Xorshift64) -> BehaviorState {
    if species.states().contains(&BehaviorState::Sit) && rng.gen_range(0, 1) == 1 {
        BehaviorState::Sit
    } else {
        BehaviorState::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::Species;

    fn animal_species() -> [Species; 5] {
        [
            Species::Cat,
            Species::Dog,
            Species::Cow,
            Species::Horse,
            Species::Chicken,
        ]
    }

    #[test]
    fn initial_state_is_idle_with_deterministic_duration() {
        let behavior = Behavior::new(Species::Cat, 42);
        assert_eq!(behavior.state(), BehaviorState::Idle);
        assert_eq!(behavior.ticks_remaining(), 65);
    }

    #[test]
    fn deterministic_sequence_for_fixed_seed() {
        let mut a = Behavior::new(Species::Cat, 42);
        let mut b = Behavior::new(Species::Cat, 42);
        let mut transitions = Vec::new();
        for tick in 1..=800 {
            let a_transition = a.tick();
            let b_transition = b.tick();
            assert_eq!(a_transition, b_transition);
            assert_eq!(a.state(), b.state());
            assert_eq!(a.ticks_remaining(), b.ticks_remaining());
            if a_transition.is_some() {
                transitions.push((tick, a.state(), a.ticks_remaining()));
            }
        }
        assert_eq!(
            transitions,
            vec![
                (65, BehaviorState::Walk, 573),
                (638, BehaviorState::Idle, 99),
                (737, BehaviorState::Walk, 599),
            ]
        );
    }

    #[test]
    fn animals_share_the_loop_until_their_own_gesture() {
        let replacement = |species: Species| match species {
            Species::Cat => BehaviorState::Sleep,
            Species::Dog => BehaviorState::Bark,
            Species::Cow | Species::Horse => BehaviorState::Graze,
            Species::Chicken => BehaviorState::PeckCorn,
            _ => unreachable!(),
        };
        for species in animal_species() {
            let action = replacement(species);
            let mut animal = Behavior::new(species, 42);
            let mut cat = Behavior::new(Species::Cat, 42);
            let mut saw_gesture = false;
            for step in 0..5000 {
                let animal_tick = animal.tick();
                let cat_tick = cat.tick();
                let expected = cat_tick.map(|state| {
                    if state == BehaviorState::Sleep {
                        action
                    } else {
                        state
                    }
                });
                assert_eq!(animal_tick, expected, "{species:?} step {step}");
                if animal_tick == Some(action) {
                    saw_gesture = true;
                    break;
                }
            }
            assert!(saw_gesture, "{species:?} must reach {action:?}");
        }
    }

    #[test]
    fn only_the_cat_sleeps_and_every_animal_reaches_its_own_action() {
        for seed in 1..=40u64 {
            let mut cat = Behavior::new(Species::Cat, seed * 7919);
            let mut saw_cat_sleep = false;
            for _ in 0..20_000 {
                cat.tick();
                if cat.state() == BehaviorState::Sleep {
                    saw_cat_sleep = true;
                }
            }
            assert!(saw_cat_sleep, "the cat keeps sleeping (seed {seed})");
        }
        for (species, action) in [
            (Species::Dog, BehaviorState::Bark),
            (Species::Cow, BehaviorState::Graze),
            (Species::Horse, BehaviorState::Graze),
            (Species::Chicken, BehaviorState::PeckCorn),
        ] {
            let mut saw_action = 0u32;
            for seed in 1..=40u64 {
                let mut behavior = Behavior::new(species, seed * 7919);
                for _ in 0..20_000 {
                    behavior.tick();
                    assert_ne!(
                        behavior.state(),
                        BehaviorState::Sleep,
                        "{species:?} seed {seed} must never sleep"
                    );
                    assert!(
                        species.states().contains(&behavior.state()),
                        "{species:?} entered undeclared {:?}",
                        behavior.state()
                    );
                    if behavior.state() == action {
                        saw_action += 1;
                    }
                }
            }
            assert!(saw_action > 0, "{species:?} must reach {action:?}");
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let mut a = Behavior::new(Species::Cat, 42);
        let mut b = Behavior::new(Species::Cat, 43);
        let mut saw_difference = false;
        for _ in 0..500 {
            a.tick();
            b.tick();
            if a.state() != b.state() || a.ticks_remaining() != b.ticks_remaining() {
                saw_difference = true;
                break;
            }
        }
        assert!(
            saw_difference,
            "different seeds must produce different runs"
        );
    }

    #[test]
    fn durations_stay_in_range_and_sleep_only_follows_the_loop() {
        let mut behavior = Behavior::new(Species::Cat, 7);
        let mut previous = behavior.state();
        let mut elapsed = 0;
        let initial = BehaviorState::duration_range(previous);
        assert!((initial.0..=initial.1).contains(&behavior.ticks_remaining()));

        for _ in 0..100_000 {
            elapsed += 1;
            if let Some(next) = behavior.tick() {
                let previous_is_loop = is_loop_state(previous);
                let next_is_gesture = gesture_states(Species::Cat).contains(&next);
                if previous_is_loop && next_is_gesture {
                    let (_, max) = BehaviorState::duration_range(previous);
                    assert!(
                        elapsed >= 1 && elapsed <= max,
                        "{previous:?} interrupted after {elapsed}, expected <= {max}"
                    );
                } else {
                    let (min, max) = BehaviorState::duration_range(previous);
                    assert!(
                        (min..=max).contains(&elapsed),
                        "{previous:?} lasted {elapsed} ticks, expected {min}..={max}"
                    );
                }
                if next == BehaviorState::Sleep {
                    assert!(
                        previous_is_loop,
                        "Sleep must only follow a loop state, came from {previous:?}"
                    );
                }
                let (next_min, next_max) = BehaviorState::duration_range(next);
                assert!(
                    (next_min..=next_max).contains(&behavior.ticks_remaining()),
                    "{next:?} duration {} not in {next_min}..={next_max}",
                    behavior.ticks_remaining()
                );
                previous = next;
                elapsed = 0;
            }
        }
    }

    #[test]
    fn reaches_every_state_and_walks_most_over_time() {
        let mut behavior = Behavior::new(Species::Cat, 7);
        let mut counts = vec![0u32; BehaviorState::ALL.len()];
        for _ in 0..100_000 {
            behavior.tick();
            counts[behavior.state().index()] += 1;
        }
        assert!(counts[..4].iter().all(|&count| count > 0), "{counts:?}");
        assert_eq!(counts[4], 0, "dragged is input-driven");
        assert_eq!(counts[5], 0, "falling is physics-driven");
        assert!(
            counts[1] > counts[0] && counts[1] > counts[2] && counts[1] > counts[3],
            "walk should be the most common state: {counts:?}"
        );
    }

    #[test]
    fn luffy_and_zoro_never_enter_sit_or_sleep() {
        for species in [Species::Luffy, Species::Zoro] {
            let allowed = species.states();
            for seed in 1..=40u64 {
                let mut behavior = Behavior::new(species, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                for step in 0..20_000 {
                    behavior.tick();
                    let state = behavior.state();
                    assert!(
                        allowed.contains(&state),
                        "{species:?} seed {seed} step {step} entered {state:?}"
                    );
                    assert!(
                        !matches!(state, BehaviorState::Sit | BehaviorState::Sleep),
                        "{species:?} seed {seed} step {step} entered {state:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn luffy_and_zoro_reach_every_characteristic_state() {
        for species in [Species::Luffy, Species::Zoro] {
            let mut counts = vec![0u32; BehaviorState::ALL.len()];
            for seed in 1..=10u64 {
                let mut behavior = Behavior::new(species, seed * 7919);
                for _ in 0..30_000 {
                    behavior.tick();
                    counts[behavior.state().index()] += 1;
                }
            }
            for state in species.states() {
                if matches!(state, BehaviorState::Dragged | BehaviorState::Falling) {
                    assert_eq!(counts[state.index()], 0, "{species:?} {state:?}");
                    continue;
                }
                assert!(
                    counts[state.index()] > 0,
                    "{species:?} never reached {state:?}: {counts:?}"
                );
            }
        }
    }

    #[test]
    fn character_transitions_respect_durations_and_gesture_loop() {
        for species in [Species::Luffy, Species::Zoro] {
            let allowed = species.states();
            let mut behavior = Behavior::new(species, 99);
            let mut previous = behavior.state();
            let mut elapsed = 0u32;
            for _ in 0..100_000 {
                elapsed += 1;
                if let Some(next) = behavior.tick() {
                    assert!(allowed.contains(&next), "{species:?} -> {next:?}");
                    assert_ne!(
                        next,
                        BehaviorState::Sit,
                        "{species:?} must never sit like an animal"
                    );
                    assert_ne!(
                        next,
                        BehaviorState::Sleep,
                        "{species:?} must never sleep like an animal"
                    );
                    let (min, max) = duration_range_for(species, previous);
                    if is_loop_state(previous) && gesture_states(species).contains(&next) {
                        assert!(
                            elapsed >= 1 && elapsed <= max,
                            "{species:?} {previous:?} interrupted after {elapsed}, expected <= {max}"
                        );
                    } else {
                        assert!(
                            (min..=max).contains(&elapsed),
                            "{species:?} {previous:?} lasted {elapsed}, expected {min}..={max}"
                        );
                    }
                    let (next_min, next_max) = duration_range_for(species, next);
                    assert!(
                        (next_min..=next_max).contains(&behavior.ticks_remaining()),
                        "{species:?} {next:?} duration {} not in {next_min}..={next_max}",
                        behavior.ticks_remaining()
                    );
                    previous = next;
                    elapsed = 0;
                }
            }
        }
    }

    #[test]
    fn luffy_gomu_pistol_keeps_its_characteristic_duration() {
        let (min, max) = duration_range_for(Species::Luffy, BehaviorState::GomuPistol);
        assert_eq!((min, max), (80, 80));
        assert!(min >= 64, "GomuPistol must stay dramatic: {min}..={max}");
    }

    #[test]
    fn zoro_lost_always_leads_back_to_walk() {
        let mut saw_lost = false;
        for seed in 1..=20u64 {
            let mut behavior = Behavior::new(Species::Zoro, seed * 104_729);
            let mut previous = behavior.state();
            for _ in 0..30_000 {
                if let Some(next) = behavior.tick() {
                    if previous == BehaviorState::Lost {
                        assert_eq!(next, BehaviorState::Walk, "lost must walk away");
                        saw_lost = true;
                    }
                    previous = next;
                }
            }
        }
        assert!(saw_lost, "Zoro must get lost eventually");
    }

    #[test]
    fn state_sets_are_species_specific() {
        assert_eq!(BehaviorState::CAT_STATES.len(), 6);
        assert_eq!(BehaviorState::DOG_STATES.len(), 6);
        assert_eq!(BehaviorState::COW_STATES.len(), 6);
        assert_eq!(BehaviorState::HORSE_STATES.len(), 6);
        assert_eq!(BehaviorState::CHICKEN_STATES.len(), 6);
        assert!(BehaviorState::CAT_STATES.contains(&BehaviorState::Sleep));
        assert!(BehaviorState::DOG_STATES.contains(&BehaviorState::Bark));
        assert!(BehaviorState::COW_STATES.contains(&BehaviorState::Graze));
        assert!(BehaviorState::HORSE_STATES.contains(&BehaviorState::Graze));
        assert!(BehaviorState::CHICKEN_STATES.contains(&BehaviorState::PeckCorn));
        for species in animal_species() {
            if species != Species::Cat {
                assert!(!species.states().contains(&BehaviorState::Sleep));
            }
            assert!(!species.states().contains(&BehaviorState::Bark) || species == Species::Dog);
            assert!(
                !species.states().contains(&BehaviorState::PeckCorn) || species == Species::Chicken
            );
        }
        assert_eq!(BehaviorState::LUFFY_STATES.len(), 8);
        assert_eq!(BehaviorState::ZORO_STATES.len(), 8);
        for state in [
            BehaviorState::EatMeat,
            BehaviorState::GomuPistol,
            BehaviorState::Laugh,
            BehaviorState::JumpForJoy,
        ] {
            assert!(Species::Luffy.states().contains(&state));
        }
        for state in [
            BehaviorState::SwordTraining,
            BehaviorState::Lost,
            BehaviorState::Meditate,
            BehaviorState::DrinkSake,
        ] {
            assert!(Species::Zoro.states().contains(&state));
        }
        assert!(!Species::Luffy
            .states()
            .contains(&BehaviorState::SwordTraining));
        assert!(!Species::Zoro.states().contains(&BehaviorState::EatMeat));
    }

    fn new_character_species() -> [Species; 8] {
        [
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
            Species::Ace,
            Species::Spiderman,
        ]
    }

    #[test]
    fn new_characters_never_sit_or_sleep_and_respect_durations() {
        for species in new_character_species() {
            let allowed = species.states();
            for seed in 1..=40u64 {
                let mut behavior = Behavior::new(species, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let mut previous = behavior.state();
                let mut elapsed = 0u32;
                for step in 0..20_000 {
                    elapsed += 1;
                    if let Some(next) = behavior.tick() {
                        assert!(allowed.contains(&next), "{species:?} -> {next:?}");
                        assert!(
                            !matches!(next, BehaviorState::Sit | BehaviorState::Sleep),
                            "{species:?} seed {seed} step {step} entered {next:?}"
                        );
                        let (min, max) = duration_range_for(species, previous);
                        if is_loop_state(previous) && gesture_states(species).contains(&next) {
                            assert!(
                                elapsed >= 1 && elapsed <= max,
                                "{species:?} {previous:?} interrupted after {elapsed}, expected <= {max}"
                            );
                        } else {
                            assert!(
                                (min..=max).contains(&elapsed),
                                "{species:?} {previous:?} lasted {elapsed}, expected {min}..={max}"
                            );
                        }
                        let (next_min, next_max) = duration_range_for(species, next);
                        assert!(
                            (next_min..=next_max).contains(&behavior.ticks_remaining()),
                            "{species:?} {next:?} duration {} not in {next_min}..={next_max}",
                            behavior.ticks_remaining()
                        );
                        previous = next;
                        elapsed = 0;
                    }
                    let state = behavior.state();
                    assert!(allowed.contains(&state), "{species:?} in {state:?}");
                    assert!(!matches!(state, BehaviorState::Sit | BehaviorState::Sleep));
                }
            }
        }
    }

    #[test]
    fn new_characters_reach_every_characteristic_state() {
        for species in new_character_species() {
            let mut counts = vec![0u64; BehaviorState::ALL.len()];
            for seed in 1..=10u64 {
                let mut behavior = Behavior::new(species, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                for _ in 0..30_000 {
                    behavior.tick();
                    counts[behavior.state().index()] += 1;
                }
            }
            for state in species.states() {
                if matches!(state, BehaviorState::Dragged | BehaviorState::Falling) {
                    assert_eq!(counts[state.index()], 0, "{species:?} {state:?}");
                    continue;
                }
                if species == Species::Leclerc && *state == BehaviorState::Drive {
                    // Drive is produced by the pet's direction sync, not the
                    // species-agnostic behavior loop.
                    continue;
                }
                assert!(
                    counts[state.index()] > 0,
                    "{species:?} never reached {state:?}: {counts:?}"
                );
            }
        }
    }

    #[test]
    fn cristiano_free_kick_stance_is_always_followed_by_shot() {
        let mut saw_stance = false;
        for seed in 1..=20u64 {
            let mut behavior = Behavior::new(Species::Cristiano, seed * 104_729);
            let mut previous = behavior.state();
            for _ in 0..30_000 {
                if let Some(next) = behavior.tick() {
                    if previous == BehaviorState::FreeKickStance {
                        assert_eq!(next, BehaviorState::Shot, "stance must lead to Shot");
                        saw_stance = true;
                    }
                    previous = next;
                }
            }
        }
        assert!(saw_stance, "Cristiano must take free-kick stances");
    }

    #[test]
    fn leclerc_celebrates_from_the_loop_only() {
        let mut saw_celebrate = false;
        for seed in 1..=20u64 {
            let mut behavior = Behavior::new(Species::Leclerc, seed * 104_729);
            let mut previous = behavior.state();
            for _ in 0..30_000 {
                if let Some(next) = behavior.tick() {
                    if next == BehaviorState::Celebrate {
                        assert!(is_loop_state(previous), "Celebrate came from {previous:?}");
                        saw_celebrate = true;
                    }
                    previous = next;
                }
            }
        }
        assert!(saw_celebrate, "Leclerc must celebrate");
    }

    #[test]
    fn law_shambles_lasts_long_enough_for_the_reappear_frame() {
        let (min, max) = duration_range_for(Species::Law, BehaviorState::Shambles);
        assert!(min >= 40, "Shambles must allow vanish and reappear: {min}");
        assert!(max >= min);
    }

    #[test]
    fn spiderman_land_plays_pose_without_touching_the_gesture_timer() {
        let mut behavior = Behavior::new(Species::Spiderman, 42);
        for _ in 0..10 {
            behavior.tick();
        }
        let gesture_remaining = behavior.gesture_ticks_remaining();
        behavior.enter_dragged();
        behavior.enter_falling();
        assert_eq!(behavior.tick(), None);
        assert_eq!(behavior.gesture_ticks_remaining(), gesture_remaining);

        behavior.land();
        assert_eq!(behavior.state(), BehaviorState::Pose);
        assert_eq!(behavior.gesture_ticks_remaining(), gesture_remaining);
        let (min, max) = duration_range_for(Species::Spiderman, BehaviorState::Pose);
        assert!((min..=max).contains(&behavior.ticks_remaining()));
        let duration = behavior.ticks_remaining();
        for _ in 1..duration {
            assert_eq!(behavior.tick(), None);
            assert_eq!(behavior.state(), BehaviorState::Pose);
        }
        assert_eq!(behavior.tick(), Some(BehaviorState::Walk));
        assert_eq!(
            behavior.gesture_ticks_remaining(),
            gesture_remaining - duration,
            "the landing Pose must not reset or shorten the gesture timer"
        );
    }

    #[test]
    fn dragged_pauses_timer_and_transitions_through_falling_to_idle() {
        for species in [Species::Cat, Species::Luffy, Species::Zoro, Species::Duck] {
            let mut behavior = Behavior::new(species, 42);
            for _ in 0..10 {
                behavior.tick();
            }
            let remaining = behavior.ticks_remaining();
            let gesture_remaining = behavior.gesture_ticks_remaining();

            behavior.enter_dragged();
            assert_eq!(behavior.state(), BehaviorState::Dragged);
            for _ in 0..100 {
                assert_eq!(behavior.tick(), None);
            }
            assert_eq!(behavior.state(), BehaviorState::Dragged);
            assert_eq!(behavior.ticks_remaining(), remaining);
            assert_eq!(behavior.gesture_ticks_remaining(), gesture_remaining);

            behavior.enter_falling();
            assert_eq!(behavior.state(), BehaviorState::Falling);
            assert_eq!(behavior.tick(), None);
            assert_eq!(behavior.state(), BehaviorState::Falling);
            assert_eq!(behavior.ticks_remaining(), remaining);
            assert_eq!(behavior.gesture_ticks_remaining(), gesture_remaining);

            behavior.land();
            assert_eq!(behavior.state(), BehaviorState::Idle);
            assert_eq!(behavior.gesture_ticks_remaining(), gesture_remaining);
            let (min, max) = duration_range_for(species, BehaviorState::Idle);
            assert!((min..=max).contains(&behavior.ticks_remaining()));
            let fresh = behavior.ticks_remaining();
            assert_eq!(behavior.tick(), None);
            assert_eq!(behavior.ticks_remaining(), fresh - 1);
        }
    }

    fn all_species() -> [Species; 18] {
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

    fn is_loop_state(state: BehaviorState) -> bool {
        matches!(
            state,
            BehaviorState::Idle | BehaviorState::Sit | BehaviorState::Walk | BehaviorState::Drive
        )
    }

    fn expected_gesture_states(species: Species) -> &'static [BehaviorState] {
        use BehaviorState::*;
        match species {
            Species::Cat => &[Sleep],
            Species::Dog => &[Bark],
            Species::Cow | Species::Horse => &[Graze],
            Species::Chicken => &[PeckCorn],
            Species::Luffy => &[EatMeat, GomuPistol, Laugh, JumpForJoy],
            Species::Zoro => &[SwordTraining, Lost, Meditate, DrinkSake],
            Species::Sanji => &[DiableJambe, Cooking, LoveStruck],
            Species::Tomoe => &[FoxFire, SweepShrine, Pout],
            Species::Law => &[Room, Shambles, LeanOnSword],
            Species::Messi => &[Shot, Celebrate],
            Species::Cristiano => &[FreeKickStance, Shot, Siuuu],
            Species::Leclerc => &[Celebrate],
            Species::Duck => &[HeadTilt, Nod, Preen, Quack, DuckThink],
            Species::Ace => &[Hiken, MeraMera, HatBow],
            Species::Spiderman => &[Pose, WebShoot, ClimbWall, WebSwing, HangUpsideDown],
            Species::Arbolito => &[],
            Species::Asta => &[AstaSlash, AstaBlackForm, AstaShout],
        }
    }

    fn expected_gesture_starts(species: Species) -> &'static [BehaviorState] {
        use BehaviorState::*;
        match species {
            Species::Cristiano => &[FreeKickStance, Siuuu],
            other => expected_gesture_states(other),
        }
    }

    #[test]
    fn gestures_start_only_on_the_25_to_40_second_timer() {
        let tps = TICKS_PER_SECOND;
        let min_timer = GESTURE_TIMER_SECONDS.0 * tps;
        let max_timer = GESTURE_TIMER_SECONDS.1 * tps;
        for (index, species) in all_species().into_iter().enumerate() {
            if species == Species::Arbolito {
                let mut behavior = Behavior::new(species, 101);
                for _ in 0..600 * tps {
                    behavior.tick();
                    assert_eq!(
                        behavior.state(),
                        BehaviorState::Idle,
                        "Arbolito has no timer gestures and never leaves Idle"
                    );
                }
                continue;
            }
            let max_gesture_ticks = if species == Species::Cristiano {
                duration_range_for(species, BehaviorState::FreeKickStance).1
                    + duration_range_for(species, BehaviorState::Shot).1
            } else {
                expected_gesture_states(species)
                    .iter()
                    .map(|&state| duration_range_for(species, state).1)
                    .max()
                    .unwrap()
            };
            let seed = 101 + (index as u64 + 1) * 7919;
            let mut behavior = Behavior::new(species, seed);
            let mut previous = behavior.state();
            let mut starts = Vec::new();
            for tick in 1..=600 * tps {
                if let Some(next) = behavior.tick() {
                    if is_loop_state(previous) && expected_gesture_starts(species).contains(&next) {
                        starts.push(tick);
                    }
                    previous = next;
                }
            }
            assert!(
                starts.len() >= 10,
                "{species:?} should gesture every ~30 s over 10 min: {starts:?}"
            );
            let mut last = 0u32;
            for start in starts {
                let interval = start - last;
                assert!(
                    interval >= min_timer,
                    "{species:?} gesture interval {interval} ticks < {min_timer}"
                );
                assert!(
                    interval <= max_timer + max_gesture_ticks + 1,
                    "{species:?} gesture interval {interval} ticks > {} (gesture duration up to {max_gesture_ticks})",
                    max_timer + max_gesture_ticks + 1
                );
                last = start;
            }
        }
    }

    #[test]
    fn walk_and_pause_segments_keep_the_new_durations() {
        let tps = TICKS_PER_SECOND;
        let walk_low = WALK_DURATION_SECONDS.0 * tps;
        let walk_high = WALK_DURATION_SECONDS.1 * tps;
        let pause_low = PAUSE_DURATION_SECONDS.0 * tps;
        let pause_high = PAUSE_DURATION_SECONDS.1 * tps;
        for (index, species) in all_species().into_iter().enumerate() {
            if matches!(species, Species::Duck | Species::Arbolito) {
                // Stationary species never walk; the duck is covered by
                // `duck_never_walks_and_gestures_only_on_the_timer` and the
                // tree by `arbolito_never_walks_and_shake_returns_to_idle`.
                continue;
            }
            let seed = 211 + (index as u64 + 1) * 7919;
            let mut behavior = Behavior::new(species, seed);
            let mut previous = behavior.state();
            let mut entered_tick = 0u32;
            let mut saw_walk_segment = false;
            let mut saw_pause_segment = false;
            for tick in 1..=600 * tps {
                if let Some(next) = behavior.tick() {
                    let elapsed = tick - entered_tick;
                    let next_is_gesture = expected_gesture_states(species).contains(&next);
                    if matches!(previous, BehaviorState::Walk | BehaviorState::Drive) {
                        if matches!(next, BehaviorState::Idle | BehaviorState::Sit) {
                            assert!(
                                (walk_low..=walk_high).contains(&elapsed),
                                "{species:?} walk lasted {elapsed} ticks, expected {walk_low}..={walk_high}"
                            );
                            saw_walk_segment = true;
                        } else if next_is_gesture {
                            assert!(
                                elapsed <= walk_high,
                                "{species:?} walk interrupted after {elapsed} ticks > {walk_high}"
                            );
                        }
                    }
                    if matches!(previous, BehaviorState::Idle | BehaviorState::Sit) {
                        if matches!(next, BehaviorState::Walk | BehaviorState::Drive) {
                            assert!(
                                (pause_low..=pause_high).contains(&elapsed),
                                "{species:?} pause lasted {elapsed} ticks, expected {pause_low}..={pause_high}"
                            );
                            saw_pause_segment = true;
                        } else if next_is_gesture {
                            assert!(
                                elapsed <= pause_high,
                                "{species:?} pause interrupted after {elapsed} ticks > {pause_high}"
                            );
                        }
                    }
                    previous = next;
                    entered_tick = tick;
                }
            }
            assert!(
                saw_walk_segment,
                "{species:?} must finish at least one full walk segment"
            );
            assert!(
                saw_pause_segment,
                "{species:?} must finish at least one full pause segment"
            );
        }
    }

    #[test]
    fn gesture_states_only_start_when_the_timer_fires() {
        let tps = TICKS_PER_SECOND;
        let min_timer = GESTURE_TIMER_SECONDS.0 * tps;
        let max_timer = GESTURE_TIMER_SECONDS.1 * tps;
        for (index, species) in all_species().into_iter().enumerate() {
            if species == Species::Arbolito {
                let mut behavior = Behavior::new(species, 331);
                for _ in 0..180 * tps {
                    behavior.tick();
                    assert_eq!(behavior.state(), BehaviorState::Idle);
                }
                continue;
            }
            let seed = 331 + (index as u64 + 1) * 7919;
            let mut behavior = Behavior::new(species, seed);
            let mut previous = behavior.state();
            let mut first_gesture_tick = None;
            for tick in 1..=180 * tps {
                if let Some(next) = behavior.tick() {
                    let next_is_gesture = expected_gesture_states(species).contains(&next);
                    if next_is_gesture {
                        if species == Species::Cristiano
                            && next == BehaviorState::Shot
                            && previous == BehaviorState::FreeKickStance
                        {
                            // Continuation of the same free-kick gesture.
                        } else if is_loop_state(previous) {
                            assert!(
                                expected_gesture_starts(species).contains(&next),
                                "{species:?} entered {next:?} from loop"
                            );
                            first_gesture_tick.get_or_insert(tick);
                        } else {
                            panic!(
                                "{species:?} gesture {next:?} started from non-loop {previous:?}"
                            );
                        }
                    } else if !is_loop_state(previous) && is_loop_state(next) {
                        let expected_next = if species == Species::Duck {
                            BehaviorState::Idle
                        } else {
                            BehaviorState::Walk
                        };
                        assert_eq!(
                            next, expected_next,
                            "{species:?} gesture {previous:?} must return to its rest loop"
                        );
                    }
                    previous = next;
                }
            }
            let first = first_gesture_tick.expect("must gesture");
            assert!(
                first >= min_timer,
                "{species:?} first gesture at tick {first} before {min_timer}"
            );
            assert!(
                first <= max_timer + 2,
                "{species:?} first gesture at tick {first} after {max_timer}"
            );
        }
    }

    #[test]
    fn each_species_gesture_set_is_exactly_as_specified() {
        let tps = TICKS_PER_SECOND;
        for (index, species) in all_species().into_iter().enumerate() {
            let mut observed: Vec<BehaviorState> = Vec::new();
            for attempt in 0..4u64 {
                let seed = 443 + (index as u64 + 1) * 1009 + attempt * 7919;
                let mut behavior = Behavior::new(species, seed);
                let mut previous = behavior.state();
                for _ in 0..600 * tps {
                    if let Some(next) = behavior.tick() {
                        if species == Species::Cristiano && next == BehaviorState::Shot {
                            assert_eq!(
                                previous,
                                BehaviorState::FreeKickStance,
                                "Cristiano Shot must only follow FreeKickStance"
                            );
                        }
                        previous = next;
                    }
                    let state = behavior.state();
                    let allowed = is_loop_state(state)
                        || (state == BehaviorState::Sit
                            && species.states().contains(&BehaviorState::Sit))
                        || expected_gesture_states(species).contains(&state);
                    assert!(allowed, "{species:?} entered unexpected state {state:?}");
                    if expected_gesture_states(species).contains(&state)
                        && !observed.contains(&state)
                    {
                        observed.push(state);
                    }
                }
            }
            for &expected in expected_gesture_states(species) {
                assert!(
                    observed.contains(&expected),
                    "{species:?} never performed {expected:?}; observed {observed:?}"
                );
            }
            for &seen in &observed {
                assert!(
                    expected_gesture_states(species).contains(&seen),
                    "{species:?} performed unexpected gesture {seen:?}"
                );
            }
        }
    }

    #[test]
    fn pets_with_different_seeds_do_not_sync_their_gestures() {
        let tps = TICKS_PER_SECOND;
        for (index, species) in all_species().into_iter().enumerate() {
            if species == Species::Arbolito {
                continue;
            }
            let base = 557 + (index as u64 + 1) * 7919;
            let mut starts = [Vec::new(), Vec::new()];
            for (pet_index, seed) in [base, base + 1].into_iter().enumerate() {
                let mut behavior = Behavior::new(species, seed);
                let mut previous = behavior.state();
                for tick in 1..=180 * tps {
                    if let Some(next) = behavior.tick() {
                        if is_loop_state(previous)
                            && expected_gesture_starts(species).contains(&next)
                        {
                            starts[pet_index].push(tick);
                        }
                        previous = next;
                    }
                }
            }
            assert!(!starts[0].is_empty() && !starts[1].is_empty());
            for &tick in &starts[0] {
                assert!(
                    !starts[1].contains(&tick),
                    "{species:?} pets with different seeds synced a gesture at tick {tick}"
                );
            }
        }
    }

    #[test]
    fn duck_never_walks_and_gestures_only_on_the_timer() {
        use BehaviorState::*;
        let tps = TICKS_PER_SECOND;
        let gestures = [HeadTilt, Nod, Preen, Quack, DuckThink];
        assert_eq!(gesture_states(Species::Duck), &gestures);
        for unexpected in [
            BehaviorState::Sleep,
            BehaviorState::Bark,
            BehaviorState::Graze,
            BehaviorState::PeckCorn,
            BehaviorState::Shambles,
            BehaviorState::Drive,
            BehaviorState::Squash,
        ] {
            assert!(
                !gesture_states(Species::Duck).contains(&unexpected),
                "duck gesture set must not contain {unexpected:?}"
            );
        }
        let pause_min = PAUSE_DURATION_SECONDS.0 * tps;
        let pause_max = PAUSE_DURATION_SECONDS.1 * tps;
        let timer_min = GESTURE_TIMER_SECONDS.0 * tps;
        let timer_max = GESTURE_TIMER_SECONDS.1 * tps;
        let mut observed: Vec<BehaviorState> = Vec::new();
        for seed in 1..=20u64 {
            let mut behavior = Behavior::new(Species::Duck, seed * 7919);
            let mut previous = behavior.state();
            let mut elapsed = 0u32;
            let mut last_gesture_start: Option<u32> = None;
            let mut current_tick = 0u32;
            let mut saw_idle_segment = false;
            for _ in 0..600 * tps {
                current_tick += 1;
                elapsed += 1;
                if let Some(next) = behavior.tick() {
                    assert!(
                        BehaviorState::DUCK_STATES.contains(&next),
                        "duck seed {seed} entered {next:?}"
                    );
                    assert!(
                        !matches!(
                            next,
                            BehaviorState::Walk
                                | BehaviorState::Sit
                                | BehaviorState::Sleep
                                | BehaviorState::Falling
                        ),
                        "duck must never walk, sit, sleep or fall: {next:?}"
                    );
                    let next_is_gesture = gestures.contains(&next);
                    if previous == BehaviorState::Idle && next == BehaviorState::Idle {
                        assert!(
                            (pause_min..=pause_max).contains(&elapsed),
                            "duck idle lasted {elapsed}, expected {pause_min}..={pause_max}"
                        );
                        saw_idle_segment = true;
                    }
                    if previous == BehaviorState::Idle && next_is_gesture {
                        assert!(
                            elapsed <= pause_max,
                            "duck idle interrupted after {elapsed} > {pause_max}"
                        );
                        if let Some(last) = last_gesture_start {
                            let interval = current_tick - last;
                            assert!(
                                interval >= timer_min,
                                "duck gesture interval {interval} < {timer_min}"
                            );
                            assert!(
                                interval <= timer_max * 2,
                                "duck gesture interval suspiciously long: {interval}"
                            );
                        }
                        last_gesture_start = Some(current_tick);
                        if !observed.contains(&next) {
                            observed.push(next);
                        }
                    }
                    if next_is_gesture {
                        let (min, max) = duration_range_for(Species::Duck, next);
                        assert!((min..=max).contains(&behavior.ticks_remaining()));
                    }
                    if gestures.contains(&previous) && !next_is_gesture {
                        assert_eq!(
                            next,
                            BehaviorState::Idle,
                            "duck gesture must return to Idle"
                        );
                    }
                    previous = next;
                    elapsed = 0;
                }
            }
            assert!(
                saw_idle_segment,
                "duck seed {seed} must complete idle pauses"
            );
        }
        for gesture in gestures {
            assert!(
                observed.contains(&gesture),
                "duck never performed {gesture:?}; observed {observed:?}"
            );
        }
    }

    #[test]
    fn gesture_durations_stay_short_except_calm_gestures() {
        let tps = TICKS_PER_SECOND;
        for species in all_species() {
            for &state in expected_gesture_states(species) {
                let (_, max) = duration_range_for(species, state);
                if matches!(state, BehaviorState::Sleep | BehaviorState::Meditate) {
                    continue;
                }
                assert!(
                    max <= 4 * tps,
                    "{species:?} {state:?} max duration {max} > 4 s ({})",
                    4 * tps
                );
            }
        }
        assert_eq!(
            duration_range_for(Species::Cat, BehaviorState::Sleep),
            (4 * tps, 10 * tps),
            "cat Sleep keeps its long calm duration"
        );
        assert_eq!(
            duration_range_for(Species::Zoro, BehaviorState::Meditate),
            (96, 140),
            "Zoro Meditate keeps its long calm duration"
        );
    }

    #[test]
    fn ace_gesture_set_is_exactly_hiken_meramera_and_hatbow() {
        use BehaviorState::*;
        assert_eq!(
            gesture_states(Species::Ace),
            &[Hiken, MeraMera, HatBow],
            "Ace's gesture pool must be exactly Hiken, MeraMera and HatBow"
        );
        assert_eq!(
            expected_gesture_states(Species::Ace),
            &[Hiken, MeraMera, HatBow]
        );
        for unexpected in [
            Idle,
            Walk,
            Sit,
            Sleep,
            Dragged,
            Falling,
            GomuPistol,
            DiableJambe,
            Room,
            Squash,
        ] {
            assert!(
                !gesture_states(Species::Ace).contains(&unexpected),
                "Ace's gesture pool must not include {unexpected:?}"
            );
        }
        let tps = TICKS_PER_SECOND;
        let mut observed: Vec<BehaviorState> = Vec::new();
        for seed in 1..=8u64 {
            let mut behavior = Behavior::new(Species::Ace, seed * 104_729);
            for _ in 0..600 * tps {
                behavior.tick();
                let state = behavior.state();
                assert!(
                    Species::Ace.states().contains(&state),
                    "Ace entered undeclared {state:?}"
                );
                assert!(
                    !matches!(state, Sit | Sleep),
                    "Ace must never sit or sleep like an animal"
                );
                if gesture_states(Species::Ace).contains(&state) && !observed.contains(&state) {
                    observed.push(state);
                }
            }
        }
        for gesture in [Hiken, MeraMera, HatBow] {
            assert!(
                observed.contains(&gesture),
                "Ace never performed {gesture:?}; observed {observed:?}"
            );
        }
        for gesture in &observed {
            assert!(
                gesture_states(Species::Ace).contains(gesture),
                "Ace performed unexpected gesture {gesture:?}"
            );
        }
        for gesture in [Hiken, MeraMera, HatBow] {
            let (min, max) = duration_range_for(Species::Ace, gesture);
            assert!(min >= 1, "{gesture:?} needs a positive duration");
            assert!(
                max <= 4 * tps,
                "{gesture:?} must stay within 4 seconds, got {max}"
            );
        }
    }

    #[test]
    fn asta_uses_only_its_three_characteristic_gestures() {
        use BehaviorState::*;
        let expected = [AstaSlash, AstaBlackForm, AstaShout];
        assert_eq!(gesture_states(Species::Asta), &expected);
        assert_eq!(expected_gesture_states(Species::Asta), &expected);
        let mut behavior = Behavior::new(Species::Asta, 41);
        for _ in 0..600 * TICKS_PER_SECOND {
            behavior.tick();
            assert!(Species::Asta.states().contains(&behavior.state()));
            assert!(!matches!(behavior.state(), Sit | Sleep));
        }
        for state in expected {
            let (min, max) = duration_range_for(Species::Asta, state);
            assert!(min > 0 && max >= min, "{state:?}: {min}..={max}");
        }
    }

    #[test]
    fn spiderman_gesture_set_is_exactly_pose_webshoot_and_the_three_moves() {
        use BehaviorState::*;
        let expected = [Pose, WebShoot, ClimbWall, WebSwing, HangUpsideDown];
        assert_eq!(
            gesture_states(Species::Spiderman),
            &expected,
            "Spiderman's gesture pool must be exactly Pose, WebShoot, ClimbWall, WebSwing and HangUpsideDown"
        );
        assert_eq!(expected_gesture_states(Species::Spiderman), &expected);
        assert_eq!(expected_gesture_starts(Species::Spiderman), &expected);
        for unexpected in [
            Idle, Walk, Sit, Sleep, Dragged, Falling, Hiken, GomuPistol, Room, Squash,
        ] {
            assert!(
                !gesture_states(Species::Spiderman).contains(&unexpected),
                "Spiderman's gesture pool must not include {unexpected:?}"
            );
        }
        let tps = TICKS_PER_SECOND;
        let mut observed: Vec<BehaviorState> = Vec::new();
        for seed in 1..=8u64 {
            let mut behavior = Behavior::new(Species::Spiderman, seed * 104_729);
            for _ in 0..600 * tps {
                behavior.tick();
                let state = behavior.state();
                assert!(
                    Species::Spiderman.states().contains(&state),
                    "Spiderman entered undeclared {state:?}"
                );
                assert!(
                    !matches!(state, Sit | Sleep),
                    "Spiderman must never sit or sleep like an animal"
                );
                if gesture_states(Species::Spiderman).contains(&state) && !observed.contains(&state)
                {
                    observed.push(state);
                }
            }
        }
        for gesture in expected {
            assert!(
                observed.contains(&gesture),
                "Spiderman never performed {gesture:?}; observed {observed:?}"
            );
        }
        for gesture in &observed {
            assert!(
                gesture_states(Species::Spiderman).contains(gesture),
                "Spiderman performed unexpected gesture {gesture:?}"
            );
        }
        for gesture in expected {
            let (min, max) = duration_range_for(Species::Spiderman, gesture);
            assert!(min >= 1, "{gesture:?} needs a positive duration");
            assert!(
                max <= 4 * tps,
                "{gesture:?} must stay within 4 seconds, got {max}"
            );
        }
    }

    #[test]
    fn spiderman_movement_states_belong_only_to_spiderman() {
        use BehaviorState::*;
        for species in all_species() {
            if species == Species::Spiderman {
                continue;
            }
            for state in [ClimbWall, WebSwing, HangUpsideDown] {
                assert!(
                    !species.states().contains(&state),
                    "{species:?} must not own Spiderman's {state:?}"
                );
                assert!(
                    !gesture_states(species).contains(&state),
                    "{species:?} must not gesture {state:?}"
                );
            }
            let mut behavior = Behavior::new(species, 7919);
            for _ in 0..600 * TICKS_PER_SECOND {
                behavior.tick();
                assert!(
                    !matches!(behavior.state(), ClimbWall | WebSwing | HangUpsideDown),
                    "{species:?} entered Spiderman's {:?}",
                    behavior.state()
                );
            }
        }
    }
    #[test]
    fn arbolito_never_walks_and_shake_returns_to_idle() {
        use BehaviorState::*;
        let mut behavior = Behavior::new(Species::Arbolito, 42);
        assert_eq!(behavior.state(), Idle);
        for step in 0..60_000 {
            assert_eq!(behavior.tick(), None, "Arbolito idle timer step {step}");
            assert_eq!(behavior.state(), Idle, "Arbolito must stay Idle");
        }
        behavior.enter_shake();
        assert_eq!(behavior.state(), Shake);
        let (min, max) = duration_range_for(Species::Arbolito, Shake);
        assert_eq!(min, max, "Shake has a fixed short duration");
        assert!(max > 0 && max <= 2 * TICKS_PER_SECOND, "Shake is short: {max} ticks");
        let mut elapsed = 0u32;
        loop {
            elapsed += 1;
            if let Some(next) = behavior.tick() {
                assert_eq!(next, Idle, "Shake must return to Idle");
                break;
            }
            assert!(elapsed <= max + 1);
        }
        assert_eq!(elapsed, max, "Shake lasts its full duration");
        assert_eq!(behavior.state(), Idle);
        assert!(gesture_states(Species::Arbolito).is_empty());
    }

    #[test]
    fn arbolito_tick_leaves_dragged_and_falling_untouched() {
        use BehaviorState::*;
        let mut behavior = Behavior::new(Species::Arbolito, 42);
        behavior.enter_dragged();
        assert_eq!(behavior.tick(), None);
        assert_eq!(behavior.state(), Dragged);
        behavior.enter_falling();
        assert_eq!(behavior.tick(), None);
        assert_eq!(behavior.state(), Falling);
    }

}
