//! A draggable timeline of dated events around a focused card.

mod track;

use crate::{
    Transform,
    interaction::{DragEvent, DragPhase, draggable, focus_visible},
    motion::MotionValue,
    prelude::*,
    text::tracking,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{
    CursorStyle, Entity, FocusHandle, Role, ScrollEvent, accesskit::AriaCurrent, linear_color_stop,
    linear_gradient, relative,
};
use jiff::civil::Date;
use std::{collections::HashMap, rc::Rc};
use track::{Drag, Geometry, Track, rubber_band, scale, year_marks};

/// Events ahead per unit of release speed, in events per second, and the most there can be.
const FLICK_MOMENTUM: f32 = 0.3;
const MAX_FLICK_EVENTS: f32 = 4.;
/// How far the pointer moves before a press becomes a drag.
const DRAG_THRESHOLD: f32 = 4.;

/// The veil over cards beside the focused one is this strong.
const SIDE_DIM: f32 = 0.45;
/// The years drift at this fraction of the track's speed, as if far behind the cards.
const YEAR_PARALLAX: f32 = 0.5;
/// The gap above the years, as a fraction of their font size.
const YEAR_INSET: f32 = 0.33;
/// Each gap between cards holds this many ticks over this much of it. Heights are fractions of
/// the card's width.
const GAP_TICKS: usize = 5;
const GAP_TICK_SPAN: f32 = 0.7;
const TICK_SHORT: f32 = 0.13;
const TICK_TALL: f32 = 0.2;
/// How far along half a card's width its cables end.
const CABLE_REACH: f32 = 0.8;
/// Cables are full strength up to this many events from the middle, and gone at the next.
const CABLE_HOLD: f32 = 1.;
const CABLE_FADE: f32 = 1.6;
/// How much of the stage fades out at each end.
const EDGE: f32 = 0.06;

/// One card of a [`Timeline`].
pub struct TimelineEvent {
    id: SharedString,
    date: Date,
    title: SharedString,
    media: Option<AnyElement>,
    meta: Vec<AnyElement>,
}

impl TimelineEvent {
    /// `id` is the event's value and must be unique.
    pub fn new(
        id: impl Into<SharedString>,
        date: impl Into<Date>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            date: date.into(),
            title: title.into(),
            media: None,
            meta: Vec::new(),
        }
    }

    /// The picture in the card. The card itself is the button, so this can't take input.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// Adds to the line under the picture: a number, a tag, a count of reactions.
    pub fn meta(mut self, meta: impl IntoElement) -> Self {
        self.meta.push(meta.into_any_element());
        self
    }
}

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type Format = Box<dyn Fn(Date) -> SharedString>;

/// Events along a track, with one in focus in the middle.
///
/// Drag or flick it, scroll sideways, click a card, or use the arrow keys, Home and End.
///
/// ```
/// # use beui::{timeline::{Timeline, TimelineEvent}, prelude::*};
/// use jiff::civil::date;
///
/// Timeline::new("history")
///     .event(TimelineEvent::new("beta", date(2025, 6, 12), "Private beta opens"))
///     .event(
///         TimelineEvent::new("launch", date(2026, 1, 9), "Launch")
///             .media(div().size_full().bg(rgb(0x3b82f6)))
///             .meta(text("1,204 likes")),
///     )
///     .default_value("launch")
///     .on_change(|id, _, _| println!("{id}"));
/// ```
#[derive(IntoElement)]
pub struct Timeline {
    id: ElementId,
    events: Vec<TimelineEvent>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    on_change: Option<OnChange>,
    item_width: f32,
    height: f32,
    years: bool,
    ruler: bool,
    cables: bool,
    format_date: Format,
    format_year: Format,
    aria_label: SharedString,
    hint: SharedString,
    style: StyleRefinement,
}

impl Timeline {
    /// A timeline without events. `id` is unique among its siblings, as the event in focus is kept
    /// under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            events: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            item_width: 340.,
            height: 600.,
            years: true,
            ruler: true,
            cables: true,
            format_date: Box::new(short_date),
            format_year: Box::new(short_year),
            aria_label: "Timeline".into(),
            hint: "Use the left and right arrow keys to move between events.".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds an event to the right of the ones before it. They aren't sorted, so add the earliest
    /// first.
    pub fn event(mut self, event: TimelineEvent) -> Self {
        self.events.push(event);
        self
    }

    /// Adds events to the right of the ones before them. They aren't sorted, so give the earliest
    /// first.
    pub fn events(mut self, events: impl IntoIterator<Item = TimelineEvent>) -> Self {
        self.events.extend(events);
        self
    }

    /// The event in focus, for keeping it yourself. Pair it with [`on_change`](Self::on_change).
    pub fn value(mut self, id: impl Into<SharedString>) -> Self {
        self.value = Some(id.into());
        self
    }

    /// The event in focus at first, instead of the first one.
    pub fn default_value(mut self, id: impl Into<SharedString>) -> Self {
        self.default_value = Some(id.into());
        self
    }

    /// Called when another event comes into focus, also in the middle of a drag.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The width of the card in focus, 340 by default. It shrinks to fit a narrow timeline.
    pub fn item_width(mut self, width: impl Into<Pixels>) -> Self {
        self.item_width = f32::from(width.into());
        self
    }

    /// How high the timeline is, 600px by default. The years behind the cards grow with it.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = f32::from(height.into());
        self
    }

    /// Large years behind the cards. On by default.
    pub fn years(mut self, years: bool) -> Self {
        self.years = years;
        self
    }

    /// Ticks between the cards. On by default.
    pub fn ruler(mut self, ruler: bool) -> Self {
        self.ruler = ruler;
        self
    }

    /// Lines from the top and bottom to the cards in the middle. On by default.
    pub fn cables(mut self, cables: bool) -> Self {
        self.cables = cables;
        self
    }

    /// Writes the date on a card, and for screen readers. "Mar 4 ’24" by default.
    pub fn format_date(mut self, format: impl Fn(Date) -> SharedString + 'static) -> Self {
        self.format_date = Box::new(format);
        self
    }

    /// Writes a year behind the cards. "’24" by default.
    pub fn format_year(mut self, format: impl Fn(Date) -> SharedString + 'static) -> Self {
        self.format_year = Box::new(format);
        self
    }

    /// Names the timeline for assistive technology. "Timeline" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Tells assistive technology how to use it, "Use the left and right arrow keys to move between
    /// events." by default.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = hint.into();
        self
    }
}

impl Styled for Timeline {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn short_year(date: Date) -> SharedString {
    format!("’{:02}", date.year().rem_euclid(100)).into()
}

fn short_date(date: Date) -> SharedString {
    format!("{} {}", date.strftime("%b %-d"), short_year(date)).into()
}

/// What the listeners share.
#[derive(Clone)]
struct Controls {
    track: Entity<Track>,
    ids: Rc<[SharedString]>,
    on_change: Option<OnChange>,
    step: f32,
    reduced: bool,
}

impl Controls {
    fn last(&self) -> usize {
        self.ids.len().saturating_sub(1)
    }

    fn nearest(&self, at: f32) -> usize {
        (at.round().max(0.) as usize).min(self.last())
    }

    fn handle(&self, index: usize, cx: &mut App) -> FocusHandle {
        self.track.update(cx, |track, cx| {
            let handle = track.handles.entry(self.ids[index].clone());
            handle.or_insert_with(|| cx.focus_handle()).clone()
        })
    }

    fn commit(&self, index: usize, window: &mut Window, cx: &mut App) {
        let Some(id) = self.ids.get(index) else {
            return;
        };
        let changed = self.track.update(cx, |track, cx| {
            cx.notify();
            let changed = track.active != index;
            if changed {
                track.active = index;
                track.value = Some(id.clone());
            }
            changed
        });
        if let Some(on_change) = self.on_change.as_ref().filter(|_| changed) {
            on_change(id, window, cx);
        }
    }

    /// Goes to an event, at the speed the track has unless another is given.
    fn glide(&self, to: usize, velocity: Option<f32>, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        self.track.update(cx, |track, _| {
            track.glide(to, velocity, self.reduced, now);
        });
        self.commit(to, window, cx);
    }

    fn drag(&self, event: &DragEvent, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let x = f32::from(event.position.x);
        let last = self.last() as f32;
        match event.phase {
            DragPhase::Start => self.track.update(cx, |track, cx| {
                track.scroll.stop();
                track.wheel = None;
                track.dragged = false;
                track.drag = Some(Drag {
                    from: track.scroll.get(),
                    last: (x, now),
                    before: (x, now),
                });
                cx.notify();
            }),
            DragPhase::Move => {
                let offset = f32::from(event.offset.x);
                let at = self.track.update(cx, |track, _| {
                    if !track.dragged && offset.abs() < DRAG_THRESHOLD {
                        return None;
                    }
                    track.dragged = true;
                    let drag = track.drag.as_mut()?;
                    drag.before = std::mem::replace(&mut drag.last, (x, now));
                    let at = rubber_band(drag.from - offset / self.step, last);
                    track.scroll.set(at, now);
                    Some(at)
                });
                if let Some(at) = at {
                    self.commit(self.nearest(at), window, cx);
                }
            }
            DragPhase::End => {
                let release = self.track.update(cx, |track, cx| {
                    cx.notify();
                    let drag = track.drag.take().filter(|_| track.dragged)?;
                    let elapsed = (drag.last.1 - drag.before.1) as f32;
                    let speed = if elapsed > 0. {
                        (drag.before.0 - drag.last.0) / elapsed / self.step
                    } else {
                        0.
                    };
                    Some((track.scroll.get(), speed))
                });
                if let Some((at, speed)) = release {
                    let ahead = (speed * FLICK_MOMENTUM).clamp(-MAX_FLICK_EVENTS, MAX_FLICK_EVENTS);
                    self.glide(self.nearest(at + ahead), Some(speed), window, cx);
                }
            }
        }
    }

    /// Sideways wheels and swipes move the track. The others are left to the page.
    fn wheel(&self, event: &ScrollEvent, window: &mut Window, cx: &mut App) {
        let delta = event.delta.pixel_delta(window.line_height());
        if delta.x.abs() <= delta.y.abs() {
            return;
        }
        cx.stop_propagation();
        let now = motion::now(cx);
        let last = self.last() as f32;
        let at = self.track.update(cx, |track, _| {
            let at = track.scroll.get() - f32::from(delta.x) / self.step;
            let at = at.clamp(-0.3, last + 0.3);
            track.scroll.set(at, now);
            track.wheel = Some(now);
            at
        });
        self.commit(self.nearest(at), window, cx);
    }
}

/// Something `width` wide at a position between pixels, which layout would round.
fn at_x(x: f32, width: f32) -> (gpui::Div, Transform) {
    let left = x - width / 2.;
    let whole = left.round();
    let element = div().absolute().left(px(whole)).w(px(width));
    (element, Transform::new().translate(left - whole, 0.))
}

/// A line of `ink` that fades at both ends, for masks and the line in the middle.
fn fading(ink: Hsla, vertical: bool) -> gpui::Div {
    let end = |angle: f32| {
        let end = div().flex_none().bg(linear_gradient(
            angle,
            linear_color_stop(ink.opacity(0.), 0.),
            linear_color_stop(ink, 1.),
        ));
        if vertical {
            end.w_full().h(relative(EDGE))
        } else {
            end.h_full().w(relative(EDGE))
        }
    };
    let (first, last) = if vertical { (180., 0.) } else { (90., 270.) };
    div()
        .flex()
        .size_full()
        .when(vertical, |this| this.flex_col())
        .child(end(first))
        .child(div().flex_1().bg(ink))
        .child(end(last))
}

impl RenderOnce for Timeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id, window, |window| self.render_in_scope(window, cx))
    }
}

impl Timeline {
    fn render_in_scope(mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let reduced = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let ids: Rc<[SharedString]> = self.events.iter().map(|event| event.id.clone()).collect();
        let index_of = |id: Option<&SharedString>| {
            let at = id.and_then(|id| ids.iter().position(|other| other == id));
            at.unwrap_or(0)
        };
        let first = self.default_value.clone();
        let track = window.use_keyed_state("track", cx, |_, _| {
            let active = index_of(self.value.as_ref().or(first.as_ref()));
            Track {
                value: first,
                scroll: MotionValue::new(active as f32, now),
                active,
                drag: None,
                dragged: false,
                wheel: None,
                handles: HashMap::new(),
            }
        });
        let bounds = bounds_tracker("stage", window, cx);

        let active = index_of(self.value.as_ref().or(track.read(cx).value.as_ref()));
        let (scroll, moving) = track.update(cx, |track, _| {
            if track.handles.len() > ids.len() + 50 {
                track.handles.retain(|id, _| ids.contains(id));
            }
            track.step(active, ids.len(), reduced, now)
        });
        if moving {
            window.request_animation_frame();
        }
        let pressed = track.read(cx).drag.is_some();

        let mut stage = div()
            .id("stage")
            .relative()
            .w_full()
            .h(px(self.height))
            .overflow_hidden()
            .cursor(if pressed {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .role(Role::Region)
            .aria_label(self.aria_label.clone())
            .aria_description(self.hint.clone())
            .child(bounds.probe());
        stage.style().refine(&self.style);

        // Nothing can be placed before the width is known, one frame in.
        if let Some(bounds) = bounds.get(cx) {
            let width = f32::from(bounds.size.width);
            let geometry = Geometry::new(width, self.item_width);
            let controls = Controls {
                track,
                ids,
                on_change: self.on_change.clone(),
                step: geometry.step,
                reduced,
            };
            if self.years {
                stage = stage.children(self.draw_years(scroll, geometry, theme.foreground));
            }
            if self.cables {
                stage = stage.child(cables(
                    scroll,
                    self.events.len(),
                    geometry,
                    self.height,
                    theme.foreground,
                ));
            }
            stage = stage.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(geometry.middle - 0.5))
                    .w(px(1.))
                    .child(fading(alpha(theme.foreground, 0.8), true)),
            );
            if self.ruler {
                let gaps = 0..self.events.len().saturating_sub(1);
                stage = stage.children(
                    gaps.filter_map(|at| ticks(at as f32 - scroll, &geometry, theme.foreground)),
                );
            }
            stage = stage.children(self.cards(active, scroll, geometry, &controls, window, cx));
            let wheel = controls.clone();
            stage = stage.on_scroll(move |event, window, cx| wheel.wheel(event, window, cx));
            stage = draggable("drag", stage, window, cx, move |event, window, cx| {
                controls.drag(event, window, cx)
            });
        }
        effect(stage)
            .mask(fading(gpui::black(), false))
            .into_any_element()
    }

    fn draw_years(&self, scroll: f32, geometry: Geometry, ink: Hsla) -> Vec<AnyElement> {
        let size = self.height * 0.2;
        let marks = year_marks(self.events.iter().map(|event| event.date));
        let mark = |(date, at): (Date, f32)| {
            let x = geometry.middle + (at - scroll) * geometry.step * YEAR_PARALLAX;
            // Wide enough for any label, which is centered in it.
            let room = size * 6.;
            if x + room / 2. < 0. || x - room / 2. > geometry.middle * 2. {
                return None;
            }
            let (place, shift) = at_x(x, room);
            let label = text((self.format_year)(date))
                .tracking(tracking::TIGHTER)
                .tabular()
                .nowrap();
            let label = div()
                .flex()
                .justify_center()
                .medium()
                .type_px(size, size)
                .text_color(alpha(ink, 0.06))
                .child(label);
            let label = effect(label).transform(shift);
            Some(
                place
                    .top(px(size * YEAR_INSET))
                    .child(label)
                    .into_any_element(),
            )
        };
        marks.into_iter().filter_map(mark).collect()
    }

    /// Nearer the middle paints on top, so that a card arriving there slides over the one that
    /// leaves.
    fn cards(
        &mut self,
        active: usize,
        scroll: f32,
        geometry: Geometry,
        controls: &Controls,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mut cards: Vec<(i32, AnyElement)> = std::mem::take(&mut self.events)
            .into_iter()
            .enumerate()
            // The active card is there for the keyboard, also out of sight.
            .filter(|(index, _)| *index == active || geometry.shows(*index as f32 - scroll))
            .map(|(index, event)| {
                let offset = index as f32 - scroll;
                let depth = (offset.abs() * 10.).round() as i32;
                let date = (self.format_date)(event.date);
                let card = Card {
                    index,
                    offset,
                    date,
                    event,
                    active: index == active,
                };
                let card = card.draw(geometry, controls, window, cx);
                (depth, card)
            })
            .collect();
        cards.sort_by_key(|(depth, _)| -depth);
        cards.into_iter().map(|(_, card)| card).collect()
    }
}

struct Card {
    index: usize,
    offset: f32,
    date: SharedString,
    event: TimelineEvent,
    active: bool,
}

impl Card {
    fn draw(
        self,
        geometry: Geometry,
        controls: &Controls,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let index = self.index;
        let scale = scale(self.offset);
        let x = geometry.x(self.offset);
        let id = self.event.id.clone();
        let focus = controls.handle(index, cx);
        let ring_shown = focus_visible((ElementId::from(id.clone()), "ring"), &focus, window, cx);
        let label = format!("{} {}", self.date, self.event.title);

        let (click, keys) = (controls.clone(), controls.clone());
        // The transform that shrinks a card doesn't move what takes its clicks, so this has the
        // shown size itself. Cards shrink towards the middle of their lower edge.
        let button = div()
            .id(id)
            .absolute()
            .left(relative((1. - scale) / 2.))
            .right(relative((1. - scale) / 2.))
            .top(relative(1. - scale))
            .bottom_0()
            .cursor(if controls.track.read(cx).dragged_now() {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::PointingHand
            })
            .role(Role::Button)
            .aria_label(label)
            .when(self.active, |this| {
                this.aria(|node| node.set_aria_current(AriaCurrent::Step))
            })
            .track_focus(&focus.tab_stop(self.active))
            .on_click(move |event, window, cx| {
                let by_pointer = !matches!(event, gpui::ClickEvent::Keyboard(_));
                if !(by_pointer && click.track.read(cx).dragged) {
                    click.glide(index, None, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                let to = match event.keystroke.key.as_str() {
                    "right" => (index + 1).min(keys.last()),
                    "left" => index.saturating_sub(1),
                    "home" => 0,
                    "end" => keys.last(),
                    _ => return,
                };
                cx.stop_propagation();
                keys.glide(to, None, window, cx);
                keys.handle(to, cx).focus(window, cx);
            });

        // An effect only sees what is painted inside the window, before it transforms it. So the
        // face is painted inside the stage at its full size, and moved from there.
        let left = x - geometry.card / 2.;
        let room = (geometry.middle * 2. - geometry.card).max(0.);
        let painted = left.clamp(0., room).round();
        let veil = SIDE_DIM * self.offset.abs().min(1.);
        let place = div()
            .absolute()
            .top_0()
            .left(px(left))
            .w(px(geometry.card))
            .h_full()
            .flex()
            .items_center();
        if !geometry.shows(self.offset) {
            return place
                .child(div().relative().w_full().h(px(1.)).child(button))
                .into_any_element();
        }
        let face = div()
            .relative()
            .w_full()
            .rounded(px(24.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .when(ring_shown, |this| {
                this.child(box_shadow(px(24.), [ring(2., theme.foreground)]).border(1.))
            })
            .child(
                div()
                    .px_3p5()
                    .pt_3()
                    .pb_2()
                    .child(
                        div()
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(text(self.date).tabular()),
                    )
                    .child(
                        div()
                            .type_base()
                            .medium()
                            .font_family(crate::font::DISPLAY)
                            .text_color(theme.foreground)
                            .child(text(self.event.title).tracking(tracking::TIGHT).truncate()),
                    ),
            )
            .child(
                div().px_2().child(
                    div()
                        .relative()
                        .w_full()
                        // `aspect-[16/10]` of the card's width less borders and padding.
                        .h(px((geometry.card - 18.) / 1.6))
                        .rounded(px(16.))
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.background)
                        .children(self.event.media.map(|media| {
                            div().cover().child(
                                effect(div().size_full().child(media))
                                    .rounded(px(15.))
                                    .clip(),
                            )
                        })),
                ),
            )
            .child(if self.event.meta.is_empty() {
                div().h_2()
            } else {
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .px_3p5()
                    .py_2p5()
                    .type_sm()
                    .text_color(theme.muted_foreground)
                    .children(self.event.meta)
            })
            .when(veil > 0., |this| {
                this.child(
                    div()
                        .cover()
                        .rounded(px(23.))
                        .bg(alpha(theme.background, veil)),
                )
            });
        place
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(
                        div().relative().left(px(painted - left)).child(
                            effect(face).origin(0.5, 1.).transform(
                                Transform::new().translate(left - painted, 0.).scale(scale),
                            ),
                        ),
                    )
                    .child(button),
            )
            .into_any_element()
    }
}

/// Lines from the middle of the top and bottom to each card's near corners. They end behind the
/// card, so they seem to meet its edge wherever that is.
fn cables(
    scroll: f32,
    count: usize,
    geometry: Geometry,
    height: f32,
    ink: Hsla,
) -> impl IntoElement {
    let lines = drawing(move |bounds, window, _| {
        for index in 0..count {
            let offset = index as f32 - scroll;
            let strength = (CABLE_FADE - offset.abs()) / (CABLE_FADE - CABLE_HOLD);
            if strength <= 0. {
                continue;
            }
            let reach = geometry.half_width(offset) * CABLE_REACH;
            let x = geometry.x(offset);
            for (from, to) in [
                (0., x - reach),
                (0., x + reach),
                (height, x - reach),
                (height, x + reach),
            ] {
                SvgPath::builder()
                    .move_to(geometry.middle, from)
                    .line_to(to, height / 2.)
                    .build()
                    .stroke(
                        Stroke::new(1.),
                        Placement::at(bounds.origin, 1.),
                        alpha(ink, 0.14 * strength.min(1.)),
                        window,
                    );
            }
        }
    });
    div()
        .cover()
        .child(effect(lines.size_full()).mask(fading(gpui::black(), true)))
}

/// The ticks in the gap after the card at `offset`, or `None` where they can't be seen.
fn ticks(offset: f32, geometry: &Geometry, ink: Hsla) -> Option<impl IntoElement> {
    let right = geometry.x(offset) + geometry.half_width(offset);
    let left = geometry.x(offset + 1.) - geometry.half_width(offset + 1.);
    let x = (right + left) / 2.;
    if x + geometry.gap < 0. || x - geometry.gap > geometry.middle * 2. {
        return None;
    }
    let spacing = geometry.gap * GAP_TICK_SPAN / (GAP_TICKS - 1) as f32;
    let middle = GAP_TICKS / 2;
    let card = geometry.card;
    let (place, shift) = at_x(x, spacing * (GAP_TICKS - 1) as f32 + 1.);
    Some(
        place.top_0().h_full().child(
            effect(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .children((0..GAP_TICKS).map(move |tick| {
                        let (height, strength) = if tick == middle {
                            (TICK_TALL, 0.45)
                        } else {
                            (TICK_SHORT, 0.25)
                        };
                        div()
                            .flex_none()
                            .w(px(1.))
                            .h(px(card * height))
                            .rounded_full()
                            .bg(alpha(ink, strength))
                    })),
            )
            .transform(shift),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
    use jiff::civil::date;
    use std::time::Duration;

    struct Stage {
        events: usize,
        value: Option<&'static str>,
        heard: Vec<SharedString>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let stage = cx.weak_entity();
            let event = |at: usize| TimelineEvent::new(at.to_string(), date(2026, 1, 1), "Event");
            let mut timeline = Timeline::new("timeline")
                .events((0..self.events).map(event))
                .on_change(move |id, _, cx| {
                    let push = stage.update(cx, |stage, _| stage.heard.push(id.clone()));
                    push.unwrap();
                });
            timeline.value = self.value.map(Into::into);
            div().size_full().child(timeline)
        }
    }

    fn open<'a>(
        value: Option<&'static str>,
        cx: &'a mut TestAppContext,
    ) -> (Entity<Stage>, &'a mut VisualTestContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            events: 1000,
            value,
            heard: Vec::new(),
        });
        cx.simulate_resize(size(px(1000.), px(600.)));
        frames(cx, 3);
        (stage, cx)
    }

    fn drag(cx: &mut VisualTestContext, xs: &[f32]) {
        let at = |x: f32| point(px(x), px(20.));
        let left = MouseButton::Left;
        cx.simulate_mouse_down(at(xs[0]), left, Modifiers::default());
        for x in &xs[1..] {
            frames(cx, 1);
            cx.simulate_mouse_move(at(*x), left, Modifiers::default());
        }
    }

    fn heard(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> Vec<SharedString> {
        stage.update(cx, |stage, _| std::mem::take(&mut stage.heard))
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    #[gpui::test]
    fn it_survives_losing_its_events_in_a_drag(cx: &mut TestAppContext) {
        let (stage, cx) = open(None, cx);
        drag(cx, &[900., 500., 0., -200.]);
        assert_eq!(heard(&stage, cx).last().unwrap(), "3");
        for events in [0, 1, 2] {
            stage.update(cx, |stage, cx| {
                stage.events = events;
                cx.notify();
            });
            frames(cx, 1);
            let to = point(px(-900.), px(20.));
            cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        }
        let to = point(px(-900.), px(20.));
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        frames(cx, 200);
        assert_eq!(frames(cx, 10), 0, "it rests");
        heard(&stage, cx);
        cx.update(|window, cx| window.focus_next(cx));
        cx.simulate_keystrokes("left left");
        assert_eq!(heard(&stage, cx), ["0"]);
    }

    #[gpui::test]
    fn an_app_that_keeps_its_value_gets_the_track_back(cx: &mut TestAppContext) {
        let (stage, cx) = open(Some("4"), cx);
        for _ in 0..2 {
            // The card of the next event, and it is there again afterwards.
            cx.simulate_click(point(px(850.), px(300.)), Modifiers::default());
            frames(cx, 300);
            assert_eq!(frames(cx, 10), 0, "it rests");
            assert_eq!(heard(&stage, cx), ["5"]);
        }
    }

    #[test]
    fn dates_are_written_as_in_beui() {
        assert_eq!(short_date(date(2024, 3, 4)), "Mar 4 ’24");
        assert_eq!(short_year(date(2005, 1, 1)), "’05");
    }
}
