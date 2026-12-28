//! Context Meter.

mod morph;
mod parts;

pub use crate::overlay::{Align, Side};

use crate::{
    format::NumberFormat,
    in_sight::in_sight,
    interaction::focus_visible,
    number::AnimatedNumber,
    overlay::{Dismiss, overlay},
    prelude::*,
    tooltip::Tooltip,
};
use gpui::{ClickEvent, CursorStyle, Entity, FocusHandle, Role, deferred};
use morph::{Morph, Part, Shape, fading};
use parts::{Entrance, bar, ring as arc, shade};
use std::{rc::Rc, time::Duration};

type FormatTokens = Rc<dyn Fn(u64) -> SharedString>;
type OnCompact = Rc<dyn Fn(&mut Window, &mut App)>;

/// The ring and the bar spring to new values with a slight settle.
fn fill_spring() -> Transition {
    Transition::spring_for(0.55, 0.18)
}

/// The contents fade out fast as the panel folds, so the fold reads clean.
const CONTENT_OUT: Transition = Transition::tween(0.12, Ease::OUT);

/// The width of the open panel.
const WIDTH: f32 = 288.;
/// The height of the pill, and of the panel's header.
const ROW: f32 = 32.;

/// A part of what fills the context window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextSegment {
    key: SharedString,
    label: SharedString,
    tokens: u64,
}

impl ContextSegment {
    /// `key` tells the segment from the others and stays the same while its size changes.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, tokens: u64) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            tokens,
        }
    }
}

/// The texts of a [`ContextMeter`]. `{percent}`, `{used}` and `{limit}` stand for its numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMeterLabels {
    /// Names the pill for assistive technology. "Context window: {percent}% used, {used} of {limit}
    /// tokens" by default.
    pub trigger: SharedString,
    /// Names the header of the open panel, which closes it. "Hide context breakdown" by default.
    pub collapse: SharedString,
    /// Goes after the number of tokens used. "/ {limit} tokens" by default.
    pub tokens: SharedString,
    /// Last in the panel's list, for what is left of the limit, "Free" by default.
    pub free: SharedString,
    /// Shown at the bottom of the panel in the warning color, "Nearing the limit. Compact to free
    /// up space." by default.
    pub warning: SharedString,
    /// Takes the warning's place in the danger color, "Almost full. Older messages may be dropped."
    /// by default.
    pub danger: SharedString,
    /// Read out when the warning or danger color is reached. "Context window {percent}% full" by
    /// default.
    pub warning_reached: SharedString,
    /// Name and tooltip of the button of [`on_compact`](ContextMeter::on_compact), "Compact" by
    /// default.
    pub compact: SharedString,
    /// Name and tooltip of the compact button while [`compacting`](ContextMeter::compacting) is on,
    /// "Compacting" by default.
    pub compacting: SharedString,
}

impl Default for ContextMeterLabels {
    fn default() -> Self {
        Self {
            trigger: "Context window: {percent}% used, {used} of {limit} tokens".into(),
            collapse: "Hide context breakdown".into(),
            tokens: "/ {limit} tokens".into(),
            free: "Free".into(),
            warning: "Nearing the limit. Compact to free up space.".into(),
            danger: "Almost full. Older messages may be dropped.".into(),
            warning_reached: "Context window {percent}% full".into(),
            compact: "Compact".into(),
            compacting: "Compacting".into(),
        }
    }
}

/// A pill with a ring that shows how much of a model's context window a chat uses. Pressed, the
/// pill itself grows into a breakdown of what fills it, over what is around it.
///
/// The app counts the tokens: pass the segments in, and shrink them when it compacts.
///
/// ```
/// # use beui::{context_meter::{ContextMeter, ContextSegment}, prelude::*};
/// ContextMeter::new("context", 200_000)
///     .segment(ContextSegment::new("system", "System prompt", 6_200))
///     .segment(ContextSegment::new("messages", "Messages", 84_000))
///     .on_compact(|_, _| println!("summarize the conversation"));
/// ```
#[derive(IntoElement)]
pub struct ContextMeter {
    id: ElementId,
    limit: u64,
    segments: Vec<ContextSegment>,
    warn_at: f32,
    danger_at: f32,
    on_compact: Option<OnCompact>,
    compacting: bool,
    format_tokens: FormatTokens,
    side: Side,
    align: Align,
    labels: ContextMeterLabels,
    style: StyleRefinement,
}

impl ContextMeter {
    /// `limit` is the size of the context window in tokens.
    pub fn new(id: impl Into<ElementId>, limit: u64) -> Self {
        Self {
            id: id.into(),
            limit,
            segments: Vec::new(),
            warn_at: 0.8,
            danger_at: 0.95,
            on_compact: None,
            compacting: false,
            format_tokens: Rc::new(compact_tokens),
            side: Side::Top,
            align: Align::Start,
            labels: ContextMeterLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one part of what fills the context window, after those that are already there.
    pub fn segment(mut self, segment: ContextSegment) -> Self {
        self.segments.push(segment);
        self
    }

    /// What fills the context window, in the order it is shown. The meter shows the sum.
    pub fn segments(mut self, segments: impl IntoIterator<Item = ContextSegment>) -> Self {
        self.segments.extend(segments);
        self
    }

    /// The share of the window, from 0 to 1, from where it has the warning color. 0.8 by default.
    pub fn warn_at(mut self, share: f32) -> Self {
        self.warn_at = share;
        self
    }

    /// The share of the window, from 0 to 1, from where it has the danger color. 0.95 by default.
    pub fn danger_at(mut self, share: f32) -> Self {
        self.danger_at = share;
        self
    }

    /// Adds a button to the panel, which calls this to make room.
    pub fn on_compact(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_compact = Some(Rc::new(handler));
        self
    }

    /// Whether room is being made: the button spins and takes no press. Shows nothing without
    /// [`on_compact`](Self::on_compact).
    pub fn compacting(mut self, compacting: bool) -> Self {
        self.compacting = compacting;
        self
    }

    /// Writes a number of tokens. 42.1k by default.
    pub fn format_tokens<S: Into<SharedString>>(
        mut self,
        format: impl Fn(u64) -> S + 'static,
    ) -> Self {
        self.format_tokens = Rc::new(move |tokens| format(tokens).into());
        self
    }

    /// Which way it opens: up with [`Side::Top`], the default, and down with [`Side::Bottom`].
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// The edge of the pill that stays in place as it grows: the left one by default, and the
    /// right one with [`Align::End`].
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Replaces every text of the pill and its panel, for translation. The names of the segments
    /// come with the segments.
    pub fn labels(mut self, labels: ContextMeterLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for ContextMeter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn compact_tokens(tokens: u64) -> SharedString {
    let format = NumberFormat::new().compact().max_decimals(1);
    format.format(tokens as f64).to_lowercase().into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Normal,
    Warning,
    Danger,
}

/// The numbers a meter shows.
#[derive(Clone, Debug, PartialEq)]
struct Usage {
    used: u64,
    share: f32,
    percent: u32,
    level: Level,
    /// Where each segment ends along the bar, from 0 to 1.
    ends: Vec<f32>,
}

impl Usage {
    fn new(segments: &[ContextSegment], limit: u64, warn_at: f32, danger_at: f32) -> Self {
        let share = |tokens: u64| match limit {
            0 => 0.,
            _ => (tokens as f64 / limit as f64).min(1.) as f32,
        };
        let mut used = 0u64;
        let ends = segments
            .iter()
            .map(|segment| {
                used = used.saturating_add(segment.tokens);
                share(used)
            })
            .collect();
        let percent = (share(used) * 100.).round();
        // From the rounded percent, so the color always agrees with the number shown.
        // A share such as 0.55 is not exact, and must not miss its own percent.
        let reached = |share: f32| percent >= share * 100. - 1e-3;
        let level = if reached(danger_at) {
            Level::Danger
        } else if reached(warn_at) {
            Level::Warning
        } else {
            Level::Normal
        };
        Self {
            used,
            share: share(used),
            percent: percent as u32,
            level,
            ends,
        }
    }
}

struct State {
    open: bool,
    level: Level,
    /// Set as the level rises, and not by every change in between.
    announcement: SharedString,
    /// Opened or closed with the keyboard, which skips the morph.
    instant: bool,
    pill: FocusHandle,
    header: FocusHandle,
    panel: FocusHandle,
}

fn set_open(
    state: &Entity<State>,
    open: bool,
    by_keyboard: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let focus = state.update(cx, |state, cx| {
        // A press beside the controls gives the panel itself the focus, which counts for nothing.
        let held = state.panel.contains_focused(window, cx) && !state.panel.is_focused(window);
        state.open = open;
        state.instant = by_keyboard;
        cx.notify();
        match open {
            true => by_keyboard.then(|| state.header.clone()),
            false => held.then(|| state.pill.clone()),
        }
    });
    // What takes it is only there from the next frame.
    if let Some(focus) = focus {
        window.on_next_frame(move |window, cx| focus.focus(window, cx));
    }
}

impl RenderOnce for ContextMeter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let theme = *cx.theme();
            let reduce = motion::reduced_motion(cx);
            let usage = Usage::new(&self.segments, self.limit, self.warn_at, self.danger_at);
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                open: false,
                level: usage.level,
                announcement: SharedString::default(),
                instant: false,
                pill: cx.focus_handle().tab_stop(true),
                header: cx.focus_handle().tab_stop(true),
                panel: cx.focus_handle(),
            });
            let (open, still) = {
                let state = state.read(cx);
                (state.open, reduce || state.instant)
            };
            let fill = if reduce {
                Transition::NONE
            } else {
                fill_spring()
            };
            let progress = animated("progress", usage.share, fill, window, cx);
            let color = match usage.level {
                Level::Normal => theme.primary,
                Level::Warning => theme.warning,
                Level::Danger => theme.destructive,
            };
            let recolor = Transition::css(0.2, Ease::TAILWIND);
            let ring_color = animated("ring-color", color, recolor, window, cx);
            // The pill and the panel's header share this row, so the morph is seamless.
            let reading = || {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1p5()
                    .child(arc(progress, ring_color))
                    .child(parts::percent(usage.percent))
            };

            let morph = Morph::new(open, still, window, cx);
            let align_end = matches!(self.align, Align::End);
            let down = matches!(self.side, Side::Bottom);

            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && !open;
            let pill_fill = if hovered {
                alpha(theme.muted, 0.6)
            } else {
                theme.background
            };
            let pill_fill = animated("pill-fill", pill_fill, Transition::CSS, window, cx);
            let (pill_focus, header_focus, panel_focus) = {
                let state = state.read(cx);
                (
                    state.pill.clone(),
                    state.header.clone(),
                    state.panel.clone(),
                )
            };
            let ringed = focus_visible("pill-ring", &pill_focus, window, cx) && !open;
            let fill_label = |label: &SharedString| -> SharedString {
                label
                    .replace("{percent}", &usage.percent.to_string())
                    .replace("{used}", &(self.format_tokens)(usage.used))
                    .replace("{limit}", &(self.format_tokens)(self.limit))
                    .into()
            };
            let announcement = state.update(cx, |state, _| {
                if state.level != usage.level {
                    state.announcement = if usage.level > state.level {
                        fill_label(&self.labels.warning_reached)
                    } else {
                        SharedString::default()
                    };
                    state.level = usage.level;
                }
                state.announcement.clone()
            });
            let pill = morph.pill.map(|opacity| {
                let toggled = state.clone();
                let button = pointer
                    .track(div().id("pill"))
                    .cover()
                    .when(!open, |this| {
                        this.track_focus(&pill_focus)
                            .role(Role::Button)
                            .aria_label(fill_label(&self.labels.trigger))
                            .aria_expanded(false)
                            .cursor(CursorStyle::PointingHand)
                            .on_click(move |event, window, cx| {
                                set_open(&toggled, true, by_keyboard(event), window, cx);
                            })
                    })
                    .when(ringed, |this| {
                        this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
                    })
                    .child(morph.surface(Shape::Pill, pill_fill, theme.border))
                    .child(
                        morph.shifted(Part::Pill, row().pl(px(9.)).pr(px(13.)).child(reading())),
                    );
                effect(button).opacity(opacity)
            });

            let panel = morph.panel.map(|opacity| {
                window.with_id(("panel", morph.count), |window| {
                    let contents = self.contents(&usage, still, color, window, cx);
                    let shown = animated(
                        "contents",
                        if open { 1. } else { 0. },
                        CONTENT_OUT,
                        window,
                        cx,
                    );
                    let toggled = state.clone();
                    let header_lit = focus_visible("header", &header_focus, window, cx);
                    // Points the way the panel folds back.
                    let chevron = lucide::CHEVRON_DOWN
                        .size_4()
                        .rotate(if down { 180. } else { 0. })
                        .text_color(theme.muted_foreground);
                    // The ring stays where it was in the pill.
                    let (first, last) = match align_end {
                        false => (reading().into_any_element(), chevron.into_any_element()),
                        true => (chevron.into_any_element(), reading().into_any_element()),
                    };
                    let header = row()
                        .id("header")
                        .w_full()
                        .pl_2()
                        .pr_3()
                        .justify_between()
                        .when(header_lit, |this| this.bg(alpha(theme.muted, 0.6)))
                        .when(open, |this| {
                            this.track_focus(&header_focus)
                                .role(Role::Button)
                                .aria_label(self.labels.collapse.clone())
                                .aria_expanded(true)
                                .cursor(CursorStyle::PointingHand)
                                .on_click(move |event, window, cx| {
                                    set_open(&toggled, false, by_keyboard(event), window, cx);
                                })
                        })
                        .child(first)
                        .child(last);
                    let width = px(WIDTH).min(window.viewport_size().width - px(32.));
                    let tracker = bounds_tracker("bounds", window, cx);
                    let column = div()
                        .flex()
                        .when(down, |this| this.flex_col())
                        .when(!down, |this| this.flex_col_reverse())
                        .w_full()
                        .p(px(1.))
                        .child(morph.shifted(Part::Header, header))
                        .child(morph.shifted(Part::Contents, effect(contents).opacity(shown)));
                    let dismissed = state.clone();
                    let dismiss = open.then(|| {
                        overlay("dismiss", div()).panel(&tracker).on_dismiss(
                            move |reason, window, cx| {
                                let escape = reason == Dismiss::Escape;
                                set_open(&dismissed, false, escape, window, cx);
                            },
                        )
                    });
                    let body = div()
                        .id("panel")
                        .track_focus(&panel_focus)
                        .relative()
                        .w_full()
                        .when(open, |this| this.occlude())
                        .child(morph.measure())
                        .child(tracker.probe())
                        .child(morph.surface(Shape::Panel, theme.background, theme.border))
                        .child(column);
                    let body = crate::modal::inert(
                        effect(body).opacity(opacity).mask(morph.clip()),
                        !open,
                    );
                    div()
                        .absolute()
                        .w(width)
                        .map(|this| if down { this.top_0() } else { this.bottom_0() })
                        .map(|this| {
                            if align_end {
                                this.right_0()
                            } else {
                                this.left_0()
                            }
                        })
                        .child(body)
                        .children(dismiss)
                })
            });

            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .text_color(theme.foreground);
            root.style().refine(&self.style);
            // Reserves the pill's room, so nothing around it moves while it opens.
            let room = row().pl(px(9.)).pr(px(13.)).invisible().child(reading());
            let layers = div()
                .cover()
                .child(morph.rest())
                .children(pill)
                .children(panel);
            // Over what comes after it, but only while there is something to cover.
            let layers = match morph.panel {
                Some(_) => deferred(layers).into_any_element(),
                None => layers.into_any_element(),
            };
            // Only read out, not shown.
            let spoken = div()
                .absolute()
                .size(px(1.))
                .overflow_hidden()
                .opacity(0.)
                .child(text(announcement).id("announcement").live());
            root.child(room).child(spoken).child(layers)
        })
    }
}

fn by_keyboard(event: &ClickEvent) -> bool {
    matches!(event, ClickEvent::Keyboard(_))
}

fn row() -> gpui::Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(ROW))
        .type_xs()
        .medium()
}

impl ContextMeter {
    /// What the open panel has besides its header.
    fn contents(
        &self,
        usage: &Usage,
        still: bool,
        color: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Div {
        let theme = *cx.theme();
        let mut entrance = Entrance::new(still, window, cx);
        let format = self.format_tokens.clone();
        let number = AnimatedNumber::new("used", usage.used as f64)
            .duration(if still {
                Duration::ZERO
            } else {
                Duration::from_millis(600)
            })
            .start_on_view(false)
            .format(move |tokens| format(tokens.round().max(0.) as u64))
            .tracking(crate::text::tracking::TIGHT)
            .type_xl()
            .semibold();
        let limit = (self.format_tokens)(self.limit);
        let limit = self.labels.tokens.replace("{limit}", &limit);
        let total = div()
            .flex()
            .items_start()
            .flex_1()
            .min_w_0()
            .gap_1p5()
            .child(number)
            .child(
                div()
                    // Puts it on the baseline of the number.
                    .mt(px(9.))
                    .type_xs()
                    .text_color(theme.muted_foreground)
                    .child(text(limit).id("limit").tabular().nowrap()),
            );
        let compact = self
            .on_compact
            .clone()
            .map(|on_compact| self.compact_button(on_compact, usage.level, color, window, cx));
        let mut children = vec![
            entrance.item(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(total)
                    .children(compact),
            ),
            entrance.item(
                div()
                    .mt_2()
                    .child(bar(&self.segments, &usage.ends, still, window, cx)),
            ),
        ];

        let line = |nth: usize,
                    dot: gpui::Div,
                    name: SharedString,
                    tokens: u64,
                    percent: u32,
                    color: Hsla| {
            let muted = theme.muted_foreground;
            let tokens = (self.format_tokens)(tokens);
            div()
                .id(("line", nth))
                .role(Role::ListItem)
                .aria_label(format!("{name}: {tokens}, {percent}%"))
                .flex()
                .items_center()
                .gap_2()
                .type_xs()
                .text_color(color)
                .child(dot.flex_none().size_2().rounded_full())
                .child(div().flex_1().min_w_0().child(text(name).truncate()))
                .child(
                    div()
                        .flex_none()
                        .text_color(muted)
                        .child(text(tokens).tabular().nowrap()),
                )
                .child(div().text_color(muted).child(parts::percent(percent)))
        };
        for (index, segment) in self.segments.iter().enumerate() {
            let percent = match self.limit {
                0 => 0,
                limit => (segment.tokens as f64 / limit as f64 * 100.).round() as u32,
            };
            let dot = div().bg(shade(index, theme.primary));
            let line = line(
                index,
                dot,
                segment.label.clone(),
                segment.tokens,
                percent,
                theme.foreground,
            );
            let first = index == 0;
            children.push(entrance.item(div().mt(px(if first { 12. } else { 6. })).child(line)));
        }
        let dot = div().border_1().border_color(theme.border);
        let free = line(
            self.segments.len(),
            dot,
            self.labels.free.clone(),
            self.limit.saturating_sub(usage.used),
            100 - usage.percent,
            theme.muted_foreground,
        );
        let top = if self.segments.is_empty() { 12. } else { 6. };
        children.push(entrance.item(div().mt(px(top)).child(free)));

        let warning = match usage.level {
            Level::Normal => None,
            Level::Warning => Some(self.labels.warning.clone()),
            Level::Danger => Some(self.labels.danger.clone()),
        };
        if let Some(warning) = warning {
            children.push(
                entrance.late(
                    div()
                        .mt_3()
                        .flex()
                        .items_start()
                        .gap_1p5()
                        .type_xs()
                        .text_color(color)
                        .child(
                            div()
                                .flex_none()
                                .mt(px(1.))
                                .child(lucide::TRIANGLE_ALERT.size_3p5()),
                        )
                        .child(div().flex_1().min_w_0().child(text(warning).id("warning"))),
                    window,
                    cx,
                ),
            );
        }
        div()
            .flex()
            .flex_col()
            .w_full()
            .px_3()
            .pt_1()
            .pb_3()
            .children(children)
    }

    fn compact_button(
        &self,
        on_compact: OnCompact,
        level: Level,
        color: Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let busy = self.compacting;
        let pointer = pointer("compact-pointer", window, cx);
        let hovered = pointer.hovered && !busy;
        let rest = match level {
            Level::Normal => theme.muted_foreground,
            _ => color,
        };
        let (color, fill) = match hovered {
            true => (theme.foreground, theme.muted),
            false => (rest, alpha(theme.muted, 0.)),
        };
        let color = animated("compact-color", color, Transition::CSS, window, cx);
        let fill = animated("compact-fill", fill, Transition::CSS, window, cx);
        let focus = window
            .use_keyed_state("compact-focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("compact-ring", &focus, window, cx);
        let label = if busy {
            self.labels.compacting.clone()
        } else {
            self.labels.compact.clone()
        };
        let turning = busy && !motion::reduced_motion(cx);
        let icon = if busy {
            let turns = match turning {
                true => motion::elapsed_exact("spin", (), Some(0.), window, cx).fract() as f32,
                false => 0.,
            };
            lucide::LOADER_CIRCLE.size_4().rotate(360. * turns)
        } else {
            lucide::SHRINK.size_4()
        };
        let button = pointer
            .track(div().id("compact"))
            .track_focus(&focus.tab_stop(!busy))
            .role(Role::Button)
            .aria_label(label.clone())
            .aria(move |node| {
                if busy {
                    node.set_busy();
                    node.set_disabled();
                }
            })
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_7()
            .rounded_full()
            .bg(fill)
            .text_color(color)
            .when(ringed, |this| {
                this.child(box_shadow(px(14.), [ring(2., theme.ring)]))
            })
            .when(!busy, |this| {
                this.cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| on_compact(window, cx))
            })
            .child(in_sight(turning, icon));
        Tooltip::new("compact-tip").label(label).child(button)
    }
}

/// How visible the pill and the panel are, or `None` if it isn't there.
type Opacity = Option<f32>;

impl Morph {
    fn opacities(open: bool, progress: Option<f32>) -> [Opacity; 2] {
        match (open, progress) {
            (false, None) => [Some(1.), None],
            (true, None) => [None, Some(1.)],
            (true, Some(progress)) => {
                let (arriving, leaving) = fading(progress);
                [Some(leaving), Some(arriving)]
            }
            (false, Some(progress)) => {
                let (arriving, leaving) = fading(progress);
                [Some(arriving), Some(leaving)]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segments(tokens: &[u64]) -> Vec<ContextSegment> {
        let segment = |tokens| ContextSegment::new("key", "Label", tokens);
        tokens.iter().copied().map(segment).collect()
    }

    #[test]
    fn usage_adds_up_and_stops_at_the_limit() {
        let usage = Usage::new(&segments(&[6_200, 14_800, 122_500]), 200_000, 0.8, 0.95);
        assert_eq!((usage.used, usage.percent), (143_500, 72));
        assert_eq!(usage.level, Level::Normal);
        assert!((usage.ends[1] - 0.105).abs() < 1e-6);
        let over = Usage::new(&segments(&[u64::MAX, 5]), 200_000, 0.8, 0.95);
        assert_eq!((over.percent, over.level), (100, Level::Danger));
        assert_eq!(over.ends, [1., 1.]);
        let none = Usage::new(&segments(&[5]), 0, 0.8, 0.95);
        assert_eq!((none.percent, none.share), (0, 0.));
    }

    #[test]
    fn the_level_goes_by_the_percent_shown() {
        let level = |tokens| Usage::new(&segments(&[tokens]), 1_000, 0.8, 0.95).level;
        assert_eq!(level(794), Level::Normal);
        assert_eq!(level(795), Level::Warning);
        assert_eq!(level(945), Level::Danger);
        for percent in 1..=100 {
            let share = percent as f32 / 100.;
            let usage = Usage::new(&segments(&[percent]), 100, share, 2.);
            assert_eq!(usage.level, Level::Warning, "{percent}");
        }
    }

    #[test]
    fn tokens_are_short() {
        assert_eq!(compact_tokens(143_500), "143.5k");
        assert_eq!(compact_tokens(200_000), "200k");
        assert_eq!(compact_tokens(0), "0");
        assert_eq!(compact_tokens(1_250_000), "1.3m");
    }
}
