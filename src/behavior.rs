#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BehaviorState {
    Idle,
    Walk,
    Sit,
    Sleep,
    Dragged,
    Falling,
}

impl BehaviorState {
    pub const ALL: [BehaviorState; 6] = [
        BehaviorState::Idle,
        BehaviorState::Walk,
        BehaviorState::Sit,
        BehaviorState::Sleep,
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
        }
    }

    pub fn duration_range(self) -> (u32, u32) {
        match self {
            BehaviorState::Idle => (30, 90),
            BehaviorState::Walk => (60, 180),
            BehaviorState::Sit => (45, 120),
            BehaviorState::Sleep => (120, 300),
            BehaviorState::Dragged | BehaviorState::Falling => (0, 0),
        }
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
    state: BehaviorState,
    ticks_left: u32,
    rng: Xorshift64,
}

impl Behavior {
    pub fn new(seed: u64) -> Self {
        let mut rng = Xorshift64::new(seed);
        let state = BehaviorState::Idle;
        let ticks_left = pick_duration(state, &mut rng);
        Self {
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
        self.ticks_left = pick_duration(BehaviorState::Idle, &mut self.rng);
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
        let next = choose_next(self.state, &mut self.rng);
        self.state = next;
        self.ticks_left = pick_duration(next, &mut self.rng);
        Some(next)
    }
}

fn pick_duration(state: BehaviorState, rng: &mut Xorshift64) -> u32 {
    let (min, max) = state.duration_range();
    rng.gen_range(min, max)
}

fn choose_next(from: BehaviorState, rng: &mut Xorshift64) -> BehaviorState {
    let table: &[(BehaviorState, u32)] = match from {
        BehaviorState::Idle => &[
            (BehaviorState::Walk, 55),
            (BehaviorState::Sit, 25),
            (BehaviorState::Sleep, 20),
        ],
        BehaviorState::Walk => &[(BehaviorState::Idle, 55), (BehaviorState::Sit, 45)],
        BehaviorState::Sit => &[
            (BehaviorState::Walk, 50),
            (BehaviorState::Idle, 20),
            (BehaviorState::Sleep, 30),
        ],
        BehaviorState::Sleep => &[(BehaviorState::Idle, 100)],
        BehaviorState::Dragged | BehaviorState::Falling => &[(BehaviorState::Idle, 100)],
    };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_is_idle_with_deterministic_duration() {
        let behavior = Behavior::new(42);
        assert_eq!(behavior.state(), BehaviorState::Idle);
        assert_eq!(behavior.ticks_remaining(), 76);
    }

    #[test]
    fn deterministic_sequence_for_fixed_seed() {
        let mut a = Behavior::new(42);
        let mut b = Behavior::new(42);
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
    fn different_seeds_diverge() {
        let mut a = Behavior::new(42);
        let mut b = Behavior::new(43);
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

    fn duration_range(state: BehaviorState) -> (u32, u32) {
        match state {
            BehaviorState::Idle => (30, 90),
            BehaviorState::Walk => (60, 180),
            BehaviorState::Sit => (45, 120),
            BehaviorState::Sleep => (120, 300),
            BehaviorState::Dragged | BehaviorState::Falling => (0, 0),
        }
    }

    #[test]
    fn durations_stay_in_range_and_sleep_only_follows_idle_or_sit() {
        let mut behavior = Behavior::new(7);
        let mut previous = behavior.state();
        let mut elapsed = 0;
        let initial = duration_range(previous);
        assert!((initial.0..=initial.1).contains(&behavior.ticks_remaining()));

        for _ in 0..100_000 {
            elapsed += 1;
            if let Some(next) = behavior.tick() {
                let (min, max) = duration_range(previous);
                assert!(
                    (min..=max).contains(&elapsed),
                    "{previous:?} lasted {elapsed} ticks, expected {min}..={max}"
                );
                if next == BehaviorState::Sleep {
                    assert!(matches!(previous, BehaviorState::Idle | BehaviorState::Sit));
                }
                let (next_min, next_max) = duration_range(next);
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
        let mut behavior = Behavior::new(7);
        let mut counts = [0u32; 6];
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
    fn dragged_pauses_timer_and_transitions_through_falling_to_idle() {
        let mut behavior = Behavior::new(42);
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
        let (min, max) = duration_range(BehaviorState::Idle);
        assert!((min..=max).contains(&behavior.ticks_remaining()));
        let fresh = behavior.ticks_remaining();
        assert_eq!(behavior.tick(), None);
        assert_eq!(behavior.ticks_remaining(), fresh - 1);
    }
}
