//! Swipe deck.

use crate::{
    Transform, font,
    interaction::{DragEvent, DragPhase, draggable, focus_visible},
    prelude::*,
    sounds,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use deck::{DEPTH_OFFSET, Deck, Pose, Setup};
use gpui::{CursorStyle, Entity, Role};
use std::rc::Rc;

mod deck;
mod physics;

/// Which way a card was swiped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SwipeDirection {
    Left,
    Right,
}

impl SwipeDirection {
    fn sign(self) -> f32 {
        match self {
            Self::Left => -1.,
            Self::Right => 1.,
        }
    }
}

/// A swipe that was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwipeDecision {
    /// The [`SwipeCard`]'s id.
    pub id: SharedString,
    pub direction: SwipeDirection,
}

impl SwipeDecision {
    pub fn new(id: impl Into<SharedString>, direction: SwipeDirection) -> Self {
        Self {
            id: id.into(),
            direction,
        }
    }
}

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A card of a [`SwipeDeck`].
#[derive(Clone)]
pub struct SwipeCard {
    id: SharedString,
    label: SharedString,
    content: Content,
}

impl SwipeCard {
    /// `id` has to be unique in the deck. `label` names the card for assistive technology, in
    /// announcements such as "Liked Lake Cabin". `content` fills the card.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            content: Rc::new(content),
        }
    }
}

/// The words of a [`SwipeDeck`].
#[derive(Clone, Debug)]
pub struct SwipeDeckLabels {
    /// The deck for assistive technology.
    pub label: SharedString,
    /// The top card. `{index}` and `{count}` are filled in.
    pub card: SharedString,
    /// On the button and the stamp for a swipe to the left.
    pub left: SharedString,
    /// On the button and the stamp for a swipe to the right.
    pub right: SharedString,
    pub undo: SharedString,
    /// Announced after a swipe. `{label}` is the card's.
    pub swiped_left: SharedString,
    pub swiped_right: SharedString,
    pub restored: SharedString,
    /// Shown once every card is swiped.
    pub empty: SharedString,
}

impl Default for SwipeDeckLabels {
    fn default() -> Self {
        Self {
            label: "Card deck".into(),
            card: "Card {index} of {count}".into(),
            left: "Pass".into(),
            right: "Like".into(),
            undo: "Undo".into(),
            swiped_left: "Passed on {label}".into(),
            swiped_right: "Liked {label}".into(),
            restored: "Brought back {label}".into(),
            empty: "No more cards".into(),
        }
    }
}

type OnChange = Rc<dyn Fn(&[SwipeDecision], &mut Window, &mut App)>;
type OnCard = Rc<dyn Fn(&SharedString, SwipeDirection, &mut Window, &mut App)>;

/// A stack of cards to swipe left or right, like a dating or discovery app.
///
/// The top card follows the pointer and tilts from where it was grabbed. Past the threshold, or on
/// a fast flick, it flies off with the speed it was let go at. The cards behind lean forward as it
/// is dragged and settle into place once it goes. Undo brings the last card back in from the side
/// it left. It keeps the swipes itself unless [`value`](Self::value) is given.
///
/// ```
/// # use beui::{prelude::*, swipe_deck::{SwipeCard, SwipeDeck}};
/// SwipeDeck::new("stays")
///     .cards(["Lake Cabin", "Studio Loft"].map(|name| {
///         SwipeCard::new(name, name, move |_, _| {
///             div().p_4().child(text(name)).into_any_element()
///         })
///     }))
///     .on_swipe(|card, direction, _, _| println!("{card}: {direction:?}"));
/// ```
#[derive(IntoElement)]
pub struct SwipeDeck {
    id: ElementId,
    cards: Vec<SwipeCard>,
    value: Option<Vec<SwipeDecision>>,
    default_value: Vec<SwipeDecision>,
    on_change: Option<OnChange>,
    on_swipe: Option<OnCard>,
    on_undo: Option<OnCard>,
    threshold: f32,
    visible: usize,
    controls: bool,
    left_icon: Option<AnyElement>,
    right_icon: Option<AnyElement>,
    empty: Option<AnyElement>,
    sound: bool,
    labels: SwipeDeckLabels,
    style: StyleRefinement,
}

impl SwipeDeck {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            cards: Vec::new(),
            value: None,
            default_value: Vec::new(),
            on_change: None,
            on_swipe: None,
            on_undo: None,
            threshold: 110.,
            visible: 3,
            controls: true,
            left_icon: None,
            right_icon: None,
            empty: None,
            sound: false,
            labels: SwipeDeckLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Every card, top of the deck first. Swiped cards stay in the list and are skipped.
    pub fn cards(mut self, cards: impl IntoIterator<Item = SwipeCard>) -> Self {
        self.cards.extend(cards);
        self
    }

    /// The swipes made so far, oldest first, when the caller keeps them.
    pub fn value(mut self, value: impl IntoIterator<Item = SwipeDecision>) -> Self {
        self.value = Some(value.into_iter().collect());
        self
    }

    /// Swipes already made, when the deck keeps them.
    pub fn default_value(mut self, value: impl IntoIterator<Item = SwipeDecision>) -> Self {
        self.default_value = value.into_iter().collect();
        self
    }

    /// Called with every swipe made so far after a swipe or an undo.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[SwipeDecision], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the card's id and the direction when a card is swiped away.
    pub fn on_swipe(
        mut self,
        handler: impl Fn(&SharedString, SwipeDirection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_swipe = Some(Rc::new(handler));
        self
    }

    /// Called with the card's id and the direction it had left in when an undo brings it back.
    pub fn on_undo(
        mut self,
        handler: impl Fn(&SharedString, SwipeDirection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_undo = Some(Rc::new(handler));
        self
    }

    /// How far a card has to be dragged to be swiped away on release, 110px by default. A fast
    /// flick needs less.
    pub fn threshold(mut self, threshold: impl Into<Pixels>) -> Self {
        self.threshold = f32::from(threshold.into()).max(1.);
        self
    }

    /// How many cards are drawn in the stack, the top one included. 3 by default.
    pub fn visible(mut self, cards: usize) -> Self {
        self.visible = cards.max(1);
        self
    }

    /// Leaves out the pass, undo and like buttons under the deck.
    pub fn hide_controls(mut self) -> Self {
        self.controls = false;
        self
    }

    /// Icon of the pass button instead of an X.
    pub fn left_icon(mut self, icon: impl IntoElement) -> Self {
        self.left_icon = Some(icon.into_any_element());
        self
    }

    /// Icon of the like button instead of a heart.
    pub fn right_icon(mut self, icon: impl IntoElement) -> Self {
        self.right_icon = Some(icon.into_any_element());
        self
    }

    /// Shown once every card is swiped, instead of the "No more cards" label.
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }

    /// Plays a whoosh on each swipe and a lift on undo.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }

    pub fn labels(mut self, labels: SwipeDeckLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for SwipeDeck {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the handlers need.
struct Actions {
    state: Entity<Deck>,
    cards: Vec<SwipeCard>,
    value: Option<Vec<SwipeDecision>>,
    on_change: Option<OnChange>,
    on_swipe: Option<OnCard>,
    on_undo: Option<OnCard>,
    sound: bool,
    labels: SwipeDeckLabels,
}

impl Actions {
    fn decisions(&self, cx: &App) -> Vec<SwipeDecision> {
        match &self.value {
            Some(value) => value.clone(),
            None => self.state.read(cx).own.clone(),
        }
    }

    fn remaining(&self, decisions: &[SwipeDecision]) -> impl Iterator<Item = &SwipeCard> {
        let decided = |card: &&SwipeCard| decisions.iter().any(|made| made.id == card.id);
        self.cards.iter().filter(move |card| !decided(card))
    }

    fn label(&self, id: &SharedString) -> Option<&SharedString> {
        let card = self.cards.iter().find(|card| card.id == *id);
        card.map(|card| &card.label)
    }

    fn swipe(
        &self,
        id: &SharedString,
        direction: SwipeDirection,
        velocity: (f32, f32),
        cx: &mut App,
    ) -> Vec<SwipeDecision> {
        let mut decisions = self.decisions(cx);
        decisions.push(SwipeDecision::new(id.clone(), direction));
        let words = match direction {
            SwipeDirection::Left => &self.labels.swiped_left,
            SwipeDirection::Right => &self.labels.swiped_right,
        };
        let announcement = words.replace("{label}", self.label(id).map_or("", |label| label));
        self.state.update(cx, |deck, cx| {
            deck.swipe(id.clone(), direction, velocity);
            deck.own = decisions.clone();
            deck.announcement = announcement.into();
            cx.notify();
        });
        decisions
    }

    fn tell_swipe(&self, decisions: &[SwipeDecision], window: &mut Window, cx: &mut App) {
        if self.sound {
            sounds::SWIPE.play(cx);
        }
        if let Some(on_change) = &self.on_change {
            on_change(decisions, window, cx);
        }
        if let (Some(on_swipe), Some(made)) = (&self.on_swipe, decisions.last()) {
            on_swipe(&made.id, made.direction, window, cx);
        }
        self.state.update(cx, |deck, cx| {
            deck.told();
            cx.notify();
        });
    }

    /// Swipes the top card as its button does.
    fn press(&self, direction: SwipeDirection, window: &mut Window, cx: &mut App) {
        let decisions = self.decisions(cx);
        let Some(top) = self.remaining(&decisions).next() else {
            return;
        };
        let decisions = self.swipe(&top.id, direction, (0., 0.), cx);
        self.tell_swipe(&decisions, window, cx);
    }

    fn undo(&self, window: &mut Window, cx: &mut App) {
        let mut decisions = self.decisions(cx);
        let Some(last) = decisions.pop() else {
            return;
        };
        let label = self.label(&last.id);
        self.state.update(cx, |deck, cx| {
            deck.undo(last.clone());
            deck.own = decisions.clone();
            if let Some(label) = label {
                deck.announcement = self.labels.restored.replace("{label}", label).into();
            }
            cx.notify();
        });
        if self.sound {
            sounds::LIFT.play(cx);
        }
        if let Some(on_change) = &self.on_change {
            on_change(&decisions, window, cx);
        }
        if let (Some(on_undo), Some(_)) = (&self.on_undo, label) {
            on_undo(&last.id, last.direction, window, cx);
        }
    }
}

impl RenderOnce for SwipeDeck {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("deck", cx, |_, _| {
                Deck::new(std::mem::take(&mut self.default_value))
            });
            let actions = Rc::new(Actions {
                state: state.clone(),
                cards: self.cards,
                value: self.value,
                on_change: self.on_change,
                on_swipe: self.on_swipe,
                on_undo: self.on_undo,
                sound: self.sound,
                labels: self.labels,
            });
            let bounds = bounds_tracker("bounds", window, cx);
            let setup = Setup {
                threshold: self.threshold,
                visible: self.visible,
                reduce: motion::reduced_motion(cx),
                width: bounds.get(cx).map_or(300., |b| b.size.width.into()),
            };
            let now = motion::now(cx);
            if let Some((id, direction, velocity)) =
                state.update(cx, |deck, _| deck.frame(setup, now))
            {
                let decisions = actions.swipe(&id, direction, velocity, cx);
                let actions = actions.clone();
                // Handlers may change what is being rendered right now.
                window.defer(cx, move |window, cx| {
                    actions.tell_swipe(&decisions, window, cx)
                });
            }
            let decisions = actions.decisions(cx);
            let mut remaining = actions.remaining(&decisions).cloned();
            let shown: Vec<_> = remaining.by_ref().take(setup.visible).collect();
            let (poses, announcement, grabbing) = state.update(cx, |deck, _| {
                deck.show(&shown, setup, now);
                if deck.moves() {
                    window.request_animation_frame();
                }
                (
                    deck.poses(setup),
                    deck.announcement.clone(),
                    deck.dragging(),
                )
            });

            let theme = *cx.theme();
            let position = decisions.len() + 1;
            let label = actions
                .labels
                .card
                .replace("{index}", &position.to_string())
                .replace("{count}", &actions.cards.len().to_string());
            let cards: Vec<_> = poses
                .into_iter()
                .map(|pose| {
                    window.with_id(pose.card.id.clone(), |window| {
                        let top = pose.is_top.then(|| Top {
                            label: label.clone().into(),
                            state: state.clone(),
                            bounds: bounds.clone(),
                            grabbing,
                        });
                        card(pose, top, &actions.labels, window, cx)
                    })
                })
                .collect();
            let empty = self.empty.unwrap_or_else(|| {
                text(actions.labels.empty.clone())
                    .id("empty")
                    .into_any_element()
            });
            let stack = div()
                .relative()
                .w_full()
                .aspect_ratio(3. / 4.)
                .child(bounds.probe())
                .child(
                    div()
                        .cover()
                        .rounded_2xl()
                        .child(dashes(16., theme.border))
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(px(25.))
                        .text_center()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(empty),
                )
                .children(cards);

            let controls = self.controls.then(|| {
                let button = |id: &'static str, label: &SharedString, icon, enabled| DeckButton {
                    id,
                    label: label.clone(),
                    icon,
                    enabled,
                    actions: actions.clone(),
                };
                let left = self
                    .left_icon
                    .unwrap_or_else(|| lucide::X.size_5().into_any_element());
                let right = self
                    .right_icon
                    .unwrap_or_else(|| lucide::HEART.size_5().into_any_element());
                let undo = lucide::ROTATE_CCW.size_4().into_any_element();
                let labels = &actions.labels;
                let (more, made) = (!shown.is_empty(), !decisions.is_empty());
                div()
                    .mt_5()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .child(button("left", &labels.left, left, more).draw(window, cx))
                    .child(button("undo", &labels.undo, undo, made).draw(window, cx))
                    .child(button("right", &labels.right, right, more).draw(window, cx))
            });
            let mut root = div()
                .id(id)
                .role(Role::Region)
                .aria_label(actions.labels.label.clone())
                .w_full()
                .max_w(px(240.))
                .child(
                    div()
                        .pb(px(DEPTH_OFFSET * (setup.visible - 1) as f32))
                        .child(stack),
                )
                .children(controls)
                // Only read out, not shown.
                .child(
                    div()
                        .absolute()
                        .size(px(1.))
                        .overflow_hidden()
                        .opacity(0.)
                        .child(text(announcement).id("announcement").live()),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

/// What only the top card has.
struct Top {
    label: SharedString,
    state: Entity<Deck>,
    bounds: crate::interaction::BoundsTracker,
    grabbing: bool,
}

fn card(
    pose: Pose,
    top: Option<Top>,
    labels: &SwipeDeckLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let content = (pose.card.content)(window, cx);
    let [left, right] = pose.stamps;
    let stamp = |label: &SharedString, color: Hsla, degrees: f32, opacity: f32| {
        let stamp = div()
            .rounded_full()
            .border_2()
            .border_color(color)
            .bg(alpha(theme.background, 0.9))
            .px_2p5()
            .py_0p5()
            .type_xs()
            .semibold()
            .text_color(color)
            .child(text(label.to_uppercase()).tracking(0.025).nowrap());
        effect(stamp)
            .transform(Transform::new().rotate(degrees))
            .opacity(opacity)
    };
    let face = div()
        .id(pose.card.id.clone())
        .relative()
        .size_full()
        .rounded_2xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(
            effect(div().size_full().overflow_hidden().child(content))
                .rounded(px(15.))
                .clip(),
        )
        .when(right > 0., |this| {
            let stamp = stamp(&labels.right, theme.success, -12., right);
            this.child(div().absolute().top_4().left_4().child(stamp))
        })
        .when(left > 0., |this| {
            let stamp = stamp(&labels.left, theme.destructive, 12., left);
            this.child(div().absolute().top_4().right_4().child(stamp))
        });
    let is_top = top.is_some();
    let face = match top {
        Some(top) => {
            let face = face
                .role(Role::Group)
                .aria_label(top.label)
                .cursor(if top.grabbing {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                });
            draggable("drag", face, window, cx, move |event, window, cx| {
                drag(&top.state, &top.bounds, event, window, cx)
            })
        }
        None => face,
    };
    let transform = Transform::new()
        .translate(pose.x, pose.y)
        .rotate(pose.rotate)
        .skew_x(pose.skew);
    let face = effect(face).transform(transform).opacity(pose.opacity);
    let place = Transform::new().translate(0., pose.drop).scale(pose.scale);
    let placed = effect(div().size_full().child(face))
        .origin(0.5, 1.)
        .transform(place);
    div().cover().child(crate::modal::inert(placed, !is_top))
}

fn drag(
    state: &Entity<Deck>,
    bounds: &crate::interaction::BoundsTracker,
    event: &DragEvent,
    _: &mut Window,
    cx: &mut App,
) {
    let above = bounds
        .get(cx)
        .is_none_or(|b| event.position.y < b.center().y);
    let now = motion::now(cx);
    state.update(cx, |deck, cx| {
        match event.phase {
            DragPhase::Start => deck.press(above),
            DragPhase::Move => deck.pull(event.offset.map(f32::from)),
            DragPhase::End => {
                let velocity = event.velocity.map(f32::from);
                deck.release((velocity.x, velocity.y), now);
            }
        }
        cx.notify();
    });
}

struct DeckButton {
    id: &'static str,
    label: SharedString,
    icon: AnyElement,
    enabled: bool,
    actions: Rc<Actions>,
}

impl DeckButton {
    fn draw(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let Self {
            id,
            label,
            icon,
            enabled,
            actions,
        } = self;
        window.with_id(id, |window| {
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            let ringed = focus_visible("ringed", &focus, window, cx) && enabled;
            let pointer = pointer("pointer", window, cx);
            let (size, hover) = match id {
                "left" => (48., theme.destructive),
                "right" => (48., theme.success),
                _ => (36., theme.foreground),
            };
            let color = if pointer.hovered && enabled {
                hover
            } else {
                theme.muted_foreground
            };
            let color = animated("color", color, Transition::CSS, window, cx);
            let pressed = pointer.pressed && enabled && !motion::reduced_motion(cx);
            let scale = if pressed { 0.92 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let button = pointer
                .track(div().id(id))
                .relative()
                .size(px(size))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .text_color(color)
                .font_family(font::SANS)
                .role(Role::Button)
                .aria_label(label.clone())
                .when(!enabled, |this| this.aria(|node| node.set_disabled()))
                .when(ringed, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(size / 2.), rings).border(1.))
                })
                .child(icon)
                // Tab goes on from here even if the press on it disabled it.
                .track_focus(&focus.tab_stop(enabled))
                .when(enabled, |this| {
                    this.on_click(move |_, window, cx| match id {
                        "left" => actions.press(SwipeDirection::Left, window, cx),
                        "right" => actions.press(SwipeDirection::Right, window, cx),
                        _ => actions.undo(window, cx),
                    })
                });
            let button = effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if enabled { 1. } else { 0.4 });
            Tooltip::new(id)
                .label(label)
                .side(crate::overlay::Side::Bottom)
                .child(button)
        })
    }
}

/// A 1px dashed border inside its parent. The dashes are the ones Chrome draws: three long, with
/// gaps near two that make them fit.
fn dashes(radius: f32, color: Hsla) -> impl IntoElement {
    const DASH: f32 = 3.;
    const GAP: f32 = 2.;
    drawing(move |bounds, window, _| {
        let (w, h) = (
            f32::from(bounds.size.width) - 1.,
            f32::from(bounds.size.height) - 1.,
        );
        let r = (radius - 0.5).min(w / 2.).min(h / 2.);
        if r < 0. {
            return;
        }
        let (right, bottom) = (0.5 + w, 0.5 + h);
        let outline = SvgPath::builder()
            .move_to(0.5 + r, 0.5)
            .line_to(right - r, 0.5)
            .arc_to(r, r, false, true, [right, 0.5 + r])
            .line_to(right, bottom - r)
            .arc_to(r, r, false, true, [right - r, bottom])
            .line_to(0.5 + r, bottom)
            .arc_to(r, r, false, true, [0.5, bottom - r])
            .line_to(0.5, 0.5 + r)
            .arc_to(r, r, false, true, [0.5 + r, 0.5])
            .build();
        let length = outline.length();
        let fewest = (length / (DASH + GAP)).floor().max(1.);
        let gap = |count: f32| (length - count * DASH) / count;
        let (wide, narrow) = (gap(fewest), gap(fewest + 1.));
        let gap = if narrow <= 0. || (wide - GAP).abs() < (narrow - GAP).abs() {
            wide
        } else {
            narrow
        };
        let stroke = Stroke::new(1.).dash(DASH, gap, 0.);
        outline.stroke(stroke, Placement::at(bounds.origin, 1.), color, window);
    })
    .cover()
}
