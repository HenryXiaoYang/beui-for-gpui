//! Card table.

#[cfg(test)]
mod tests;

use crate::{Transform, interaction::focus_visible, prelude::*};
use gpui::{
    AvailableSpace, ClickEvent, DispatchPhase, FocusHandle, HitboxBehavior, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Point, Role, Size,
};
use std::{collections::HashMap, rc::Rc};

/// Where on the table a card is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DealerZone {
    /// Face down at the top left.
    Deck,
    /// Fanned out at the bottom.
    Hand,
    /// Face up at the top right.
    Pile,
}

/// A card on a [`CardDealer`]'s table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DealerCard {
    /// Unique on the table. A card that keeps its id flies when its zone changes.
    pub id: SharedString,
    /// Where it lies now. Pass another zone for the same id and the card flies there.
    pub zone: DealerZone,
    /// Names it for assistive technology while it is in the hand.
    pub label: SharedString,
}

impl DealerCard {
    /// `id` is what [`CardDealer::on_select`] is given, and `label` names the card for screen
    /// readers. What the card shows comes from [`CardDealer::face`].
    pub fn new(
        id: impl Into<SharedString>,
        zone: DealerZone,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            zone,
            label: label.into(),
        }
    }
}

type RenderSide = Rc<dyn Fn(&DealerCard, &mut Window, &mut App) -> AnyElement>;
type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A card table with a face-down deck, a fanned hand and a discard pile. Moving a card is just a
/// change of its zone: it arcs across the table to its new place and flips on the way. Cards hop
/// over each other when the hand is reordered, and lift while hovered or focused.
///
/// ```
/// # use beui::{card_dealer::*, prelude::*};
/// CardDealer::new("table")
///     .cards([
///         DealerCard::new("A", DealerZone::Hand, "Ace of spades"),
///         DealerCard::new("K", DealerZone::Deck, "King of spades"),
///     ])
///     .face(|card, _, _| div().size_full().bg(rgb(0xffffff)).child(text(card.id.clone())))
///     .on_select(|id, _, _| println!("played {id}"));
/// ```
#[derive(IntoElement)]
pub struct CardDealer {
    id: ElementId,
    cards: Vec<DealerCard>,
    face: Option<RenderSide>,
    back: Option<RenderSide>,
    on_select: Option<OnSelect>,
    card_width: f32,
    card_height: f32,
    spread: f32,
    angle: f32,
    aria_label: SharedString,
    style: StyleRefinement,
}

impl CardDealer {
    /// An empty table, 320px high and as wide as its parent. Where the cards are is kept under
    /// `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            cards: Vec::new(),
            face: None,
            back: None,
            on_select: None,
            card_width: 84.,
            card_height: 120.,
            spread: 46.,
            angle: 5.,
            aria_label: "Card table".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one card on top of its zone. For the whole table use [`cards`](Self::cards).
    pub fn card(self, card: DealerCard) -> Self {
        self.cards([card])
    }

    /// Every card on the table. The order within each zone is that of the stack and of the fan,
    /// with the top card last.
    pub fn cards(mut self, cards: impl IntoIterator<Item = DealerCard>) -> Self {
        self.cards.extend(cards);
        self
    }

    /// Draws the front of a card, which is clipped to rounded corners.
    pub fn face<E: IntoElement>(
        mut self,
        render: impl Fn(&DealerCard, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.face = Some(Rc::new(move |card, window, cx| {
            render(card, window, cx).into_any_element()
        }));
        self
    }

    /// Draws the back of a card, which has stripes by default.
    pub fn back<E: IntoElement>(
        mut self,
        render: impl Fn(&DealerCard, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.back = Some(Rc::new(move |card, window, cx| {
            render(card, window, cx).into_any_element()
        }));
        self
    }

    /// Makes the cards in the hand buttons, and is called with the id of one that is pressed.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Size of a card in pixels. 84 by 120 by default.
    pub fn card_size(mut self, width: impl Into<Pixels>, height: impl Into<Pixels>) -> Self {
        self.card_width = f32::from(width.into());
        self.card_height = f32::from(height.into());
        self
    }

    /// The most space from one card in the hand to the next, in pixels. 46 by default.
    pub fn spread(mut self, spread: impl Into<Pixels>) -> Self {
        self.spread = f32::from(spread.into());
        self
    }

    /// The turn from one card in the hand to the next, in degrees. 5 by default.
    pub fn angle(mut self, degrees: f32) -> Self {
        self.angle = degrees;
        self
    }

    /// Names the table for assistive technology. "Card table" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }
}

impl Styled for CardDealer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A card crossing the table arcs high and lands with a small settle. One that changes places in
/// the hand only hops. Each bends by a fraction of the distance, upwards.
const FLIGHT: (f32, f32, f32) = (0.55, 0.18, -0.35);
const HOP: (f32, f32, f32) = (0.4, 0.2, -0.3);
/// Cards in a move of many leave one after another, all of them within the window.
const STAGGER: f32 = 0.045;
const MAX_STAGGER_WINDOW: f32 = 0.6;
const EDGE: f32 = 16.;
const HOVER_LIFT: f32 = 18.;
const HOVER_PUSH: f32 = 14.;
/// The outermost turn and drop of the fan, however many cards are in it.
const MAX_FAN_ANGLE: f32 = 40.;
const MAX_FAN_DROP: f32 = 26.;
const FAN_DROP: f32 = 2.2;
const RADIUS: f32 = 12.;

/// The tilt of a card on the pile, which only depends on the card.
fn pile_tilt(id: &str) -> f32 {
    let hash = id.encode_utf16().fold(0i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(i32::from(unit))
    });
    ((hash.unsigned_abs() % 17) as f32 - 8.) * 1.1
}

/// Where a card should be: its top left corner before it is turned, and its turn in degrees.
type Pose = [f32; 3];

/// Everything the place of a card depends on besides its zone and slot.
struct Layout {
    table: Size<f32>,
    card: Size<f32>,
    spread: f32,
    angle: f32,
    /// How many cards are in the hand, and the place of the one that is lifted.
    hand: usize,
    lifted: Option<usize>,
}

impl Layout {
    /// Where the card is, and how far up in the stack of all cards.
    fn pose(&self, id: &str, zone: DealerZone, slot: usize) -> (Pose, usize) {
        let place = slot as f32;
        match zone {
            DealerZone::Deck => {
                // A thin edge for the first few cards, and then the stack stops growing.
                let depth = place.min(6.) * 0.6;
                ([EDGE - depth, EDGE - depth, 0.], slot)
            }
            DealerZone::Pile => {
                let x = self.table.width - self.card.width - EDGE;
                ([x, EDGE, pile_tilt(id)], 2_000_000 + slot)
            }
            DealerZone::Hand => {
                let last = self.hand.saturating_sub(1) as f32;
                let offset = place - last / 2.;
                let edge = (last / 2.).max(1.);
                let reach = offset / edge;
                let tilt = (self.angle * edge).min(MAX_FAN_ANGLE);
                let drop = (FAN_DROP * edge * edge).min(MAX_FAN_DROP);
                let room = self.table.width - self.card.width - EDGE * 2.;
                let step = if last > 0. {
                    self.spread.min(room / last)
                } else {
                    0.
                };
                let lifted = self.lifted == Some(slot);
                let push = match self.lifted {
                    Some(other) if other < slot => HOVER_PUSH,
                    Some(other) if other > slot => -HOVER_PUSH,
                    _ => 0.,
                };
                let lift = if lifted { HOVER_LIFT } else { 0. };
                let x = (self.table.width - self.card.width) / 2. + offset * step + push;
                // Outer cards sit lower, so that the fan looks held and not laid flat.
                let y = self.table.height - self.card.height - EDGE + reach * reach * drop - lift;
                let up = if lifted { 1_000_000 } else { 0 };
                ([x, y, reach * tilt], 500_000 + slot + up)
            }
        }
    }
}

/// The middle of the curve from `from` to `to`, as `arc({ strength })` in `motion` bends it.
fn bend(from: Pose, to: Pose, strength: f32) -> [f32; 2] {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let along = if dx.abs() >= dy.abs() { dx } else { dy };
    let strength = if along < 0. { -strength } else { strength };
    [
        from[0] + dx / 2. - dy * strength,
        from[1] + dy / 2. + dx * strength,
    ]
}

/// A move from one pose to the next. Every one starts from rest, as `motion` starts springs that
/// are given by their duration.
#[derive(Clone, Copy)]
struct Trip {
    from: Pose,
    to: Pose,
    /// The point the way bends towards.
    control: Option<[f32; 2]>,
    transition: Transition,
    /// Tells the trips of a card apart.
    serial: usize,
}

impl Trip {
    fn at(pose: Pose) -> Self {
        Self {
            from: pose,
            to: pose,
            control: None,
            transition: Transition::NONE,
            serial: 0,
        }
    }

    fn now(&self, id: &'static str, window: &mut Window, cx: &mut App) -> Pose {
        // In thousandths, so that it comes to rest only when it is there to the eye.
        let id = (id, self.serial);
        let t = animated_from(id, 0., 1000., self.transition, window, cx) / 1000.;
        let mut at = [0, 1, 2].map(|i| self.from[i] + (self.to[i] - self.from[i]) * t);
        if let Some(control) = self.control {
            let u = 1. - t;
            for i in 0..2 {
                at[i] = u * u * self.from[i] + 2. * u * t * control[i] + t * t * self.to[i];
            }
        }
        at
    }

    /// Goes on to `to` if that is somewhere else, and returns where it is now.
    fn follow(
        &mut self,
        id: &'static str,
        to: Pose,
        (transition, strength): (Transition, Option<f32>),
        window: &mut Window,
        cx: &mut App,
    ) -> Pose {
        let from = self.now(id, window, cx);
        if self.to == to {
            return from;
        }
        *self = Self {
            from,
            to,
            control: strength.map(|strength| bend(from, to, strength)),
            transition,
            serial: self.serial + 1,
        };
        self.now(id, window, cx)
    }
}

/// A card as it was last drawn.
struct Laid {
    zone: DealerZone,
    slot: usize,
    frame: Trip,
    flip: Trip,
    pose: Pose,
    /// Larger is nearer the viewer.
    z: usize,
    focus: FocusHandle,
    /// Its slot when it was last in the hand.
    held: usize,
}

#[derive(Default)]
struct Table {
    /// `None` before the first frame.
    size: Option<Size<Pixels>>,
    cards: HashMap<SharedString, Laid>,
    lifted: Option<SharedString>,
    focused: Option<SharedString>,
    over: Option<SharedString>,
    pressed: Option<SharedString>,
}

impl Table {
    /// The topmost card at `point`, which is relative to the table.
    fn card_at(&self, point: Point<Pixels>, card: Size<f32>) -> Option<&SharedString> {
        self.cards
            .iter()
            .filter(|(_, laid)| covers(laid.pose, card, [point.x.into(), point.y.into()]))
            .max_by_key(|(_, laid)| laid.z)
            .map(|(id, _)| id)
    }

    /// The card in the hand at `point`, unless something lies on it.
    fn hand_at(&self, point: Point<Pixels>, card: Size<f32>) -> Option<SharedString> {
        self.card_at(point, card)
            .filter(|id| self.cards[*id].zone == DealerZone::Hand)
            .cloned()
    }

    /// `now` is where the pointer or the focus went, and `before` where it was.
    fn lift(&mut self, before: Option<SharedString>, now: Option<&SharedString>) {
        if now.is_some() {
            self.lifted = now.cloned();
        } else if self.lifted == before {
            self.lifted = None;
        }
    }
}

/// Whether a card at `pose` is under `point`.
fn covers(pose: Pose, card: Size<f32>, point: [f32; 2]) -> bool {
    let (half_w, half_h) = (card.width / 2., card.height / 2.);
    let (x, y) = (point[0] - pose[0] - half_w, point[1] - pose[1] - half_h);
    let (sin, cos) = (-pose[2]).to_radians().sin_cos();
    let (x, y) = ((x * cos - y * sin).abs(), (x * sin + y * cos).abs());
    let corner = (x - half_w + RADIUS)
        .max(0.)
        .hypot((y - half_h + RADIUS).max(0.));
    x <= half_w && y <= half_h && corner <= RADIUS
}

impl RenderOnce for CardDealer {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let table = window.with_id(id.clone(), |window| {
            window.use_keyed_state("table", cx, |_, _| Table::default())
        });
        let style = std::mem::take(&mut self.style);
        let card = size(self.card_width, self.card_height);
        let on_select = self.on_select.clone();
        let mut stage = div()
            .id(id)
            .relative()
            .h_80()
            .w_full()
            .role(Role::Region)
            .aria_label(self.aria_label.clone())
            // The places of the cards depend on the size of the table.
            .child({
                let table = table.clone();
                gpui::canvas(
                    move |bounds, window, cx| {
                        let mut cards = self.lay(bounds.size, &table, window, cx);
                        let space = bounds.size.map(AvailableSpace::Definite);
                        cards.layout_as_root(space, window, cx);
                        cards.prepaint_at(bounds.origin, window, cx);
                        cards
                    },
                    |_, mut cards, window, cx| cards.paint(window, cx),
                )
                .cover()
            });
        if let Some(on_select) = on_select {
            stage = stage.child(pointer_area(table, card, on_select));
        }
        stage.style().refine(&style);
        stage
    }
}

impl CardDealer {
    fn lay(
        &self,
        size: Size<Pixels>,
        table: &gpui::Entity<Table>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let zone = |zone| self.cards.iter().filter(move |card| card.zone == zone);
        let hand: Vec<_> = zone(DealerZone::Hand).map(|card| card.id.clone()).collect();
        let reduce = motion::reduced_motion(cx);
        // Taken out, because drawing a card needs `cx` for itself.
        let mut old = table.update(cx, |table, _| std::mem::take(table));
        let focused = old
            .cards
            .iter()
            .find(|(_, laid)| laid.focus.is_focused(window));
        let focused = focused.map(|(id, _)| id.clone());
        if focused != old.focused {
            let before = std::mem::replace(&mut old.focused, focused.clone());
            old.lift(before, focused.as_ref());
        }
        let first = old.size.is_none();
        let resized = !first && old.size != Some(size);
        let layout = Layout {
            table: size.map(f32::from),
            card: gpui::size(self.card_width, self.card_height),
            spread: self.spread,
            angle: self.angle,
            hand: hand.len(),
            lifted: hand.iter().position(|id| Some(id) == old.lifted.as_ref()),
        };
        let movers = self.cards.iter().filter(|card| {
            let laid = old.cards.get(&card.id);
            laid.is_some_and(|laid| laid.zone != card.zone)
        });
        let movers = movers.count();
        let stagger = if movers > 1 {
            STAGGER.min(MAX_STAGGER_WINDOW / (movers - 1) as f32)
        } else {
            0.
        };

        let mut moved = 0;
        let mut drawn = Vec::with_capacity(self.cards.len());
        let mut laid = HashMap::with_capacity(self.cards.len());
        for part in [DealerZone::Deck, DealerZone::Hand, DealerZone::Pile] {
            for (slot, card) in zone(part).enumerate() {
                let (pose, z) = layout.pose(&card.id, part, slot);
                let side = [if part == DealerZone::Deck { 180. } else { 0. }, 0., 0.];
                let last = old.cards.remove(&card.id);
                let mut last = last.unwrap_or_else(|| Laid {
                    zone: part,
                    slot,
                    // The table opens with its cards coming in from the corner.
                    frame: Trip::at(if first { [0.; 3] } else { pose }),
                    flip: Trip::at(side),
                    pose,
                    z,
                    focus: cx.focus_handle(),
                    held: 0,
                });
                let spring = |(duration, bounce, _)| Transition::spring_visual(duration, bounce);
                let mut way = (spring(HOP), None);
                if reduce || resized {
                    way = (Transition::NONE, None);
                } else if last.zone != part {
                    way = (spring(FLIGHT).delay(moved as f32 * stagger), Some(FLIGHT.2));
                    moved += 1;
                } else if part == DealerZone::Hand && last.slot != slot {
                    way.1 = Some(HOP.2);
                }
                let turn = if reduce {
                    Transition::NONE
                } else {
                    spring(FLIGHT)
                };
                (last.zone, last.slot, last.z) = (part, slot, z);
                if part == DealerZone::Hand {
                    last.held = slot;
                }
                let element = crate::scope::scoped(card.id.clone(), window, |window| {
                    last.pose = last.frame.follow("frame", pose, way, window, cx);
                    let [side, ..] = last.flip.follow("flip", side, (turn, None), window, cx);
                    self.draw(card, &last, side, window, cx)
                });
                drawn.push((z, element));
                laid.insert(card.id.clone(), last);
            }
        }
        table.update(cx, |table, _| {
            *table = Table {
                size: Some(size),
                cards: laid,
                ..old
            }
        });
        drawn.sort_by_key(|(z, _)| *z);
        div()
            .size_full()
            .relative()
            .tab_group()
            .children(drawn.into_iter().map(|(_, element)| element))
            .into_any_element()
    }

    fn draw(
        &self,
        card: &DealerCard,
        laid: &Laid,
        side: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let [x, y, turn] = laid.pose;
        // Elements sit on whole device pixels. The rest of the way is a transform.
        let (left, top) = (window.pixel_snap(px(x)), window.pixel_snap(px(y)));
        let rest = Transform::new()
            .translate(x - f32::from(left), y - f32::from(top))
            .rotate(turn);
        let face_up = side.to_radians().cos() > 0.;
        let (render, side) = if face_up {
            (&self.face, side)
        } else {
            (&self.back, side - 180.)
        };
        let content = match render {
            Some(render) => render(card, window, cx),
            None if face_up => div().into_any_element(),
            None => default_back(cx),
        };
        let shape = if side == 0. {
            rest
        } else {
            rest.perspective(800.).rotate_y(side)
        };
        let content = effect(div().size_full().child(content))
            .rounded(px(RADIUS))
            .clip()
            .transform(shape);
        let frame = div()
            .absolute()
            .left(left)
            .top(top)
            .w(px(self.card_width))
            .h(px(self.card_height))
            .child(content);
        let Some(on_select) = self
            .on_select
            .clone()
            .filter(|_| card.zone == DealerZone::Hand)
        else {
            // One that was played by keyboard keeps its place there, so that Tab goes on to the
            // card after it, as in a browser.
            let focus = laid.focus.clone().tab_index(2 * laid.held as isize);
            let focused = focus.is_focused(window);
            return frame
                .when(focused, |this| this.track_focus(&focus.tab_stop(false)))
                .into_any_element();
        };
        let theme = *cx.theme();
        let ringed = focus_visible("ring", &laid.focus, window, cx);
        let id = card.id.clone();
        // The order of the fan, whichever card is on top.
        let focus = laid.focus.clone().tab_index(2 * laid.held as isize + 1);
        let focus = focus.tab_stop(true);
        frame
            .id("button")
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(card.label.clone())
            // The pointer goes by the shape of the card, which `pointer_area` knows.
            .on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Keyboard(_)) {
                    on_select(&id, window, cx);
                }
            })
            .when(ringed, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                let rings = div().size_full().child(box_shadow(px(RADIUS), rings));
                this.child(div().cover().child(effect(rings).transform(rest)))
            })
            .into_any_element()
    }
}

/// Finds the card under the pointer by its turned shape, for hovering and pressing.
fn pointer_area(
    table: gpui::Entity<Table>,
    card: Size<f32>,
    on_select: OnSelect,
) -> impl IntoElement {
    gpui::canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, cx| {
            let origin = bounds.origin;
            if table.read(cx).over.is_some() {
                window.set_cursor_style(gpui::CursorStyle::PointingHand, &hitbox);
            }
            let (moved, over) = (table.clone(), hitbox.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || window.last_input_was_touch() {
                    return;
                }
                let hovered = over.is_hovered(window);
                moved.update(cx, |table, cx| {
                    let now = hovered
                        .then(|| table.hand_at(event.position - origin, card))
                        .flatten();
                    if table.over != now {
                        let before = std::mem::replace(&mut table.over, now.clone());
                        table.lift(before, now.as_ref());
                        cx.notify();
                    }
                });
            });
            let (pressed, over) = (table.clone(), hitbox.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                let left = event.button == MouseButton::Left;
                if phase != DispatchPhase::Capture || !left || !over.is_hovered(window) {
                    return;
                }
                let focus = pressed.update(cx, |table, _| {
                    table.pressed = table.hand_at(event.position - origin, card);
                    let id = table.pressed.as_ref()?;
                    Some(table.cards[id].focus.clone())
                });
                // Otherwise the box of a neighbour could take the focus.
                window.prevent_default();
                match focus {
                    Some(focus) => focus.focus(window, cx),
                    None => window.blur(cx),
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                let hovered = hitbox.is_hovered(window);
                let pressed = table.update(cx, |table, _| {
                    let pressed = table.pressed.take()?;
                    let now = table.hand_at(event.position - origin, card);
                    (hovered && now.as_ref() == Some(&pressed)).then_some(pressed)
                });
                if let Some(id) = pressed {
                    on_select(&id, window, cx);
                }
            });
        },
    )
    .cover()
}

/// `repeating-linear-gradient(45deg, a 0 6px, b 6px 12px)`.
const STRIPES: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    // CSS fits a background inside the border and repeats it from there.
    let inner = size - 2.0;
    let q = p - 1.0 - floor((p - 1.0) / inner) * inner;
    let along = dot(q - inner * 0.5, vec2<f32>(0.70710678, -0.70710678));
    let start = (inner.x + inner.y) * 0.5 * 0.70710678;
    let at = fract((along + start) / 12.0);
    let color = select(uniforms[1], uniforms[0], at < 0.5);
    return vec4<f32>(color.rgb * color.a, color.a);
}";

fn default_back(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let colors = [theme.muted, theme.background].map(|color| {
        let color = gpui::Rgba::from(color);
        [color.r, color.g, color.b, color.a]
    });
    div()
        .size_full()
        .relative()
        .child(crate::shader(STRIPES).uniforms(colors).size_full())
        .child(
            div()
                .cover()
                .rounded(px(RADIUS))
                .border_1()
                .border_color(theme.border),
        )
        .into_any_element()
}
