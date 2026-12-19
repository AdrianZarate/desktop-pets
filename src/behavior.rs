use crate::sprite::Species;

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
}

impl BehaviorState {
    /// Every state defined by the app (superset of any single species set).
    pub const ALL: [BehaviorState; 17] = [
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
        }
    }
}

/// Per-species duration range. Animals keep the original ranges; Luffy and
/// Zoro linger a bit longer in Idle/Walk so their multi-frame animations play.
pub fn duration_range_for(species: Species, state: BehaviorState) -> (u32, u32) {
    match (species, state) {
        (Species::Luffy | Species::Zoro, BehaviorState::Idle) => (70, 120),
        (Species::Luffy | Species::Zoro, BehaviorState::Walk) => (60, 150),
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
