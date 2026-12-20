use crate::sprite::Species;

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
}

impl BehaviorState {
    /// Every state defined by the app (superset of any single species set).
    pub const ALL: [BehaviorState; 31] = [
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
        }
    }

    pub fn duration_range(self) -> (u32, u32) {
        match self {
            BehaviorState::Idle => (30, 90),
            BehaviorState::Walk => (60, 180),
            BehaviorState::Sit => (45, 120),
            BehaviorState::Sleep => (120, 300),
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
            // The three animal actions replace Sleep, so they keep its long
            // duration range: the transition table stays identical to the
            // cat's with Sleep swapped for the species action.
            BehaviorState::Bark | BehaviorState::Graze | BehaviorState::PeckCorn => (120, 300),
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
            BehaviorState::Drive => (60, 150),
        }
    }
}

/// Per-species duration range. Animals keep the original ranges; Luffy and
/// Zoro linger a bit longer in Idle/Walk so their multi-frame animations play.
pub fn duration_range_for(species: Species, state: BehaviorState) -> (u32, u32) {
    match (species, state) {
        (Species::Luffy | Species::Zoro, BehaviorState::Idle) => (70, 120),
        (Species::Luffy | Species::Zoro, BehaviorState::Walk) => (60, 150),
        (
            Species::Sanji | Species::Tomoe | Species::Law | Species::Messi | Species::Cristiano,
            BehaviorState::Idle,
        ) => (50, 90),
        (
            Species::Sanji | Species::Tomoe | Species::Law | Species::Messi | Species::Cristiano,
            BehaviorState::Walk,
        ) => (60, 140),
        (Species::Leclerc, BehaviorState::Idle) => (50, 90),
        (Species::Leclerc, BehaviorState::Walk) => (60, 140),
        _ => state.duration_range(),
    }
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
}

impl Behavior {
    pub fn new(species: Species, seed: u64) -> Self {
        let mut rng = Xorshift64::new(seed);
        let state = BehaviorState::Idle;
        let ticks_left = pick_duration(species, state, &mut rng);
        Self {
            species,
            state,
            ticks_left,
            rng,
        }
    }

    pub fn state(&self) -> BehaviorState {
        self.state
    }

    #[cfg(test)]
    pub fn ticks_remaining(&self) -> u32 {
        self.ticks_left
    }

    /// Enters the mouse-drag state; the behavior countdown pauses until landing.
    pub fn enter_dragged(&mut self) {
        self.state = BehaviorState::Dragged;
    }

    /// Enters gravity-driven falling; the behavior countdown stays paused.
    pub fn enter_falling(&mut self) {
        self.state = BehaviorState::Falling;
    }

    /// Lands from falling and starts a fresh Idle duration.
    pub fn land(&mut self) {
        self.state = BehaviorState::Idle;
        self.ticks_left = pick_duration(self.species, BehaviorState::Idle, &mut self.rng);
    }

    /// Forces a state change with a fresh duration, used by direction-driven
    /// rules (Leclerc switches between Walk and Drive).
    pub fn force_state(&mut self, next: BehaviorState) {
        self.state = next;
        self.ticks_left = pick_duration(self.species, next, &mut self.rng);
    }

    /// Draws a deterministic random number from the behavior's own generator,
    /// used by pet-level rules (Law's Shambles relocation).
    pub fn random_u64(&mut self) -> u64 {
        self.rng.next_u64()
    }

    pub fn tick(&mut self) -> Option<BehaviorState> {
        // Dragged and Falling are driven by mouse/gravity input, not by time.
        if matches!(self.state, BehaviorState::Dragged | BehaviorState::Falling) {
            return None;
        }
        self.ticks_left -= 1;
        if self.ticks_left > 0 {
            return None;
        }
        let next = choose_next(self.species, self.state, &mut self.rng);
        self.state = next;
        self.ticks_left = pick_duration(self.species, next, &mut self.rng);
        Some(next)
    }
}

fn pick_duration(species: Species, state: BehaviorState, rng: &mut Xorshift64) -> u32 {
    let (min, max) = duration_range_for(species, state);
    rng.gen_range(min, max)
}

fn choose_next(species: Species, from: BehaviorState, rng: &mut Xorshift64) -> BehaviorState {
    let table = transition_table(species, from);
    let total: u32 = table.iter().map(|(_, weight)| weight).sum();
    let mut roll = rng.gen_range(0, total - 1);
    for &(state, weight) in table {
        if roll < weight {
            return state;
        }
        roll -= weight;
    }
    table[table.len() - 1].0
}

/// Transition weights for one species. Animals keep the exact original table
/// with Sleep replaced by their own action (so the cat's sequence is unchanged
/// and the others only swap that one state); Luffy and Zoro only list their own
/// characteristic states, so Sit/Sleep are unreachable for them.
fn transition_table(species: Species, from: BehaviorState) -> &'static [(BehaviorState, u32)] {
    use BehaviorState::*;
    macro_rules! animal_rest_table {
        ($action:ident) => {
            match from {
                Idle => &[(Walk, 55), (Sit, 25), ($action, 20)],
                Walk => &[(Idle, 55), (Sit, 45)],
                Sit => &[(Walk, 50), (Idle, 20), ($action, 30)],
                Dragged | Falling => &[(Idle, 100)],
                _ => &[(Idle, 100)],
            }
        };
    }
    match species {
        Species::Luffy => match from {
            Idle => &[
                (Walk, 24),
                (GomuPistol, 45),
                (EatMeat, 9),
                (Laugh, 11),
                (JumpForJoy, 11),
            ],
            Walk => &[(Idle, 32), (GomuPistol, 42), (EatMeat, 8), (JumpForJoy, 18)],
            EatMeat => &[(Idle, 50), (GomuPistol, 30), (Laugh, 20)],
            GomuPistol => &[(Idle, 40), (Laugh, 30), (JumpForJoy, 30)],
            Laugh => &[(Idle, 60), (Walk, 40)],
            JumpForJoy => &[(Idle, 50), (Walk, 50)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Zoro => match from {
            Idle => &[
                (Walk, 45),
                (SwordTraining, 20),
                (Lost, 15),
                (Meditate, 10),
                (DrinkSake, 10),
            ],
            Walk => &[(Idle, 55), (SwordTraining, 25), (Lost, 20)],
            SwordTraining => &[(Idle, 60), (DrinkSake, 40)],
            Lost => &[(Walk, 100)],
            Meditate => &[(Idle, 70), (DrinkSake, 30)],
            DrinkSake => &[(Idle, 60), (Walk, 40)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Sanji => match from {
            Idle => &[
                (Walk, 38),
                (DiableJambe, 22),
                (Cooking, 20),
                (LoveStruck, 20),
            ],
            Walk => &[
                (Idle, 50),
                (DiableJambe, 22),
                (Cooking, 16),
                (LoveStruck, 12),
            ],
            DiableJambe => &[(Idle, 55), (Walk, 45)],
            Cooking => &[(Idle, 55), (LoveStruck, 45)],
            LoveStruck => &[(Idle, 60), (Cooking, 40)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Tomoe => match from {
            Idle => &[(Walk, 40), (FoxFire, 22), (SweepShrine, 20), (Pout, 18)],
            Walk => &[(Idle, 52), (FoxFire, 22), (SweepShrine, 14), (Pout, 12)],
            FoxFire => &[(Idle, 58), (Pout, 42)],
            SweepShrine => &[(Idle, 60), (Walk, 40)],
            Pout => &[(Idle, 50), (Walk, 50)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Law => match from {
            Idle => &[(Walk, 38), (Room, 22), (Shambles, 22), (LeanOnSword, 18)],
            Walk => &[(Idle, 45), (Room, 18), (Shambles, 37)],
            Room => &[(Idle, 45), (Shambles, 40), (LeanOnSword, 15)],
            Shambles => &[(Idle, 55), (Room, 45)],
            LeanOnSword => &[(Idle, 60), (Walk, 40)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Messi => match from {
            Idle => &[(Walk, 40), (Shot, 40), (Celebrate, 20)],
            Walk => &[(Idle, 45), (Shot, 40), (Celebrate, 15)],
            Shot => &[(Idle, 30), (Celebrate, 45), (Walk, 25)],
            Celebrate => &[(Idle, 60), (Walk, 40)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Cristiano => match from {
            Idle => &[(Walk, 30), (FreeKickStance, 40), (Siuuu, 30)],
            Walk => &[(Idle, 45), (FreeKickStance, 35), (Siuuu, 20)],
            // The stance always leads into the shot.
            FreeKickStance => &[(Shot, 100)],
            Shot => &[(Idle, 40), (Siuuu, 40), (FreeKickStance, 20)],
            Siuuu => &[(Idle, 60), (Walk, 40)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Leclerc => match from {
            Idle => &[(Walk, 35), (Drive, 35), (Celebrate, 30)],
            Walk => &[(Idle, 45), (Celebrate, 55)],
            Drive => &[(Idle, 100)],
            // Celebrate only follows walking left or idling.
            Celebrate => &[(Idle, 70), (Walk, 30)],
            Dragged | Falling => &[(Idle, 100)],
            _ => &[(Idle, 100)],
        },
        Species::Cat => animal_rest_table!(Sleep),
        Species::Dog => animal_rest_table!(Bark),
        Species::Cow | Species::Horse => animal_rest_table!(Graze),
        Species::Chicken => animal_rest_table!(PeckCorn),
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
        assert_eq!(behavior.ticks_remaining(), 76);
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
                (76, BehaviorState::Sit, 55),
                (131, BehaviorState::Walk, 175),
                (306, BehaviorState::Idle, 56),
                (362, BehaviorState::Walk, 101),
                (463, BehaviorState::Sit, 76),
                (539, BehaviorState::Sleep, 187),
                (726, BehaviorState::Idle, 54),
                (780, BehaviorState::Walk, 175),
            ]
        );
    }

    #[test]
    fn animals_replace_only_sleep_with_their_own_action() {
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
            assert_eq!(animal.ticks_remaining(), cat.ticks_remaining());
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
                assert_eq!(animal.ticks_remaining(), cat.ticks_remaining());
            }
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
    fn durations_stay_in_range_and_sleep_only_follows_idle_or_sit() {
        let mut behavior = Behavior::new(Species::Cat, 7);
        let mut previous = behavior.state();
        let mut elapsed = 0;
        let initial = BehaviorState::duration_range(previous);
        assert!((initial.0..=initial.1).contains(&behavior.ticks_remaining()));

        for _ in 0..100_000 {
            elapsed += 1;
            if let Some(next) = behavior.tick() {
                let (min, max) = BehaviorState::duration_range(previous);
                assert!(
                    (min..=max).contains(&elapsed),
                    "{previous:?} lasted {elapsed} ticks, expected {min}..={max}"
                );
                if next == BehaviorState::Sleep {
                    assert!(matches!(previous, BehaviorState::Idle | BehaviorState::Sit));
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
    fn character_transitions_respect_durations_and_species_tables() {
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
                    assert!(
                        (min..=max).contains(&elapsed),
                        "{species:?} {previous:?} lasted {elapsed}, expected {min}..={max}"
                    );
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
    fn luffy_gomu_pistol_is_frequent_and_reachable_from_idle_and_walk() {
        let mut total = 0u64;
        let mut pistol = 0u64;
        let mut from_idle = 0u32;
        let mut from_walk = 0u32;
        let mut counts = vec![0u64; BehaviorState::ALL.len()];
        for seed in 1..=40u64 {
            let mut behavior =
                Behavior::new(Species::Luffy, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut previous = behavior.state();
            for _ in 0..20_000 {
                if let Some(next) = behavior.tick() {
                    if next == BehaviorState::GomuPistol {
                        match previous {
                            BehaviorState::Idle => from_idle += 1,
                            BehaviorState::Walk => from_walk += 1,
                            _ => {}
                        }
                    }
                    previous = next;
                }
                total += 1;
                counts[behavior.state().index()] += 1;
                if behavior.state() == BehaviorState::GomuPistol {
                    pistol += 1;
                }
            }
        }
        let share = pistol as f64 / total as f64;
        assert!(
            share >= 0.20,
            "GomuPistol must be one of Luffy's most frequent actions: share {share:.3}, counts {counts:?}"
        );
        for other in [
            BehaviorState::EatMeat,
            BehaviorState::Laugh,
            BehaviorState::JumpForJoy,
        ] {
            assert!(
                counts[BehaviorState::GomuPistol.index()] >= counts[other.index()],
                "GomuPistol should not be rarer than {other:?}: {counts:?}"
            );
        }
        assert!(from_idle > 0, "GomuPistol must be reachable from Idle");
        assert!(from_walk > 0, "GomuPistol must be reachable from Walk");
        let (min, max) = duration_range_for(Species::Luffy, BehaviorState::GomuPistol);
        assert!(
            min >= 64,
            "GomuPistol must last longer than the old 48 ticks ({min}..={max})"
        );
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

    fn new_character_species() -> [Species; 6] {
        [
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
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
                        assert!(
                            (min..=max).contains(&elapsed),
                            "{species:?} {previous:?} lasted {elapsed}, expected {min}..={max}"
                        );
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
    fn new_characters_reach_every_state_frequently() {
        for species in new_character_species() {
            let mut counts = vec![0u64; BehaviorState::ALL.len()];
            let mut total = 0u64;
            for seed in 1..=40u64 {
                let mut behavior = Behavior::new(species, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                for _ in 0..20_000 {
                    behavior.tick();
                    counts[behavior.state().index()] += 1;
                    total += 1;
                }
            }
            for state in species.states() {
                if matches!(state, BehaviorState::Dragged | BehaviorState::Falling) {
                    assert_eq!(counts[state.index()], 0, "{species:?} {state:?}");
                    continue;
                }
                let share = counts[state.index()] as f64 / total as f64;
                assert!(
                    share >= 0.05,
                    "{species:?} {state:?} is too rare to be noticed: share {share:.3} ({counts:?})"
                );
            }
            let action_share: f64 = species
                .states()
                .iter()
                .filter(|state| {
                    !matches!(
                        state,
                        BehaviorState::Idle
                            | BehaviorState::Walk
                            | BehaviorState::Dragged
                            | BehaviorState::Falling
                    )
                })
                .map(|state| counts[state.index()] as f64)
                .sum::<f64>()
                / total as f64;
            assert!(
                action_share >= 0.25,
                "{species:?} characteristic actions must be frequent: share {action_share:.3}"
            );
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
    fn leclerc_celebrates_only_after_idle_or_walk() {
        let mut saw_celebrate = false;
        for seed in 1..=20u64 {
            let mut behavior = Behavior::new(Species::Leclerc, seed * 104_729);
            let mut previous = behavior.state();
            for _ in 0..30_000 {
                if let Some(next) = behavior.tick() {
                    if next == BehaviorState::Celebrate {
                        assert!(
                            matches!(previous, BehaviorState::Idle | BehaviorState::Walk),
                            "Celebrate came from {previous:?}"
                        );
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
    fn dragged_pauses_timer_and_transitions_through_falling_to_idle() {
        for species in [Species::Cat, Species::Luffy, Species::Zoro] {
            let mut behavior = Behavior::new(species, 42);
            for _ in 0..10 {
                behavior.tick();
            }
            let remaining = behavior.ticks_remaining();

            behavior.enter_dragged();
            assert_eq!(behavior.state(), BehaviorState::Dragged);
            for _ in 0..100 {
                assert_eq!(behavior.tick(), None);
            }
            assert_eq!(behavior.state(), BehaviorState::Dragged);
            assert_eq!(behavior.ticks_remaining(), remaining);

            behavior.enter_falling();
            assert_eq!(behavior.state(), BehaviorState::Falling);
            assert_eq!(behavior.tick(), None);
            assert_eq!(behavior.state(), BehaviorState::Falling);
            assert_eq!(behavior.ticks_remaining(), remaining);

            behavior.land();
            assert_eq!(behavior.state(), BehaviorState::Idle);
            let (min, max) = duration_range_for(species, BehaviorState::Idle);
            assert!((min..=max).contains(&behavior.ticks_remaining()));
            let fresh = behavior.ticks_remaining();
            assert_eq!(behavior.tick(), None);
            assert_eq!(behavior.ticks_remaining(), fresh - 1);
        }
    }
}
