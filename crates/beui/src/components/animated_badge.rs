//! Animated badge.

use crate::{Transform, in_sight::in_sight, palette, prelude::*};
use gpui::{AvailableSpace, Bounds};

/// What a badge reports. Sets its colors and its icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedBadgeStatus {
    /// Gray, with a circle.
    #[default]
    Neutral,
    /// In the primary color, with an info icon.
    Info,
    /// Green, with a check mark.
    Success,
    /// Amber, with a triangle.
    Warning,
    /// In the destructive color, with a cross.
    Danger,
    /// Spins its icon and pulses.
    Loading,
}

/// Height, padding and text size of an [`AnimatedBadge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedBadgeSize {
    /// 24px high.
    Sm,
    /// 32px high.
    #[default]
    Md,
}

/// A status pill whose icon and label roll over when they change, while the pill stretches to fit.
///
/// ```
/// # use beui::{animated_badge::{AnimatedBadge, AnimatedBadgeStatus}, prelude::*};
/// AnimatedBadge::new("sync")
///     .status(AnimatedBadgeStatus::Success)
///     .label("Synced");
/// ```
#[derive(IntoElement)]
pub struct AnimatedBadge {
    id: ElementId,
    status: AnimatedBadgeStatus,
    size: AnimatedBadgeSize,
    label: SharedString,
    icon: Option<Icon>,
    show_icon: bool,
    pulse: Option<bool>,
    content_key: Option<SharedString>,
    style: StyleRefinement,
}

impl AnimatedBadge {
    /// Shows only a neutral icon until it has a [`label`](Self::label). `id` must be unique among
    /// its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            status: AnimatedBadgeStatus::default(),
            size: AnimatedBadgeSize::default(),
            label: SharedString::default(),
            icon: None,
            show_icon: true,
            pulse: None,
            content_key: None,
            style: StyleRefinement::default(),
        }
    }

    /// What it reports, [`AnimatedBadgeStatus::Neutral`] by default. A new one swaps the icon and
    /// the colors.
    pub fn status(mut self, status: AnimatedBadgeStatus) -> Self {
        self.status = status;
        self
    }

    /// Its height, [`AnimatedBadgeSize::Md`] by default.
    pub fn size(mut self, size: AnimatedBadgeSize) -> Self {
        self.size = size;
        self
    }

    /// The text. Without any the badge is only its icon.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// An icon in place of the status's own. It doesn't spin while loading.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether there is an icon before the label. On by default.
    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    /// Whether the background breathes. By default it does while loading.
    pub fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = Some(pulse);
        self
    }

    /// Rolls the label when this changes, instead of when the text does.
    pub fn content_key(mut self, key: impl Into<SharedString>) -> Self {
        self.content_key = Some(key.into());
        self
    }
}

/// Changes the badge's layout, `bg`, `border_color` and `text_color`.
impl Styled for AnimatedBadge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const ROLL_EXIT: Transition = Transition::tween(0.14, Ease::OUT);
const ROLL_BLUR: f32 = 3.;

impl AnimatedBadgeStatus {
    fn icon(self) -> Icon {
        match self {
            Self::Neutral => lucide::CIRCLE,
            Self::Info => lucide::INFO,
            Self::Success => lucide::CHECK,
            Self::Warning => lucide::TRIANGLE_ALERT,
            Self::Danger => lucide::X,
            Self::Loading => lucide::LOADER_CIRCLE,
        }
    }

    /// Border, background and text.
    fn colors(self, theme: &crate::Theme) -> [Hsla; 3] {
        let tinted = |color: Hsla, text: Hsla| [alpha(color, 0.3), alpha(color, 0.1), text];
        match self {
            Self::Neutral => [theme.border, theme.card, theme.muted_foreground],
            Self::Info | Self::Loading => [alpha(theme.primary, 0.3), theme.muted, theme.primary],
            Self::Success => tinted(
                palette::EMERALD_500.into(),
                if theme.dark {
                    palette::EMERALD_400.into()
                } else {
                    palette::EMERALD_600.into()
                },
            ),
            Self::Warning => tinted(
                palette::AMBER_500.into(),
                if theme.dark {
                    palette::AMBER_400.into()
                } else {
                    palette::AMBER_600.into()
                },
            ),
            Self::Danger => tinted(theme.destructive, theme.destructive),
        }
    }
}

struct Metrics {
    height: f32,
    padding: f32,
    gap: f32,
    icon: f32,
    text: (f32, f32),
}

impl AnimatedBadgeSize {
    fn metrics(self) -> Metrics {
        match self {
            Self::Sm => Metrics {
                height: 24.,
                padding: 8.,
                gap: 6.,
                icon: 12.,
                text: (11., 16.5),
            },
            Self::Md => Metrics {
                height: 32.,
                padding: 12.,
                gap: 8.,
                icon: 14.,
                text: (12., 16.),
            },
        }
    }
}

impl RenderOnce for AnimatedBadge {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let metrics = self.size.metrics();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let [border, background, color] = self.status.colors(&theme);
            // They belong to the pill, which is not always where the badge's box is.
            let border = self.style.border_color.take().unwrap_or(border);
            let background = match self.style.background.take() {
                Some(gpui::Fill::Color(fill)) => fill.as_solid().unwrap_or(background),
                None => background,
            };
            let color = self.style.text.color.take().unwrap_or(color);
            let fade = Transition::css(0.3, Ease::TAILWIND);
            let border = animated("border", border, fade, window, cx);
            let background = animated("background", background, fade, window, cx);
            let color = animated("color", color, fade, window, cx);

            let pulse = self
                .pulse
                .unwrap_or(self.status == AnimatedBadgeStatus::Loading);
            let pulse = (pulse && !reduce).then(|| {
                let seconds = window.with_id("pulse", |window| {
                    motion::elapsed("breath", (), Some(0.), window, cx)
                });
                let breath = (seconds / 1.6).fract();
                let opacity = motion::keyframes(
                    &[0.06, 0.18, 0.06],
                    &[],
                    Ease::LINEAR,
                    Ease::IN_OUT.at(breath),
                );
                alpha(color, opacity)
            });

            let icon = self
                .show_icon
                .then(|| self.icons(&metrics, reduce, window, cx));
            let (label, width) = match self.label.is_empty() {
                true => (None, 0.),
                false => {
                    let (label, width) = self.labels(&metrics, reduce, window, cx);
                    (Some(label), width)
                }
            };
            let edge = metrics.padding + 1.;
            let label_left = match (&icon, &label) {
                (Some(_), Some(_)) => edge + metrics.icon + metrics.gap,
                (Some(_), None) => edge + metrics.icon,
                (None, _) => edge,
            };
            let line_height = metrics.text.1;
            let icon = icon.map(|icon| {
                let top = (metrics.height - metrics.icon) / 2.;
                div().absolute().left(px(edge)).top(px(top)).child(icon)
            });

            let morph = gpui::canvas(
                move |bounds, window, cx| {
                    let shown = if reduce {
                        bounds
                    } else {
                        glide(bounds, window, cx)
                    };
                    let stretch = shown.size.width / bounds.size.width.max(px(1.));
                    // The pill stretches, corners and all; what is in it keeps its shape.
                    let pill = div()
                        .cover()
                        .rounded_full()
                        .border_1()
                        .border_color(border)
                        .bg(background)
                        .when_some(pulse, |this, color| {
                            this.child(div().cover().rounded_full().bg(color))
                        });
                    // Rounds halves down the page, as Chrome does and GPUI's layout doesn't.
                    let scale = window.scale_factor();
                    let top = shown.origin.y + (bounds.size.height - px(line_height)) / 2.;
                    let top = px((f32::from(top) * scale + 0.5).floor() / scale) - shown.origin.y;
                    let label = label
                        .map(|label| div().absolute().left(px(label_left)).top(top).child(label));
                    let content = div().relative().h_full().w(shown.size.width);
                    let clipped = effect(content.children(icon).children(label))
                        .rounded(bounds.size.height / 2.);
                    let badge = div()
                        .relative()
                        .size_full()
                        .child(
                            effect(pill)
                                .origin(0., 0.5)
                                .transform(Transform::new().scale_xy(stretch, 1.)),
                        )
                        // At rest nothing reaches past the pill's edge.
                        .child(if stretch == 1. {
                            clipped
                        } else {
                            clipped.clip()
                        });
                    let mut badge = badge.into_any_element();
                    badge.prepaint_as_root(
                        shown.origin,
                        bounds.size.map(AvailableSpace::Definite),
                        window,
                        cx,
                    );
                    badge
                },
                |_, mut badge, window, cx| badge.paint(window, cx),
            );
            let natural = label_left + width + edge;
            let mut root = div()
                .id(id)
                .relative()
                .flex_none()
                .h(px(metrics.height))
                .medium()
                .type_px(metrics.text.0, metrics.text.1)
                .text_color(color)
                .role(gpui::Role::Label)
                .aria_value(self.label)
                .child(div().w(px(natural)))
                .child(morph.cover());
            root.style().refine(&self.style);
            in_sight(pulse.is_some(), root)
        })
    }
}

/// How far one icon or label has rolled in or out.
struct Roll {
    opacity: f32,
    /// 1 is below its place, -1 above.
    shift: f32,
    blur: f32,
}

impl Roll {
    /// An item that is there from the start doesn't roll in.
    fn new(initial: bool, open: bool, reduce: bool, window: &mut Window, cx: &mut App) -> Self {
        let transition = match open {
            _ if reduce => Transition::NONE,
            true => motion::SPRING_SWAP,
            false => ROLL_EXIT,
        };
        let from = if initial || reduce { 0. } else { 100. };
        let target = if open || reduce { 0. } else { -100. };
        let shown = if open { 1. } else { 0. };
        let start = if initial || reduce { 1. } else { 0. };
        Self {
            opacity: animated_from("opacity", start, shown, transition, window, cx),
            shift: animated_from("shift", from, target, transition, window, cx) / 100.,
            blur: animated_from("blur", from, -target, transition, window, cx).max(0.) / 100.,
        }
    }

    fn apply(&self, content: impl IntoElement, distance: f32) -> crate::Effect {
        effect(content)
            .opacity(self.opacity)
            .transform(Transform::new().translate(0., self.shift * distance))
            .blur(ROLL_BLUR * self.blur)
    }
}

impl AnimatedBadge {
    /// The status's icon, and those of earlier ones that are leaving.
    fn icons(
        &self,
        metrics: &Metrics,
        reduce: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let exit = if reduce { Transition::NONE } else { ROLL_EXIT };
        let statuses =
            motion::presence_list("icons", &[self.status], Transition::NONE, exit, window, cx);
        let mut slot = div()
            .relative()
            .flex_none()
            .size(px(metrics.icon))
            .overflow_hidden();
        for item in statuses {
            let status = item.key;
            let icon = window.with_id(("icon", status as usize), |window| {
                let open = item.presence.open;
                let roll = Roll::new(item.initial, open, reduce, window, cx);
                let spins =
                    status == AnimatedBadgeStatus::Loading && self.icon.is_none() && !reduce;
                let turn = if spins {
                    360. * motion::elapsed("spin", (), Some(0.), window, cx).fract()
                } else {
                    0.
                };
                let icon = self.icon.unwrap_or(status.icon());
                in_sight(spins, roll.apply(icon.px(metrics.icon).rotate(turn), 12.))
            });
            slot = slot.child(div().cover().child(icon));
        }
        slot.into_any_element()
    }

    /// The label with those that are leaving, and the label's width.
    fn labels(
        &self,
        metrics: &Metrics,
        reduce: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> (AnyElement, f32) {
        let exit = if reduce { Transition::NONE } else { ROLL_EXIT };
        let key = self.content_key.as_ref().unwrap_or(&self.label).clone();
        let labels = motion::presence_list("labels", &[key], Transition::NONE, exit, window, cx);
        let (size, line_height) = metrics.text;
        let line = |label: SharedString| text(label).tabular().nowrap();
        let width = {
            let mut style = window.text_style();
            style.font_size = px(size).into();
            style.font_weight = gpui::FontWeight::MEDIUM;
            style.refine(&self.style.text);
            let shaped = line(self.label.clone()).shape(&style, window);
            shaped.clusters.last().map_or(0., |last| last.right)
        };
        // Clips only above and below, so that a longer label can run on while it leaves.
        const REACH: f32 = 999.;
        let mut slot = div()
            .absolute()
            .top_0()
            .left(px(-REACH))
            .right(px(-REACH))
            .h(px(line_height))
            .overflow_hidden();
        for item in labels {
            let label = window.with_id(item.key, |window| {
                let open = item.presence.open;
                // One that leaves keeps the text it had.
                let last = window.use_keyed_state("text", cx, |_, _| self.label.clone());
                if open {
                    last.update(cx, |last, _| *last = self.label.clone());
                }
                let last = last.read(cx).clone();
                Roll::new(item.initial, open, reduce, window, cx)
                    .apply(line(last), 0.9 * line_height)
            });
            slot = slot.child(div().absolute().top_0().left(px(REACH)).child(label));
        }
        let slot = div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(line_height))
            .child(slot);
        (slot.into_any_element(), width)
    }
}

/// Where a box is on its way from where it was to `bounds`, which starts when its size changes:
/// `motion`'s `layout`. Call it while its element is laid out.
fn glide(bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Bounds<Pixels> {
    struct Glide {
        trips: usize,
        from: Bounds<Pixels>,
        to: Bounds<Pixels>,
        shown: Bounds<Pixels>,
    }
    let state = window.use_keyed_state("glide", cx, |_, _| Glide {
        trips: 0,
        from: bounds,
        to: bounds,
        shown: bounds,
    });
    let (trips, from) = state.update(cx, |glide, _| {
        if glide.to.size != bounds.size {
            glide.trips += 1;
            glide.from = glide.shown;
        } else {
            // It was scrolled or moved, along with its journey.
            glide.from.origin += bounds.origin - glide.to.origin;
        }
        glide.to = bounds;
        (glide.trips, glide.from)
    });
    if trips == 0 {
        return bounds;
    }
    let spring = motion::SPRING_LAYOUT;
    let t = animated_from(("trip", trips), 0., 1000., spring, window, cx) / 1000.;
    let mix = |from: Pixels, to: Pixels| from + (to - from) * t;
    let shown = Bounds::new(
        point(mix(from.origin.x, bounds.origin.x), bounds.origin.y),
        size(mix(from.size.width, bounds.size.width), bounds.size.height),
    );
    state.update(cx, |glide, _| glide.shown = shown);
    shown
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};
    use std::{cell::Cell, rc::Rc};

    struct Stage(Box<dyn Fn(&mut App) -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p_5().child((self.0)(cx))
        }
    }

    fn open(
        draw: impl Fn(&mut App) -> AnyElement + 'static,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }

    #[gpui::test]
    fn only_a_loading_badge_keeps_moving(cx: &mut TestAppContext) {
        use AnimatedBadgeStatus::*;
        let status = Rc::new(Cell::new(Loading));
        let shown = status.clone();
        let cx = open(
            move |_| {
                let label = format!("{:?}", shown.get());
                AnimatedBadge::new("badge")
                    .status(shown.get())
                    .label(label)
                    .into_any_element()
            },
            cx,
        );
        for next in [Success, Warning, Danger, Info, Neutral, Loading, Success] {
            status.set(next);
            redraw(cx);
            // The one before it is still leaving when the next one comes.
            assert!(frames(cx, 4) > 0);
        }
        frames(cx, 200);
        assert_eq!(frames(cx, 10), 0, "never comes to rest");
        status.set(Loading);
        redraw(cx);
        frames(cx, 200);
        assert_eq!(frames(cx, 10), 10);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        redraw(cx);
        frames(cx, 2);
        assert_eq!(frames(cx, 10), 0, "moves in spite of the setting");
    }

    #[gpui::test]
    fn a_screen_reader_reads_the_badge(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || AnimatedBadge::new("badge").label("Synced"));
        assert_eq!(tree, "Label =\"Synced\"\n");
    }
}
