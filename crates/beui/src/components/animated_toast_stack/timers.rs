//! Each toast's countdown.

use super::toast::{Toast, ToastId, ToastStatus};
use std::{collections::HashMap, time::Duration};

/// A countdown, which holds while someone reads the stack and while the window can't be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Countdown {
    /// What started it. It starts over when this changes.
    from: (f64, Duration),
    /// Seconds left while it holds.
    remaining: f64,
    /// When it runs out, while it runs.
    deadline: Option<f64>,
}

#[derive(Default)]
pub(super) struct Countdowns(HashMap<ToastId, Countdown>);

impl Countdowns {
    /// Starts, holds and forgets countdowns to suit `toasts`, and says when the next one runs out.
    pub fn sync(
        &mut self,
        toasts: &[Toast],
        default: Duration,
        held: bool,
        now: f64,
    ) -> Option<f64> {
        let mut old = std::mem::take(&mut self.0);
        for toast in toasts {
            let id = toast.key();
            let time = toast.duration.unwrap_or(default);
            // Timers can't count to the longest durations, which are as good as forever.
            let endless = time.is_zero() || time.as_secs() > u32::MAX.into();
            if toast.get_status() == ToastStatus::Loading || endless {
                continue;
            }
            let from = (toast.created, time);
            let mut countdown = old
                .remove(&id)
                .filter(|countdown| countdown.from == from)
                .unwrap_or(Countdown {
                    from,
                    remaining: time.as_secs_f64(),
                    deadline: None,
                });
            match countdown.deadline {
                Some(deadline) if held => {
                    countdown.remaining = (deadline - now).max(0.);
                    countdown.deadline = None;
                }
                None if !held => countdown.deadline = Some(now + countdown.remaining),
                _ => {}
            }
            self.0.insert(id, countdown);
        }
        self.0
            .values()
            .filter_map(|countdown| countdown.deadline)
            .min_by(f64::total_cmp)
    }

    /// Whether this toast's time is up, which is said once.
    pub fn finish(&mut self, id: &ToastId, now: f64) -> bool {
        // Timers count in whole nanoseconds, so one can be that much early.
        let over = |deadline: f64| deadline <= now + 1e-4;
        let over = |countdown: &Countdown| countdown.deadline.is_some_and(over);
        self.0.get(id).is_some_and(over) && self.0.remove(id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOUR: Duration = Duration::from_secs(4);

    fn toast(id: &'static str) -> Toast {
        Toast::new(id).id(id)
    }

    #[test]
    fn holding_keeps_the_time_that_is_left() {
        let toasts = [toast("a")];
        let mut countdowns = Countdowns::default();
        assert_eq!(countdowns.sync(&toasts, FOUR, false, 0.), Some(4.));
        assert_eq!(countdowns.sync(&toasts, FOUR, true, 3.), None);
        assert!(!countdowns.finish(&"a".into(), 10.));
        assert_eq!(countdowns.sync(&toasts, FOUR, false, 10.), Some(11.));
        assert!(countdowns.finish(&"a".into(), 11.));
    }

    #[test]
    fn a_loading_toast_gets_its_full_time_once_it_settles() {
        let mut toasts = [toast("a").status(ToastStatus::Loading)];
        let mut countdowns = Countdowns::default();
        assert_eq!(countdowns.sync(&toasts, FOUR, false, 0.), None);
        toasts[0].status = Some(ToastStatus::Success);
        assert_eq!(countdowns.sync(&toasts, FOUR, false, 60.), Some(64.));
    }

    #[test]
    fn a_new_duration_starts_over_and_other_updates_do_not() {
        let mut toasts = [toast("a")];
        let mut countdowns = Countdowns::default();
        countdowns.sync(&toasts, FOUR, false, 0.);
        toasts[0].title = Some("b".into());
        assert_eq!(countdowns.sync(&toasts, FOUR, false, 1.), Some(4.));
        toasts[0].duration = Some(FOUR);
        toasts[0].created = 2.;
        assert_eq!(countdowns.sync(&toasts, FOUR, false, 2.), Some(6.));
    }

    #[test]
    fn zero_and_forever_never_run_out() {
        for time in [Duration::ZERO, Duration::from_secs(1 << 40), Duration::MAX] {
            let toasts = [toast("a").duration(time)];
            assert_eq!(Countdowns::default().sync(&toasts, FOUR, false, 0.), None);
        }
    }
}
