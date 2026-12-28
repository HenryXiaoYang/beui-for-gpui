//! A carousel whose items line the wall of a cylinder.

use crate::{
    Transform,
    in_sight::in_sight,
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
    shadow::{box_shadow, ring},
};
use gpui::{CursorStyle, FocusHandle, Role};
use std::rc::Rc;

/// Which side of the cylinder the items are on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CylinderCarouselVariant {
    /// The inside: the center item is the smallest and lowest, and they grow toward the edges.
    #[default]
    Concave,
    /// The outside: the center item is the biggest and highest, and they shrink toward the edges.
    Convex,
}

type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A looping row of items that roll along the wall of a cylinder. Drag, scroll or press the left
/// and right arrow keys to roll it; a flick keeps rolling and settles on an item.
///
/// Each child is one item and is given a square box to fill.
///
/// ```
/// # use beui::{cylinder_carousel::CylinderCarousel, prelude::*};
/// CylinderCarousel::new("planets")
///     .item_size(160.)
///     .on_change(|index, _, _| println!("item {index} is in the center"))
///     .child(div().size_full().rounded_full().bg(rgb(0xe11d48)))
///     .child(div().size_full().rounded_full().bg(rgb(0x2563eb)));
/// ```
#[derive(IntoElement)]
pub struct CylinderCarousel {
    id: ElementId,
    items: Vec<AnyElement>,
    item_size: f32,
    visible_items: usize,
    variant: CylinderCarouselVariant,
    min_scale: f32,
    drag_speed: f32,
    arc: Option<f32>,
    snap: bool,
    auto_rotate: bool,
    auto_rotate_speed: f32,
    default_value: usize,
    height: Option<f32>,
    role_description: SharedString,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl CylinderCarousel {
    /// A carousel without items; each child becomes one. The place it has rolled to is kept under
    /// `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            item_size: 200.,
            visible_items: 5,
            variant: CylinderCarouselVariant::default(),
            min_scale: 0.55,
            drag_speed: 1.5,
            arc: None,
            snap: true,
            auto_rotate: false,
            auto_rotate_speed: 0.4,
            default_value: 0,
            height: None,
            role_description: "carousel".into(),
            aria_label: None,
            focus: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The side of an item's box in pixels at full size, which it has at the carousel's edge. 200
    /// by default. Items get smaller than this where the carousel is too narrow for them.
    pub fn item_size(mut self, size: impl Into<Pixels>) -> Self {
        self.item_size = f32::from(size.into());
        self
    }

    /// How many items fit in the width. 5 by default.
    pub fn visible_items(mut self, count: usize) -> Self {
        self.visible_items = count.max(1);
        self
    }

    /// Which side of the cylinder the items are on, [`CylinderCarouselVariant::Concave`] by
    /// default.
    pub fn variant(mut self, variant: CylinderCarouselVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Scale of the smallest item; the biggest has 1. 0.55 by default.
    pub fn min_scale(mut self, scale: f32) -> Self {
        self.min_scale = scale;
        self
    }

    /// Items rolled per item width dragged. 1.5 by default: the wall outruns the pointer, which
    /// makes it feel light.
    pub fn drag_speed(mut self, speed: f32) -> Self {
        self.drag_speed = speed;
        self
    }

    /// How many pixels the row curves up or down between the center and the edges; 0 is a flat
    /// line. 35% of the item size by default.
    pub fn arc(mut self, depth: impl Into<Pixels>) -> Self {
        self.arc = Some(f32::from(depth.into()));
        self
    }

    /// Whether it settles on an item. It does by default.
    pub fn snap(mut self, snap: bool) -> Self {
        self.snap = snap;
        self
    }

    /// Rolls on its own until interacted with, and pauses under the pointer. Out of sight it isn't
    /// drawn, and [`on_change`](Self::on_change) waits until it is back.
    pub fn auto_rotate(mut self, auto_rotate: bool) -> Self {
        self.auto_rotate = auto_rotate;
        self
    }

    /// Items per second for [`auto_rotate`](Self::auto_rotate). 0.4 by default.
    pub fn auto_rotate_speed(mut self, speed: f32) -> Self {
        self.auto_rotate_speed = speed;
        self
    }

    /// The item in the center at first.
    pub fn default_value(mut self, index: usize) -> Self {
        self.default_value = index;
        self
    }

    /// Called with an item's index when it reaches the center.
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Height in pixels. That of an item by default.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(f32::from(height.into()));
        self
    }

    /// What assistive technology calls this kind of thing. "carousel" by default.
    pub fn role_description(mut self, description: impl Into<SharedString>) -> Self {
        self.role_description = description.into();
        self
    }

    /// Names the carousel for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Uses your focus handle instead of one of its own, to focus the carousel from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl ParentElement for CylinderCarousel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(elements);
    }
}

impl Styled for CylinderCarousel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How far a flick keeps rolling: items per item per second.
const FLICK_MOMENTUM: f64 = 0.45;
const MAX_FLICK_ITEMS: f64 = 6.;
/// The wall angle at the edge of the carousel.
const THETA_EDGE: f32 = 72. / 180. * std::f32::consts::PI;
/// The wall angle past which items don't move any further out.
const THETA_CLAMP: f32 = 95. / 180. * std::f32::consts::PI;
/// How long after the last scroll event the roll settles.
const WHEEL_SETTLE: f64 = 0.14;

/// Where items are, for a width.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wall {
    convex: bool,
    half_width: f32,
    /// How many items from the center the edge is.
    edge_offset: f32,
    min_scale: f32,
    /// Side of an item's box.
    size: f32,
    /// Width of one item's slot.
    gap: f32,
    arc: f32,
}

impl Wall {
    fn new(carousel: &CylinderCarousel, width: f32) -> Self {
        let mut wall = Self {
            convex: carousel.variant == CylinderCarouselVariant::Convex,
            half_width: width / 2.,
            edge_offset: (carousel.visible_items + 1) as f32 / 2.,
            min_scale: carousel.min_scale,
            size: carousel.item_size,
            gap: width / (carousel.visible_items + 1) as f32,
            arc: 0.,
        };
        // The rest of the width is air between the items, and the half visible one on each edge.
        let middle = (carousel.visible_items - 1) as f32 / 2.;
        let scales: f32 = (0..carousel.visible_items)
            .map(|i| wall.scale(i as f32 - middle))
            .sum();
        wall.size = wall.size.min(width * 0.65 / scales);
        wall.arc = carousel.arc.unwrap_or(wall.size * 0.35);
        wall
    }

    /// Of an item `offset` items from the center. Linear, because by perspective alone the middle
    /// three would look equal.
    fn scale(&self, offset: f32) -> f32 {
        let t = (offset.abs() / self.edge_offset).min(THETA_CLAMP / THETA_EDGE);
        if self.convex {
            1. - (1. - self.min_scale) * t
        } else {
            self.min_scale + (1. - self.min_scale) * t
        }
    }

    /// The item's center from the middle of the carousel.
    fn position(&self, offset: f32) -> (f32, f32) {
        let x = if self.convex {
            // The perspective of the inside would push the big center items into each other.
            offset * self.gap
        } else {
            let angle = (offset * THETA_EDGE / self.edge_offset).clamp(-THETA_CLAMP, THETA_CLAMP);
            // The camera's distance follows from the smallest scale. The upper limit is for a
            // smallest scale of 1.
            let k = (self.min_scale - THETA_EDGE.cos()) / (1. - self.min_scale);
            let k = k.clamp(0.2, 1e3);
            let projection = self.half_width * (THETA_EDGE.cos() + k) / THETA_EDGE.sin();
            projection * angle.sin() / (angle.cos() + k)
        };
        let t = x / self.half_width;
        let valley = self.arc * (0.5 - t * t);
        (x, if self.convex { -valley } else { valley })
    }
}

/// How many items `index` is from the center, the short way round.
fn wrapped_offset(index: usize, scroll: f64, count: usize) -> f32 {
    let offset = index as f64 - scroll;
    let count = count as f64;
    (offset - (offset / count + 0.5).floor() * count) as f32
}

fn centered(scroll: f64, count: usize) -> usize {
    ((scroll + 0.5).floor() as i64).rem_euclid(count as i64) as usize
}

const GLIDE: Transition = Transition::spring(40., 20., 3.);

/// A soft spring to `to`, set off with the speed of what it takes over from. Not a
/// [`motion::MotionValue`]: a carousel that rolls on its own for days outgrows an `f32`.
#[derive(Clone, Copy, Debug)]
struct Glide {
    from: f64,
    to: f64,
    velocity: f64,
    since: f64,
}

impl Glide {
    /// The place at `now`, or `None` once it has arrived.
    fn at(&self, now: f64) -> Option<f64> {
        let left = (self.from - self.to) as f32;
        let t = (now - self.since).max(0.) as f32;
        let (left, speed) = motion::spring_at(GLIDE, left, self.velocity as f32, t);
        (left.abs() > 0.001 || speed.abs() > 0.005).then_some(self.to + f64::from(left))
    }
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    start_x: f32,
    start_scroll: f64,
    /// The last two places and times of the pointer, for its speed as it lets go.
    last: (f32, f64),
    before: (f32, f64),
}

/// The state of a carousel. `scroll` is the place in the center in items, and times are seconds.
#[derive(Debug)]
struct Roll {
    scroll: f64,
    updated: f64,
    /// The place and time before `updated`.
    previous: Option<(f64, f64)>,
    /// With whether it still moves. It stays after that, which ends rolling on its own.
    glide: Option<(Glide, bool)>,
    drag: Option<Drag>,
    settle_at: Option<f64>,
    hovered: bool,
    /// When it last rolled on its own, if it did so in the last frame.
    rotated: Option<f64>,
    index: usize,
}

impl Roll {
    fn new(index: usize, now: f64) -> Self {
        Self {
            scroll: index as f64,
            updated: now,
            previous: None,
            glide: None,
            drag: None,
            settle_at: None,
            hovered: false,
            rotated: None,
            index,
        }
    }

    fn set(&mut self, scroll: f64, now: f64) {
        if now != self.updated {
            self.previous = Some((self.scroll, self.updated));
        }
        self.scroll = scroll;
        self.updated = now;
    }

    /// Items per second. Nothing after 30ms without a change, as for `motion`'s values.
    fn velocity(&self, now: f64) -> f64 {
        match self.previous {
            Some((scroll, at)) if now - self.updated <= 0.03 && self.updated > at => {
                (self.scroll - scroll) / (self.updated - at).min(0.03)
            }
            _ => 0.,
        }
    }

    fn glide_to(&mut self, to: f64, velocity: f64, now: f64, reduced: bool) {
        self.glide = None;
        if reduced {
            self.set(to, now);
        } else {
            let glide = Glide {
                from: self.scroll,
                to,
                velocity,
                since: now,
            };
            self.glide = Some((glide, true));
        }
    }

    fn settle(&mut self, velocity: f64, now: f64, snap: bool, reduced: bool) {
        let flick = (velocity * FLICK_MOMENTUM).clamp(-MAX_FLICK_ITEMS, MAX_FLICK_ITEMS);
        let to = self.scroll + flick;
        let to = if snap { (to + 0.5).floor() } else { to };
        self.glide_to(to, velocity, now, reduced);
    }

    fn press(&mut self, x: f32, now: f64) {
        self.glide = None;
        self.settle_at = None;
        self.drag = Some(Drag {
            start_x: x,
            start_scroll: self.scroll,
            last: (x, now),
            before: (x, now),
        });
    }

    /// `per_pixel` is how many items a pixel of dragging rolls.
    fn drag_to(&mut self, x: f32, per_pixel: f32, now: f64) {
        let Some(drag) = &mut self.drag else { return };
        drag.before = drag.last;
        drag.last = (x, now);
        let scroll = drag.start_scroll - f64::from((x - drag.start_x) * per_pixel);
        self.set(scroll, now);
    }

    fn release(&mut self, per_pixel: f32, now: f64, snap: bool, reduced: bool) {
        let Some(drag) = self.drag.take() else { return };
        let seconds = drag.last.1 - drag.before.1;
        let velocity = if seconds > 0. {
            -f64::from((drag.last.0 - drag.before.0) * per_pixel) / seconds
        } else {
            0.
        };
        self.settle(velocity, now, snap, reduced);
    }

    fn wheel(&mut self, items: f32, now: f64) {
        self.glide = None;
        self.set(self.scroll + f64::from(items), now);
        self.settle_at = Some(now + WHEEL_SETTLE);
    }

    fn step(&mut self, direction: f64, now: f64, reduced: bool) {
        let to = (self.scroll + 0.5).floor() + direction;
        self.glide_to(to, self.velocity(now), now, reduced);
    }

    /// Moves on to `now`, and returns whether there is more to come. `rotate` is the speed of
    /// rolling on its own.
    fn advance(&mut self, now: f64, rotate: Option<f64>, snap: bool, reduced: bool) -> bool {
        if let Some(at) = self.settle_at.filter(|at| *at <= now) {
            self.settle_at = None;
            self.settle(self.velocity(at), at, snap, reduced);
        }
        if let Some((glide, true)) = self.glide {
            let place = glide.at(now);
            self.glide = Some((glide, place.is_some()));
            self.set(place.unwrap_or(glide.to), now);
        }
        let rotating =
            rotate.filter(|_| self.glide.is_none() && self.drag.is_none() && !self.hovered);
        if let (Some(speed), Some(last)) = (rotating, self.rotated) {
            self.set(self.scroll + speed * (now - last), now);
        }
        self.rotated = rotating.map(|_| now);
        rotating.is_some()
            || self.settle_at.is_some()
            || self.glide.is_some_and(|(_, moving)| moving)
    }
}

impl RenderOnce for CylinderCarousel {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let reduced = motion::reduced_motion(cx);
            let now = motion::now(cx);
            let bounds = bounds_tracker("bounds", window, cx);
            let measured = bounds.get(cx).map(|bounds| bounds.size.map(f32::from));
            let width = measured.map_or(800., |size| size.width.max(1.));
            let wall = Wall::new(&self, width);
            let device = window.scale_factor();
            let snapped = move |value: f32| (value * device).round() / device;
            let side = snapped(wall.size);
            let own_height = self.height.unwrap_or(side);
            let height = measured.map_or(own_height, |size| size.height);
            let count = self.items.len();
            let snap = self.snap;

            let index = self.default_value;
            let roll = window.use_keyed_state("roll", cx, |_, _| Roll::new(index, now));
            let rotate = (self.auto_rotate && !reduced && count > 0)
                .then_some(f64::from(self.auto_rotate_speed));
            let (scroll, more, rotates, arrived) = roll.update(cx, |roll, _| {
                let more = roll.advance(now, rotate, snap, reduced);
                let index = if count > 0 {
                    centered(roll.scroll, count)
                } else {
                    roll.index
                };
                let arrived = (index != roll.index).then_some(index);
                roll.index = index;
                (roll.scroll, more, roll.rotated.is_some(), arrived)
            });
            if more && !rotates {
                window.request_animation_frame();
            }
            if let (Some(index), Some(handler)) = (arrived, self.on_change.take()) {
                // The caller's own view is being drawn now, and could not be changed.
                window.defer(cx, move |window, cx| handler(index, window, cx));
            }

            let focus = self.focus.unwrap_or_else(|| {
                let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                own.read(cx).clone()
            });
            // GPUI clips an item's box before the transform makes it smaller. So the box stays inside
            // the carousel, in whole device pixels, and the transform does the rest.
            let fits = side <= width.min(height);
            let inside = move |at: f32, room: f32| {
                let at = if fits { at.clamp(0., room - side) } else { at };
                snapped(at)
            };
            let balls = self
                .items
                .into_iter()
                .enumerate()
                .map(move |(index, item)| {
                    let offset = wrapped_offset(index, scroll, count);
                    let (x, y) = wall.position(offset);
                    let scale = wall.scale(offset);
                    // A browser puts the unscaled box on whole pixels, but scales it around its
                    // exact middle.
                    let place = |middle: f32| {
                        let half = wall.size / 2.;
                        snapped(middle - half) + (half - side / 2.) * (1. - scale)
                    };
                    let left = place(wall.half_width) + x;
                    let top = place(height / 2.) + y;
                    let (box_left, box_top) = (inside(left, width), inside(top, height));
                    let transform = Transform::new()
                        .translate(left - box_left, top - box_top)
                        .scale(scale);
                    div()
                        .absolute()
                        .left(px(box_left))
                        .top(px(box_top))
                        .size(px(side))
                        // Still there, so that it keeps its state.
                        .when(x.abs() > wall.half_width + wall.size, |ball| {
                            ball.invisible()
                        })
                        .child(effect(div().size_full().child(item)).transform(transform))
                });

            let row = div().absolute().inset_0().children(balls);
            let theme = *cx.theme();
            let ringed = focus_visible("ring", &focus, window, cx);

            let dragging = roll.read(cx).drag.is_some();
            let mut stage = div()
                .id(id)
                .relative()
                .w_full()
                .h(px(own_height))
                .cursor(if dragging {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .role(Role::Application)
                .aria(move |node| node.set_role_description(self.role_description.to_string()))
                .when_some(self.aria_label, |stage, label| stage.aria_label(label))
                .track_focus(&focus.tab_stop(true))
                .child(bounds.probe())
                // One more render pass, for items that are taller than the carousel.
                .child(if fits {
                    effect(row.overflow_hidden())
                } else {
                    effect(row).clip()
                })
                // Outside the clip, which cuts it off in beUI.
                .when(ringed, |stage| {
                    stage.child(box_shadow(px(0.), [ring(2., alpha(theme.foreground, 0.2))]))
                });
            stage.style().refine(&self.style);

            let (hovering, scrolling, keys) = (roll.clone(), roll.clone(), roll.clone());
            let stage = stage
                // As in a browser, a key press doesn't end a hover.
                .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                .on_hover(move |hovered, _, cx| {
                    hovering.update(cx, |roll, cx| {
                        roll.hovered = *hovered;
                        cx.notify();
                    });
                })
                .on_scroll(move |event, window, cx| {
                    let delta = event.delta.pixel_delta(window.line_height());
                    let delta = if delta.x.abs() > delta.y.abs() {
                        delta.x
                    } else {
                        delta.y
                    };
                    let now = motion::now(cx);
                    scrolling.update(cx, |roll, cx| {
                        roll.wheel(-f32::from(delta) / wall.gap, now);
                        cx.notify();
                    });
                })
                .on_key_down(move |event, _, cx| {
                    let direction = match event.keystroke.key.as_str() {
                        "right" => 1.,
                        "left" => -1.,
                        _ => return,
                    };
                    cx.stop_propagation();
                    let now = motion::now(cx);
                    keys.update(cx, |roll, cx| {
                        roll.step(direction, now, reduced);
                        cx.notify();
                    });
                });
            let per_pixel = self.drag_speed / wall.gap;
            let stage = draggable("drag", stage, window, cx, move |event, window, cx| {
                if event.phase == DragPhase::Start {
                    // A press leaves the focus where it is.
                    window.prevent_default();
                }
                let now = motion::now(cx);
                let x = f32::from(event.position.x);
                roll.update(cx, |roll, cx| {
                    match event.phase {
                        DragPhase::Start => roll.press(x, now),
                        DragPhase::Move => roll.drag_to(x, per_pixel, now),
                        DragPhase::End => roll.release(per_pixel, now, snap, reduced),
                    }
                    cx.notify();
                });
            });
            in_sight(rotates, stage)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::frames;
    use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};

    fn wall(variant: CylinderCarouselVariant) -> Wall {
        let carousel = CylinderCarousel::new("test").variant(variant);
        Wall::new(&carousel, 600.)
    }

    #[test]
    fn the_item_past_the_visible_ones_is_centered_on_the_edge() {
        for variant in [
            CylinderCarouselVariant::Concave,
            CylinderCarouselVariant::Convex,
        ] {
            let wall = wall(variant);
            assert!((wall.position(3.).0 - 300.).abs() < 0.01, "{variant:?}");
            assert!((wall.position(-3.).0 + 300.).abs() < 0.01, "{variant:?}");
        }
        assert_eq!(wall(CylinderCarouselVariant::Concave).scale(3.), 1.);
        assert_eq!(wall(CylinderCarouselVariant::Convex).scale(0.), 1.);
    }

    #[test]
    fn a_smallest_scale_of_one_still_has_places() {
        let carousel = CylinderCarousel::new("test").min_scale(1.);
        let (x, y) = Wall::new(&carousel, 600.).position(1.);
        assert!(x.is_finite() && y.is_finite());
    }

    #[test]
    fn offsets_and_indices_wrap() {
        assert_eq!(wrapped_offset(7, 0., 8), -1.);
        assert_eq!(wrapped_offset(0, 17., 8), -1.);
        assert_eq!(centered(-1., 8), 7);
        assert_eq!(centered(8.4, 8), 0);
    }

    fn run(roll: &mut Roll, mut now: f64) -> f64 {
        while roll.advance(now, None, true, false) {
            now += 0.016;
            assert!(now < 60., "never settles");
        }
        roll.scroll
    }

    #[test]
    fn a_flick_rolls_on_and_lands_on_an_item() {
        let mut roll = Roll::new(0, 0.);
        roll.press(0., 0.);
        roll.drag_to(-20., 0.01, 0.016);
        roll.release(0.01, 0.016, true, false);
        // 12.5 items per second carry it 5.6 items past 0.2.
        assert_eq!(run(&mut roll, 0.016), 6.);
    }

    #[test]
    fn a_wheel_settles_after_a_rest() {
        let mut roll = Roll::new(0, 0.);
        roll.wheel(0.75, 1.);
        assert!(roll.advance(1.1, None, true, false));
        assert_eq!(roll.scroll, 0.75);
        assert_eq!(run(&mut roll, 1.2), 1.);
    }

    #[test]
    fn keys_step_from_the_nearest_item() {
        let mut roll = Roll::new(0, 0.);
        roll.step(1., 0., true);
        roll.step(1., 0., true);
        assert_eq!(roll.scroll, 2.);
        roll.step(-1., 0., false);
        assert_eq!(run(&mut roll, 0.), 1.);
    }

    #[test]
    fn it_rolls_on_its_own_until_touched() {
        let mut roll = Roll::new(0, 0.);
        assert!(roll.advance(0., Some(0.5), true, false));
        assert!(roll.advance(1., Some(0.5), true, false));
        assert_eq!(roll.scroll, 0.5);
        roll.hovered = true;
        assert!(!roll.advance(2., Some(0.5), true, false));
        roll.hovered = false;
        roll.advance(9., Some(0.5), true, false);
        assert_eq!(roll.scroll, 0.5, "the pause is not made up for");
        roll.step(1., 9., false);
        while roll.advance(20., Some(0.5), true, false) {}
        assert_eq!(roll.scroll, 2.);
    }

    struct Stage {
        items: usize,
        reached: Vec<usize>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let stage = cx.weak_entity();
            div().size_full().child(
                CylinderCarousel::new("carousel")
                    .on_change(move |index, _, cx| {
                        stage
                            .update(cx, |stage, _| stage.reached.push(index))
                            .unwrap();
                    })
                    .children((0..self.items).map(|_| div().size_full())),
            )
        }
    }

    #[gpui::test]
    fn it_rolls_on_its_own_only_where_it_shows(cx: &mut TestAppContext) {
        thread_local!(static TOP: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) });
        TOP.set(0.);
        let page = |_: &mut Window, _: &mut App| {
            let carousel = CylinderCarousel::new("carousel").auto_rotate(true);
            let items = (0..8).map(|_| div().size_full());
            let place = div().absolute().w_full().top(px(TOP.get()));
            div()
                .size_full()
                .overflow_hidden()
                .child(place.child(carousel.children(items)))
        };
        let cx = crate::testing::window(Some([600., 300.]), page, cx);
        let mut busy = |top: f32| {
            TOP.set(top);
            cx.update(|window, _| window.refresh());
            frames(cx, 1);
            frames(cx, 20)
        };
        assert_eq!((busy(10.), busy(2000.), busy(10.)), (20, 0, 20));
    }

    #[gpui::test]
    fn it_survives_losing_its_items_and_the_pointer(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            items: 1000,
            reached: Vec::new(),
        });
        cx.simulate_resize(gpui::size(px(600.), px(300.)));
        frames(cx, 2);
        let at = |x: f32| gpui::point(px(x), px(50.));
        cx.simulate_mouse_move(at(300.), None, Modifiers::default());
        cx.simulate_mouse_down(at(300.), MouseButton::Left, Modifiers::default());
        // Five items' width at the default speed, ending outside of the window.
        for x in [250., 100., -33.] {
            frames(cx, 1);
            cx.simulate_mouse_move(at(x), MouseButton::Left, Modifiers::default());
        }
        frames(cx, 10);
        let reached = |cx: &mut VisualTestContext| {
            stage.update(cx, |stage, _| std::mem::take(&mut stage.reached))
        };
        assert_eq!(reached(cx).last(), Some(&5));
        cx.simulate_mouse_up(at(-33.), MouseButton::Left, Modifiers::default());
        frames(cx, 5);
        for items in [0, 3] {
            stage.update(cx, |stage, cx| {
                stage.items = items;
                cx.notify();
            });
            frames(cx, 400);
        }
        assert!(reached(cx).last().is_some_and(|index| *index < 3));
        frames(cx, 100);
        assert_eq!(reached(cx), [0; 0], "it rests");
    }
}
