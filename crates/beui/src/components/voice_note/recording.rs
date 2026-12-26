//! The recording: its samples, its length and how it ends.

use super::OnSend;
use crate::{env::random, motion, motion::Ease};
use gpui::{App, Context, Entity, FocusHandle, Task, Window};
use std::{collections::VecDeque, time::Duration};

/// Enough to fill a wide bar.
pub(super) const BARS: usize = 56;
const SAMPLE_SECONDS: f64 = 0.09;
/// How far each sample moves toward the new level, from 0 to 1. Neighbouring bars rise and fall
/// together with less.
const SMOOTHING: f32 = 0.6;
/// The newest bar grows to its height as it arrives.
const GROW_SECONDS: f32 = 0.14;
/// How long the mic shows a check once the note is sent.
const SENT: Duration = Duration::from_millis(1200);

/// A bar of the waveform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sample {
    pub(super) value: f32,
    /// When it was taken. `None` for the ones that were there from the start.
    since: Option<f64>,
}

impl Sample {
    /// The share of its height a silent bar has.
    pub(super) const LEAST: f32 = 0.12;
}

/// The share of its height a bar has at `now`.
pub(super) fn scale_at(sample: &Sample, now: f64) -> f32 {
    let full = sample.value.max(Sample::LEAST);
    let Some(since) = sample.since else {
        return full;
    };
    let grown = ((now - since) as f32 / GROW_SECONDS).clamp(0., 1.);
    Sample::LEAST + (full - Sample::LEAST) * Ease::OUT.at(grown)
}

/// How far the strip still is from its place, from 1 as a sample pushes it to 0 as the next comes.
pub(super) fn slide_at(ticked: Option<f64>, now: f64) -> f32 {
    ticked.map_or(0., |ticked| {
        (1. - (now - ticked) / SAMPLE_SECONDS).clamp(0., 1.) as f32
    })
}

/// Minutes and seconds.
pub(super) fn clock(length: Duration) -> String {
    let seconds = length.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub(super) struct Note {
    pub(super) recording: bool,
    /// The bar stays while it folds away, after recording has stopped.
    pub(super) shown: bool,
    /// Runs while the mic shows that a note was sent.
    pub(super) sent: Option<Task<()>>,
    /// Counts the recordings.
    pub(super) turn: usize,
    pub(super) samples: VecDeque<Sample>,
    pub(super) ticked: Option<f64>,
    pub(super) length: Duration,
    pub(super) level: Option<f32>,
    pub(super) limit: Option<Duration>,
    pub(super) on_send: Option<OnSend>,
    pub(super) mic: FocusHandle,
    pub(super) discard: FocusHandle,
    pub(super) send: FocusHandle,
    smoothed: f32,
    started: f64,
    /// Takes the samples. Not left to the frames, because a window that is hidden has none, and
    /// the limit has to end the recording all the same.
    sampler: Option<Task<()>>,
}

impl Note {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let stop = || cx.focus_handle().tab_stop(true);
        Self {
            recording: false,
            shown: false,
            sent: None,
            turn: 0,
            samples: VecDeque::new(),
            ticked: None,
            length: Duration::ZERO,
            level: None,
            limit: None,
            on_send: None,
            mic: stop(),
            discard: stop(),
            send: stop(),
            smoothed: 0.,
            started: 0.,
            sampler: None,
        }
    }

    pub(super) fn start(this: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let note = this.downgrade();
        this.update(cx, |this, cx| {
            this.recording = true;
            this.turn += 1;
            this.sent = None;
            this.samples = VecDeque::from(vec![
                Sample {
                    value: 0.,
                    since: None,
                };
                BARS
            ]);
            this.ticked = None;
            this.length = Duration::ZERO;
            this.smoothed = 0.;
            this.started = motion::now(cx);
            let started = this.started;
            this.sampler = Some(window.spawn(cx, async move |cx| {
                for count in 1u32.. {
                    let due = started + f64::from(count) * SAMPLE_SECONDS;
                    let Ok(now) = cx.update(|_, cx| motion::now(cx)) else {
                        return;
                    };
                    let wait = Duration::from_secs_f64((due - now).max(0.));
                    cx.background_executor().timer(wait).await;
                    let goes_on = cx.update(|window, cx| {
                        let Some(note) = note.upgrade() else {
                            return false;
                        };
                        let full = note.update(cx, |note, cx| note.sample(due, cx));
                        if full {
                            Self::send(&note, window, cx);
                        }
                        !full
                    });
                    if !goes_on.unwrap_or(false) {
                        return;
                    }
                }
            }));
            cx.notify();
        });
    }

    /// Takes the sample that was due then. Returns whether the recording is as long as it may be.
    fn sample(&mut self, due: f64, cx: &mut Context<Self>) -> bool {
        let level = match self.level {
            Some(level) if level.is_finite() => level,
            Some(_) => 0.,
            None => 0.12 + random(cx) * 0.14,
        };
        self.push(level, due);
        cx.notify();
        self.limit.is_some_and(|limit| self.length >= limit)
    }

    fn push(&mut self, level: f32, due: f64) {
        self.smoothed += (level.clamp(0., 1.) - self.smoothed) * SMOOTHING;
        self.samples.pop_front();
        self.samples.push_back(Sample {
            value: self.smoothed,
            since: Some(due),
        });
        self.ticked = Some(due);
        self.length = Duration::from_secs_f64((due - self.started).max(0.));
    }

    /// Ends the recording. Returns its length, or `None` if there was none.
    pub(super) fn stop(&mut self, cx: &mut Context<Self>) -> Option<Duration> {
        if !self.recording {
            return None;
        }
        self.recording = false;
        self.sampler = None;
        cx.notify();
        let length = motion::now(cx) - self.started;
        Some(Duration::from_secs_f64(length.max(0.)))
    }

    pub(super) fn send(this: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let sent = this.update(cx, |this, cx| {
            let length = this.stop(cx)?;
            let shown = cx.background_executor().timer(SENT);
            this.sent = Some(cx.spawn(async move |this, cx| {
                shown.await;
                this.update(cx, |this, cx| {
                    this.sent = None;
                    cx.notify();
                })
                .ok();
            }));
            Some((length, this.on_send.clone()))
        });
        if let Some((length, Some(on_send))) = sent {
            on_send(length, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_counts_minutes() {
        let at = |seconds| clock(Duration::from_secs_f32(seconds));
        assert_eq!(at(0.), "0:00");
        assert_eq!(at(9.99), "0:09");
        assert_eq!(at(61.), "1:01");
        assert_eq!(at(3_725.), "62:05");
    }

    #[test]
    fn a_new_bar_grows_to_its_height() {
        let sample = Sample {
            value: 0.8,
            since: Some(10.),
        };
        assert_eq!(scale_at(&sample, 10.), Sample::LEAST);
        assert!((scale_at(&sample, 10.2) - 0.8).abs() < 1e-6);
        let old = Sample {
            value: 0.,
            since: None,
        };
        assert_eq!(scale_at(&old, 0.), Sample::LEAST);
    }

    #[test]
    fn the_strip_is_home_when_the_next_sample_comes() {
        assert_eq!(slide_at(None, 5.), 0.);
        assert_eq!(slide_at(Some(5.), 5.), 1.);
        assert!((slide_at(Some(5.), 5.045) - 0.5).abs() < 1e-4);
        assert_eq!(slide_at(Some(5.), 9.), 0.);
    }
}
