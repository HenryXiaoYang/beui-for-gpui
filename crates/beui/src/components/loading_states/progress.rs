use crate::{
    in_sight::in_sight,
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::accesskit::Live;
use std::time::Duration;

/// A pulsing grid, what the agent is doing, and for how long.
///
/// ```
/// # use beui::loading_states::AgentProgress;
/// AgentProgress::new("progress").label("Reading files");
/// ```
#[derive(IntoElement)]
pub struct AgentProgress {
    id: ElementId,
    label: SharedString,
    aria_label: Option<SharedString>,
    elapsed: Option<f64>,
    initial: f64,
    running: bool,
    style: StyleRefinement,
}

impl AgentProgress {
    /// Says "Churning" and counts from 0 seconds. `id` is unique among its siblings, and the count
    /// is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Churning".into(),
            aria_label: None,
            elapsed: None,
            initial: 0.,
            running: true,
            style: StyleRefinement::default(),
        }
    }

    /// What the agent is doing, shown between the grid and the time. "Churning" by default.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Its name for assistive technology, which is "Churning, in progress" for example.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// The time to show, for controlled use: it doesn't count then. Otherwise it counts by itself.
    pub fn elapsed(mut self, elapsed: Duration) -> Self {
        self.elapsed = Some(elapsed.as_secs_f64());
        self
    }

    /// Where its own count starts.
    pub fn default_elapsed(mut self, elapsed: Duration) -> Self {
        self.initial = elapsed.as_secs_f64();
        self
    }

    /// Whether it counts, which it does by default. Turned on again it starts over. The grid pulses
    /// either way, and [`elapsed`](Self::elapsed) makes this do nothing.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }
}

impl Styled for AgentProgress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A count of the time that moves every tenth of a second.
struct Timer {
    /// What it was started with, and when. `None` while it stands still.
    started: Option<(f64, f64)>,
    shown: f64,
}

impl Timer {
    fn at(&mut self, now: f64, initial: f64, running: bool) -> f64 {
        if !running {
            self.started = None;
            return self.shown;
        }
        if self.started.is_none_or(|(from, _)| from != initial) {
            self.started = Some((initial, now));
        }
        let since = self.started.map_or(now, |(_, since)| since);
        // Times add up to a little less than they should.
        let ticks = ((now - since) * 10. + 1e-6).floor();
        if ticks > 0. {
            self.shown = initial + ticks / 10.;
        }
        self.shown
    }
}

/// `151.6` as `2m 31.6s`.
fn format(seconds: f64) -> String {
    let seconds = seconds.max(0.);
    let minutes = (seconds / 60.).floor();
    let rest = seconds % 60.;
    // JavaScript rounds a tie up, where Rust goes to the even digit.
    let rest = if (rest * 4.).fract() == 0. {
        rest.next_up()
    } else {
        rest
    };
    if minutes > 0. {
        format!("{minutes}m {rest:.1}s")
    } else {
        format!("{rest:.1}s")
    }
}

impl RenderOnce for AgentProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let name = self.aria_label;
        let name = name.unwrap_or_else(|| format!("{}, in progress", self.label).into());
        window.with_id(self.id.clone(), |window| {
            let clock = motion::elapsed("clock", (), Some(0.), window, cx);
            let now = motion::now(cx);
            let elapsed = self.elapsed.unwrap_or_else(|| {
                let timer = window.use_keyed_state("timer", cx, |_, _| Timer {
                    started: None,
                    shown: self.initial,
                });
                timer.update(cx, |timer, _| timer.at(now, self.initial, self.running))
            });
            let mut root = div()
                .id(self.id)
                .announce(name, Live::Polite)
                .flex()
                .flex_none()
                .items_center()
                .gap_3()
                .mono()
                .type_sm()
                .text_color(theme.muted_foreground);
            root.style().refine(&self.style);
            let root = root
                .child(grid(clock, motion::reduced_motion(cx)))
                .child(
                    div()
                        .flex_none()
                        .font_family(crate::font::SANS)
                        .medium()
                        .child(text(self.label).nowrap()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_color(alpha(theme.muted_foreground, 0.7))
                        .child(text(format(elapsed)).tabular().nowrap()),
                );
            in_sight(true, root)
        })
    }
}

/// Nine squares that light up one after the other, `t` seconds in.
fn grid(t: f32, reduce: bool) -> impl IntoElement {
    const GAP: f32 = 2.;
    const CELL: f32 = (20. - 2. * GAP) / 3.;
    drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let device = window.scale_factor();
        for i in 0..9 {
            let progress = ((t - i as f32 * 0.14).max(0.) / 1.55).fract();
            let (dim, bright) = if reduce { (0.35, 0.8) } else { (0.28, 1.) };
            // Browsers ease a fade once from end to end, and `motion` the scale from step to step.
            let eased = Ease::IN_OUT.at(progress);
            let opacity = motion::keyframes(&[dim, bright, dim], &[], Ease::LINEAR, eased);
            let small = if reduce { 1. } else { 0.72 };
            let scale = motion::keyframes(&[small, 1., small], &[], Ease::IN_OUT, progress);
            let at = |nth: usize| nth as f32 * (CELL + GAP);
            let cell = bounds.origin + point(px(at(i % 3)), px(at(i / 3)));
            // Browsers put the sides of a box on device pixels before they scale it.
            let snap = |x: f32| (x * device).round() / device;
            let sides = |start: Pixels| {
                let (start, end) = (f32::from(start), f32::from(start) + CELL);
                (start + CELL / 2., snap(start), snap(end))
            };
            let ((x, left, right), (y, top, bottom)) = (sides(cell.x), sides(cell.y));
            let square = rounded([left - x, top - y, right - x, bottom - y]);
            let at = Placement::at(point(px(x), px(y)), scale);
            square.fill(at, alpha(color, opacity), window);
        }
    })
    .size_5()
    .flex_none()
}

/// A box with its corners rounded by 1.
fn rounded([left, top, right, bottom]: [f32; 4]) -> SvgPath {
    SvgPath::builder()
        .move_to(left + 1., top)
        .line_to(right - 1., top)
        .arc_to(1., 1., false, true, [right, top + 1.])
        .line_to(right, bottom - 1.)
        .arc_to(1., 1., false, true, [right - 1., bottom])
        .line_to(left + 1., bottom)
        .arc_to(1., 1., false, true, [left, bottom - 1.])
        .line_to(left, top + 1.)
        .arc_to(1., 1., false, true, [left + 1., top])
        .close()
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_as_in_javascript() {
        let times = [-3., 0., 0.25, 0.15, 59.94, 60., 151.6, 3600.];
        let shown = times.map(format);
        let expected = [
            "0.0s", "0.0s", "0.3s", "0.1s", "59.9s", "1m 0.0s", "2m 31.6s", "60m 0.0s",
        ];
        assert_eq!(shown, expected);
    }

    #[test]
    fn it_counts_in_tenths_and_starts_over() {
        let mut timer = Timer {
            started: None,
            shown: 5.,
        };
        assert_eq!(timer.at(10., 5., true), 5.);
        assert_eq!(timer.at(10.099, 5., true), 5.);
        assert_eq!(timer.at(10.31, 5., true), 5.3);
        assert_eq!(timer.at(11., 5., false), 5.3);
        assert_eq!(timer.at(12., 5., true), 5.3);
        assert_eq!(timer.at(12.1, 5., true), 5.1);
        assert_eq!(timer.at(12.2, 8., true), 5.1);
        assert_eq!(timer.at(12.3, 8., true), 8.1);
    }
}
