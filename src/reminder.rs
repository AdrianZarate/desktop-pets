//! Duck health reminders: wall-clock schedule and merged bubble texts.
//!
//! The duck is always on: water every hour, stretch every hour, eyes
//! every 20 minutes (20-20-20 rule) and posture every 30 minutes. The timers
//! are measured in wall-clock time (an elapsed `Duration` supplied by the
//! caller), not in simulation ticks, so a stalled loop or a sleeping PC does
//! not stretch them. Pending is purely derived from each reminder's anchor
//! (app start or its last acknowledgement) and its interval, so no extra
//! state can go stale.

use std::time::Duration;

pub const WATER_INTERVAL: Duration = Duration::from_secs(60 * 60);
pub const STRETCH_INTERVAL: Duration = Duration::from_secs(60 * 60);
pub const EYES_INTERVAL: Duration = Duration::from_secs(20 * 60);
pub const POSTURE_INTERVAL: Duration = Duration::from_secs(30 * 60);
/// A gap between two observations longer than this means the loop was
/// stalled or the PC slept: reminders already due stay pending (shown merged
/// in one bubble), the ones still in progress restart their countdown from
/// that moment so they do not fire minutes after coming back.
pub const RESUME_GAP: Duration = Duration::from_secs(90);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReminderKind {
    Water,
    Stretch,
    Eyes,
    Posture,
}

impl ReminderKind {
    /// All reminders, in the order their labels appear in a merged bubble.
    pub const ALL: [ReminderKind; 4] = [
        ReminderKind::Water,
        ReminderKind::Stretch,
        ReminderKind::Eyes,
        ReminderKind::Posture,
    ];

    pub fn index(self) -> usize {
        match self {
            ReminderKind::Water => 0,
            ReminderKind::Stretch => 1,
            ReminderKind::Eyes => 2,
            ReminderKind::Posture => 3,
        }
    }

    pub fn interval(self) -> Duration {
        match self {
            ReminderKind::Water => WATER_INTERVAL,
            ReminderKind::Stretch => STRETCH_INTERVAL,
            ReminderKind::Eyes => EYES_INTERVAL,
            ReminderKind::Posture => POSTURE_INTERVAL,
        }
    }

    /// Full bubble text shown when this is the only pending reminder.
    pub fn text(self) -> &'static str {
        match self {
            ReminderKind::Water => "TOMATE UN AGUA",
            ReminderKind::Stretch => "PARATE Y ESTIRATE",
            ReminderKind::Eyes => "MIRÁ LEJOS 20 S",
            ReminderKind::Posture => "SENTATE BIEN",
        }
    }

    /// Short label used when several reminders merge into one bubble.
    pub fn label(self) -> &'static str {
        match self {
            ReminderKind::Water => "AGUA",
            ReminderKind::Stretch => "ESTIRATE",
            ReminderKind::Eyes => "VISTA",
            ReminderKind::Posture => "POSTURA",
        }
    }
}

/// Bubble text for the pending reminders: `None` when nothing is pending, the
/// full phrase for a single reminder, or the short labels joined with " + "
/// when coincident reminders merge into one bubble (e.g. "AGUA + VISTA").
pub fn bubble_text(pending: &[ReminderKind]) -> Option<String> {
    match pending {
        [] => None,
        [only] => Some(only.text().to_string()),
        many => Some(
            many.iter()
                .map(|kind| kind.label())
                .collect::<Vec<_>>()
                .join(" + "),
        ),
    }
}

/// Wall-clock schedule of the duck health reminders.
#[derive(Clone, Debug)]
pub struct Reminders {
    /// Time-since-start each reminder's interval counts from: app start or
    /// the moment it was last acknowledged, measured on the monotonic
    /// schedule clock (`last_seen`).
    anchors: [Duration; 4],
    /// Monotonic schedule time at the last observation. A backward wall-clock
    /// step contributes zero elapsed time and then the schedule keeps
    /// advancing from the new reading, so a backward jump never rewinds the
    /// state and never freezes the schedule at the old high-water mark.
    last_seen: Duration,
    /// Raw wall-clock reading at the last observation, used to measure the
    /// next forward delta or rebase after a backward step.
    last_reading: Duration,
}

impl Default for Reminders {
    fn default() -> Self {
        Self::new()
    }
}

impl Reminders {
    pub fn new() -> Self {
        Self {
            anchors: [Duration::ZERO; 4],
            last_seen: Duration::ZERO,
            last_reading: Duration::ZERO,
        }
    }

    /// Monotonic schedule time for a raw wall-clock reading: forward readings
    /// advance by their delta, backward readings count as zero elapsed.
    fn schedule_time(&self, reading: Duration) -> Duration {
        if reading > self.last_reading {
            self.last_seen + (reading - self.last_reading)
        } else {
            self.last_seen
        }
    }

    /// Advances the schedule to `now` and returns the pending reminders in
    /// bubble order. Without a duck on screen nothing is pending and every
    /// cycle restarts from `now`, so a duck added later starts fresh.
    pub fn sync(&mut self, now: Duration, has_duck: bool) -> Vec<ReminderKind> {
        let schedule_now = self.schedule_time(now);
        let step = schedule_now.saturating_sub(self.last_seen);
        self.last_reading = now;
        self.last_seen = schedule_now;
        if !has_duck {
            self.anchors = [schedule_now; 4];
            return Vec::new();
        }
        if step > RESUME_GAP {
            // Stalled loop or sleep/resume: reminders already due stay
            // pending; the ones still in progress start their countdown
            // fresh so they do not fire minutes after coming back.
            for (index, kind) in ReminderKind::ALL.iter().enumerate() {
                let due = schedule_now.saturating_sub(self.anchors[index]) >= kind.interval();
                if !due {
                    self.anchors[index] = schedule_now;
                }
            }
        }
        self.pending_at(schedule_now)
    }

    fn pending_at(&self, schedule_now: Duration) -> Vec<ReminderKind> {
        ReminderKind::ALL
            .iter()
            .copied()
            .filter(|kind| {
                schedule_now.saturating_sub(self.anchors[kind.index()]) >= kind.interval()
            })
            .collect()
    }

    /// Reminders due at `now`, in bubble order.
    pub fn pending(&self, now: Duration) -> Vec<ReminderKind> {
        self.pending_at(self.schedule_time(now))
    }

    /// Acknowledges the reminders pending at `now`, restarting only those
    /// cycles; reminders still in progress keep their anchor.
    pub fn acknowledge(&mut self, now: Duration) {
        let schedule_now = self.schedule_time(now);
        for (index, kind) in ReminderKind::ALL.iter().enumerate() {
            if schedule_now.saturating_sub(self.anchors[index]) >= kind.interval() {
                self.anchors[index] = schedule_now;
            }
        }
        self.last_reading = now;
        self.last_seen = schedule_now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(minutes: u64) -> Duration {
        Duration::from_secs(minutes * 60)
    }

    /// Drives the schedule in 30 s steps, like the frame loop does, so the
    /// resume-gap rule never triggers unexpectedly.
    fn drive(
        reminders: &mut Reminders,
        from: Duration,
        to: Duration,
        has_duck: bool,
    ) -> Vec<ReminderKind> {
        let step = Duration::from_secs(30);
        let mut now = from;
        let mut pending = reminders.pending(now);
        while now < to {
            now = (now + step).min(to);
            pending = reminders.sync(now, has_duck);
        }
        pending
    }

    #[test]
    fn due_times_per_reminder_match_the_configured_intervals() {
        use ReminderKind::*;
        assert_eq!(WATER_INTERVAL, Duration::from_secs(60 * 60));
        assert_eq!(STRETCH_INTERVAL, Duration::from_secs(60 * 60));
        assert_eq!(EYES_INTERVAL, Duration::from_secs(20 * 60));
        assert_eq!(POSTURE_INTERVAL, Duration::from_secs(30 * 60));
        assert_eq!(Water.interval(), WATER_INTERVAL);
        assert_eq!(Stretch.interval(), STRETCH_INTERVAL);
        assert_eq!(Eyes.interval(), EYES_INTERVAL);
        assert_eq!(Posture.interval(), POSTURE_INTERVAL);

        let fresh = || {
            let mut reminders = Reminders::new();
            assert!(reminders.sync(Duration::ZERO, true).is_empty());
            reminders
        };
        let mut r = fresh();
        assert!(drive(&mut r, Duration::ZERO, t(20) - Duration::from_secs(1), true).is_empty());
        let mut r = fresh();
        assert_eq!(drive(&mut r, Duration::ZERO, t(20), true), vec![Eyes]);
        let mut r = fresh();
        assert_eq!(
            drive(&mut r, Duration::ZERO, t(30), true),
            vec![Eyes, Posture]
        );
        let mut r = fresh();
        assert_eq!(
            drive(&mut r, Duration::ZERO, t(60) - Duration::from_secs(1), true),
            vec![Eyes, Posture]
        );
        let mut r = fresh();
        assert_eq!(
            drive(&mut r, Duration::ZERO, t(60), true),
            vec![Water, Stretch, Eyes, Posture]
        );
        let mut r = fresh();
        assert_eq!(
            drive(&mut r, Duration::ZERO, t(120), true),
            vec![Water, Stretch, Eyes, Posture]
        );
    }

    #[test]
    fn bubble_text_merges_coincident_reminders_with_short_labels() {
        use ReminderKind::*;
        assert_eq!(Water.text(), "TOMATE UN AGUA");
        assert_eq!(Stretch.text(), "PARATE Y ESTIRATE");
        assert_eq!(Stretch.label(), "ESTIRATE");
        assert_eq!(Eyes.text(), "MIRÁ LEJOS 20 S");
        assert_eq!(Posture.text(), "SENTATE BIEN");
        assert_eq!(bubble_text(&[]), None);
        assert_eq!(bubble_text(&[Water]).as_deref(), Some("TOMATE UN AGUA"));
        assert_eq!(
            bubble_text(&[Stretch]).as_deref(),
            Some("PARATE Y ESTIRATE")
        );
        assert_eq!(bubble_text(&[Eyes]).as_deref(), Some("MIRÁ LEJOS 20 S"));
        assert_eq!(bubble_text(&[Posture]).as_deref(), Some("SENTATE BIEN"));
        assert_eq!(bubble_text(&[Water, Eyes]).as_deref(), Some("AGUA + VISTA"));
        assert_eq!(
            bubble_text(&[Posture, Water]).as_deref(),
            Some("POSTURA + AGUA")
        );
        assert_eq!(
            bubble_text(&[Water, Stretch, Eyes, Posture]).as_deref(),
            Some("AGUA + ESTIRATE + VISTA + POSTURA")
        );
    }

    #[test]
    fn acknowledgement_resets_only_the_acknowledged_reminders() {
        use ReminderKind::*;
        let mut reminders = Reminders::new();
        assert!(reminders.sync(Duration::ZERO, true).is_empty());
        assert_eq!(
            drive(&mut reminders, Duration::ZERO, t(30), true),
            vec![Eyes, Posture]
        );
        reminders.acknowledge(t(30));
        assert!(reminders.pending(t(30)).is_empty());
        assert!(drive(&mut reminders, t(30), t(49) + Duration::from_secs(59), true).is_empty());
        assert_eq!(
            drive(&mut reminders, t(49) + Duration::from_secs(59), t(50), true),
            vec![Eyes]
        );
        // Water and stretch kept their app-start anchors (both due at
        // 60 min); posture was reset at 30 min (due at 60 min again).
        assert_eq!(
            drive(&mut reminders, t(50), t(60), true),
            vec![Water, Stretch, Eyes, Posture]
        );
    }

    #[test]
    fn no_reminders_without_a_duck_and_cycles_restart_when_a_duck_appears() {
        use ReminderKind::*;
        let mut reminders = Reminders::new();
        assert!(drive(&mut reminders, Duration::ZERO, t(90), false).is_empty());
        assert!(reminders.sync(t(90), true).is_empty());
        assert!(drive(&mut reminders, t(90), t(110) - Duration::from_secs(1), true).is_empty());
        assert_eq!(
            drive(
                &mut reminders,
                t(110) - Duration::from_secs(1),
                t(110),
                true
            ),
            vec![Eyes]
        );
        // Removing the duck clears the pending reminder; a duck added again
        // starts its cycles from that moment.
        assert!(reminders.sync(t(111), false).is_empty());
        assert!(reminders.sync(t(111), true).is_empty());
        assert!(drive(
            &mut reminders,
            t(111),
            t(130) + Duration::from_secs(59),
            true
        )
        .is_empty());
        assert_eq!(
            drive(
                &mut reminders,
                t(130) + Duration::from_secs(59),
                t(131),
                true
            ),
            vec![Eyes]
        );
    }

    #[test]
    fn resume_from_sleep_keeps_due_reminders_and_restarts_the_others() {
        use ReminderKind::*;
        let mut reminders = Reminders::new();
        assert!(reminders.sync(Duration::ZERO, true).is_empty());
        assert!(drive(&mut reminders, Duration::ZERO, t(10), true).is_empty());
        // The PC sleeps for an hour: one observation a full hour later.
        assert_eq!(
            reminders.sync(t(70), true),
            vec![Water, Stretch, Eyes, Posture],
            "overdue reminders show once, merged"
        );
        reminders.acknowledge(t(70));
        assert!(reminders.pending(t(70)).is_empty());
        // Stretch was due at resume and got acknowledged, so its countdown
        // restarted at 70 min: due at 130 min (70 + 1 h), not at 60 min
        // after app start.
        let before = drive(
            &mut reminders,
            t(70),
            t(129) + Duration::from_secs(59),
            true,
        );
        assert!(
            !before.contains(&Stretch),
            "stretch must restart at resume instead of firing at 60 min: {before:?}"
        );
        let at_resume_plus_one_hour = drive(
            &mut reminders,
            t(129) + Duration::from_secs(59),
            t(130),
            true,
        );
        assert!(
            at_resume_plus_one_hour.contains(&Stretch),
            "stretch is due one hour after resume: {at_resume_plus_one_hour:?}"
        );
    }

    #[test]
    fn backward_wall_clock_step_rebases_and_counts_forward_from_the_new_reading() {
        use ReminderKind::*;
        let mut reminders = Reminders::new();
        assert!(reminders.sync(Duration::ZERO, true).is_empty());
        assert_eq!(
            drive(&mut reminders, Duration::ZERO, t(30), true),
            vec![Eyes, Posture]
        );
        reminders.acknowledge(t(30));
        // The clock jumps back 30 min (from 30 min to 0 on the wall clock).
        assert!(reminders.sync(Duration::ZERO, true).is_empty());
        // 20 min of real time later the wall-clock reading is 20 min again:
        // the eyes reminder counts from the rebase, not from the old mark.
        assert!(drive(
            &mut reminders,
            Duration::ZERO,
            t(19) + Duration::from_secs(59),
            true
        )
        .is_empty());
        assert_eq!(
            drive(&mut reminders, t(19) + Duration::from_secs(59), t(20), true),
            vec![Eyes]
        );
    }

    #[test]
    fn wall_clock_steps_count_without_ticks_and_never_rewind() {
        use ReminderKind::*;
        let mut reminders = Reminders::new();
        assert!(reminders.sync(Duration::ZERO, true).is_empty());
        // One single wall-clock jump (stalled loop) with no intermediate
        // ticks still fires every reminder that is already due.
        assert_eq!(
            reminders.sync(t(120), true),
            vec![Water, Stretch, Eyes, Posture]
        );
        // The clock jumping backwards (NTP / manual change) never un-fires a
        // pending reminder nor rewinds an acknowledgement.
        assert_eq!(
            reminders.sync(Duration::ZERO, true),
            vec![Water, Stretch, Eyes, Posture]
        );
        assert_eq!(
            reminders.pending(Duration::ZERO),
            vec![Water, Stretch, Eyes, Posture]
        );
        reminders.acknowledge(t(120));
        assert!(reminders.pending(Duration::ZERO).is_empty());
        assert!(reminders.sync(t(130), true).is_empty());
    }
}
