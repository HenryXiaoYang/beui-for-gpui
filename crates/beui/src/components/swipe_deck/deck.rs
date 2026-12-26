//! Where the cards of a deck are, from frame to frame.

use super::{SwipeCard, SwipeDecision, SwipeDirection};
use crate::motion::{Ease, MotionValue, SPRING_LAYOUT, Transition, keyframes};
use gpui::{Point, SharedString};

/// Each card behind the top one sits this much smaller and lower, so its bottom edge peeks out
/// under the card in front.
const DEPTH_SCALE: f32 = 0.05;
pub(super) const DEPTH_OFFSET: f32 = 12.;
/// Tilt follows the drag, about 7 degrees per 100px, up to a cap.
const ROTATE_PER_PX: f32 = 0.07;
const MAX_ROTATE: f32 = 20.;
/// A flick counts as a swipe once it is this fast (px/s) and has moved this far (px), so a fast
/// drag across a short distance still throws the card.
const FLICK_VELOCITY: f32 = 600.;
const FLICK_DISTANCE: f32 = 30.;
/// A thrown card keeps its release speed: a soft spring aimed well past the edge, faded out over
/// `EXIT_DURATION` and removed then, so it never settles.
const FLING: Transition = Transition::spring(180., 30., 0.6);
const EXIT_DURATION: f32 = 0.3;
/// Far enough out that an undone card enters from beyond the deck's edge.
const OFFSCREEN: f32 = 1.4;
/// The card body is elastic: the tilt trails the drag on an underdamped spring, and the card
/// shears against fast moves, so it wobbles when the pointer stops or changes direction.
const WOBBLE: Transition = Transition::spring(260., 12., 0.6);
/// Drag speed (px/s) that reaches the full shear, and the shear there (deg).
const SHEAR_SPEED: f32 = 1800.;
const MAX_SHEAR: f32 = 7.;
/// A card let go early, or undone, springs home and overshoots once.
const SPRING_BACK: Transition = Transition::spring(320., 16., 0.8);
/// Vertical drag never moves a card further than this (px).
const MAX_LIFT: f32 = 90.;
/// A press becomes a drag after this many pixels.
const DRAG_START: f32 = 3.;

/// Gives less the further it is pulled.
fn rubber(y: f32) -> f32 {
    y.signum() * MAX_LIFT * (1. - 1. / (1. + y.abs() * 0.55 / MAX_LIFT))
}

/// What a deck is told on every render.
#[derive(Clone, Copy)]
pub(super) struct Setup {
    pub threshold: f32,
    /// Cards drawn, the top one included.
    pub visible: usize,
    pub reduce: bool,
    /// The width of a card.
    pub width: f32,
}

#[derive(Clone, Copy)]
enum Fade {
    To {
        from: f32,
        to: f32,
        seconds: f32,
        since: f64,
    },
    /// Full for half of the way and gone at the end.
    Thrown { since: f64 },
}

impl Fade {
    /// How opaque, and whether that is final.
    fn at(self, now: f64) -> (f32, bool) {
        match self {
            Self::To {
                from,
                to,
                seconds,
                since,
            } => {
                let t = ((now - since) as f32 / seconds).min(1.);
                (from + (to - from) * Ease::OUT.at(t), t >= 1.)
            }
            Self::Thrown { since } => {
                let t = ((now - since) as f32 / EXIT_DURATION).min(1.);
                let opacity = keyframes(&[1., 1., 0.], &[0., 0.5, 1.], Ease::CSS_OUT, t);
                (opacity, t >= 1.)
            }
        }
    }
}

/// When the speed of a card is next measured. `motion` lets that and the animations queue up, and
/// what queued first runs first.
#[derive(Clone, Copy, PartialEq)]
enum Queued {
    No,
    BeforeMove,
    AfterMove,
}

struct Card {
    card: SwipeCard,
    depth: usize,
    /// How many cards were drawn with it.
    count: usize,
    present: bool,
    is_top: bool,
    x: MotionValue,
    y: MotionValue,
    fade: Option<Fade>,
    opacity: f32,
    /// 1 when grabbed on the top half, -1 on the bottom, so the card swings around the pointer like
    /// a held card instead of always the same way.
    grab: f32,
    tilt: f32,
    speed: f32,
    queued: Queued,
    rotate: MotionValue,
    skew: MotionValue,
}

impl Card {
    fn new(card: SwipeCard, now: f64) -> Self {
        Self {
            card,
            depth: 0,
            count: 0,
            present: true,
            is_top: false,
            x: MotionValue::new(0., now),
            y: MotionValue::new(0., now),
            fade: None,
            opacity: 1.,
            grab: 1.,
            tilt: 0.,
            speed: 0.,
            queued: Queued::No,
            rotate: MotionValue::new(0., now),
            skew: MotionValue::new(0., now),
        }
    }

    fn lean(&self, threshold: f32) -> f32 {
        (self.x.get().abs() / threshold).min(1.)
    }

    fn fade_to(&mut self, to: f32, seconds: f32, now: f64) {
        self.fade = Some(Fade::To {
            from: self.opacity,
            to,
            seconds,
            since: now,
        });
    }

    fn spring_to(&mut self, x: (f32, f32), y: (f32, f32), spring: Transition, now: f64) {
        self.x.animate(x.0, spring, now).with_velocity(x.1);
        self.y.animate(y.0, spring, now).with_velocity(y.1);
    }

    /// Something new moves it from now on, which queues up behind the measuring.
    fn queue_first(&mut self) {
        if self.queued == Queued::AfterMove {
            self.queued = Queued::BeforeMove;
        }
    }

    fn go_home(&mut self, x: f32, y: f32, reduce: bool, now: f64) {
        if reduce {
            self.x.set(0., now);
            self.y.set(0., now);
        } else {
            self.spring_to((0., x), (0., y), SPRING_BACK, now);
        }
    }

    fn measure(&mut self, now: f64, next: Queued) {
        self.speed = self.x.velocity(now);
        self.queued = if self.speed == 0. { Queued::No } else { next };
    }

    fn throw(&mut self, exit: &Exit, width: f32, now: f64) {
        let sign = exit.direction.sign();
        let (vx, vy) = exit.velocity;
        // A button press has no release speed: throw at a flick's speed with a little lift, as a
        // flicked card would leave.
        let x = sign * width * OFFSCREEN * 1.5;
        let vx = if vx == 0. { sign * 900. } else { vx };
        let lift = if vy == 0. { -width * 0.08 } else { vy * 0.12 };
        self.spring_to((x, vx), (self.y.get() + lift, vy), FLING, now);
        self.fade = Some(Fade::Thrown { since: now });
    }

    fn moves(&self) -> bool {
        self.x.is_moving()
            || self.y.is_moving()
            || self.fade.is_some()
            || self.queued != Queued::No
            || self.rotate.is_moving()
            || self.skew.is_moving()
    }
}

struct Exit {
    id: SharedString,
    direction: SwipeDirection,
    velocity: (f32, f32),
}

struct Drag {
    offset: Point<f32>,
    /// Where the card was when the drag began. `None` while it is only a press.
    origin: Option<(f32, f32)>,
    /// How fast it was let go, and when. It is dealt with a frame later.
    released: Option<((f32, f32), f64)>,
}

/// How to draw a card.
pub(super) struct Pose {
    pub card: SwipeCard,
    pub is_top: bool,
    pub scale: f32,
    pub drop: f32,
    pub x: f32,
    pub y: f32,
    pub rotate: f32,
    pub skew: f32,
    pub opacity: f32,
    /// How much of the stamp for a swipe to the left and to the right shows.
    pub stamps: [f32; 2],
}

#[derive(Default)]
pub(super) struct Deck {
    /// Swipes so far, when the caller doesn't keep them.
    pub own: Vec<SwipeDecision>,
    pub announcement: SharedString,
    cards: Vec<Card>,
    /// How far the top card has been dragged toward a swipe, 0 to 1. The cards behind move forward
    /// by it.
    lean: f32,
    /// Depth the stack still has to travel after a swipe, eased back to 0 so the cards behind glide
    /// forward instead of jumping a slot.
    catch_up: Option<MotionValue>,
    /// The card being swiped, how far the stack leaned then, and whether the caller knows.
    advance: Option<(SharedString, f32, bool)>,
    exits: Vec<Exit>,
    restoring: Option<SwipeDecision>,
    drag: Option<Drag>,
    last_frame: f64,
}

impl Deck {
    pub fn new(own: Vec<SwipeDecision>) -> Self {
        Self {
            own,
            ..Self::default()
        }
    }

    fn top(&mut self) -> Option<&mut Card> {
        self.cards.iter_mut().find(|card| card.is_top)
    }

    /// Takes hold of the top card. `above` says that it was on its upper half.
    pub fn press(&mut self, above: bool) {
        if let Some(top) = self.top() {
            top.grab = if above { 1. } else { -1. };
            self.drag = Some(Drag {
                offset: Point::default(),
                origin: None,
                released: None,
            });
        }
    }

    pub fn pull(&mut self, offset: Point<f32>) {
        if let Some(drag) = &mut self.drag {
            drag.offset = offset;
        }
    }

    pub fn release(&mut self, velocity: (f32, f32), now: f64) {
        match &mut self.drag {
            Some(drag) if drag.origin.is_some() => {
                drag.released = Some((velocity, now));
                if let Some(top) = self.top() {
                    top.queue_first();
                }
            }
            _ => self.drag = None,
        }
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Remembers how `id` leaves, for the render that no longer has it.
    pub fn swipe(&mut self, id: SharedString, direction: SwipeDirection, velocity: (f32, f32)) {
        self.advance = Some((id.clone(), self.lean, false));
        self.exits.retain(|exit| exit.id != id);
        self.exits.push(Exit {
            id,
            direction,
            velocity,
        });
        self.restoring = None;
        self.queue_anew();
    }

    /// React renders the cards again, and `motion` then measures after the move once more.
    fn queue_anew(&mut self) {
        for card in &mut self.cards {
            if card.queued == Queued::BeforeMove {
                card.queued = Queued::AfterMove;
            }
        }
    }

    /// The caller has been told of the swipe, so the next render has the answer.
    pub fn told(&mut self) {
        if let Some((.., told)) = &mut self.advance {
            *told = true;
        }
    }

    pub fn undo(&mut self, last: SwipeDecision) {
        self.exits.retain(|exit| exit.id != last.id);
        self.restoring = Some(last);
        self.queue_anew();
    }

    /// Moves everything on to `now`. Returns a swipe that ends with it.
    pub fn frame(
        &mut self,
        setup: Setup,
        now: f64,
    ) -> Option<(SharedString, SwipeDirection, (f32, f32))> {
        if now <= self.last_frame {
            return None;
        }
        self.last_frame = now;
        if let Some(catch_up) = &mut self.catch_up {
            catch_up.step(now);
        }
        for card in &mut self.cards {
            let measured = card.queued == Queued::BeforeMove;
            if measured {
                card.measure(now, Queued::BeforeMove);
            }
            card.y.step(now);
            let was = card.x.get();
            card.x.step(now);
            if let Some(drag) = self.drag.as_mut().filter(|_| card.is_top) {
                if drag.origin.is_none() && drag.offset.x.hypot(drag.offset.y) >= DRAG_START {
                    drag.origin = Some((card.x.get(), card.y.get()));
                    card.x.stop();
                    card.y.stop();
                    card.queue_first();
                }
                match (drag.origin, drag.released) {
                    // It stays where it was let go for a frame.
                    (Some(_), Some(_)) => {
                        card.x.set(card.x.get(), now);
                    }
                    (Some((x, y)), None) => {
                        card.y.set(y + drag.offset.y, now);
                        card.x.set(x + drag.offset.x, now);
                    }
                    _ => {}
                }
            }
            let changed = card.x.get() != was;
            if changed {
                card.tilt =
                    (card.x.get() * ROTATE_PER_PX * card.grab).clamp(-MAX_ROTATE, MAX_ROTATE);
                if card.is_top {
                    self.lean = card.lean(setup.threshold);
                }
            }
            if !measured && (changed || card.queued == Queued::AfterMove) {
                card.measure(now, Queued::AfterMove);
            }
            if setup.reduce {
                card.rotate.jump(0., now);
                card.skew.jump(0., now);
            } else {
                let pull = (card.speed / SHEAR_SPEED).clamp(-1., 1.);
                card.rotate.follow(card.tilt, WOBBLE, now);
                card.skew.follow(-pull * MAX_SHEAR * card.grab, WOBBLE, now);
            }
            if let Some(fade) = card.fade {
                let (opacity, done) = fade.at(now);
                card.opacity = opacity;
                if done {
                    card.fade = None;
                }
            }
        }
        self.cards
            .retain(|card| card.present || card.fade.is_some());

        let (velocity, _) = self.drag.as_ref()?.released.filter(|(_, at)| now > *at)?;
        self.drag = None;
        let top = self.top()?;
        let x = top.x.get();
        let direction = if x > setup.threshold
            || (velocity.0 > FLICK_VELOCITY && x > FLICK_DISTANCE)
        {
            SwipeDirection::Right
        } else if x < -setup.threshold || (velocity.0 < -FLICK_VELOCITY && x < -FLICK_DISTANCE) {
            SwipeDirection::Left
        } else {
            top.go_home(velocity.0, velocity.1, setup.reduce, now);
            return None;
        };
        Some((top.card.id.clone(), direction, velocity))
    }

    /// Takes over the cards that show now, top one first. The others leave.
    pub fn show(&mut self, shown: &[SwipeCard], setup: Setup, now: f64) {
        let first = self.catch_up.is_none();
        let reduce = setup.reduce;
        let mut left: Vec<Card> = std::mem::take(&mut self.cards);
        let mut stack = Vec::with_capacity(shown.len());
        for (depth, card) in shown.iter().enumerate() {
            let known = left.iter().position(|known| known.card.id == card.id);
            let is_top = depth == 0;
            let mut entry = match known {
                Some(at) => {
                    let mut entry = left.remove(at);
                    entry.card = card.clone();
                    if !entry.present {
                        entry.present = true;
                        let (x, y) = (entry.x.velocity(now), entry.y.velocity(now));
                        entry.go_home(x, y, reduce, now);
                        entry.fade_to(1., 0.2, now);
                    }
                    if is_top && !entry.is_top {
                        self.lean = entry.lean(setup.threshold);
                    }
                    if !is_top && entry.is_top && self.drag.take().is_some() {
                        // Another card came on top of the one in hand.
                        entry.go_home(0., 0., reduce, now);
                    }
                    entry
                }
                None => {
                    let mut entry = Card::new(card.clone(), now);
                    let from = self.restoring.as_ref().filter(|last| last.id == card.id);
                    if let Some(last) = from.filter(|_| !reduce) {
                        let x = last.direction.sign() * setup.width * OFFSCREEN;
                        entry.x.set(x, now);
                        entry.queued = Queued::BeforeMove;
                        entry.tilt = (x * ROTATE_PER_PX).clamp(-MAX_ROTATE, MAX_ROTATE);
                        entry.x.animate(0., SPRING_BACK, now).with_velocity(0.);
                        entry.opacity = 0.;
                        entry.fade_to(1., EXIT_DURATION, now);
                        if is_top {
                            self.lean = 1.;
                        }
                    } else if from.is_some() || !first {
                        entry.opacity = 0.;
                        entry.fade_to(1., 0.2, now);
                    }
                    entry
                }
            };
            (entry.depth, entry.count, entry.is_top) = (depth, shown.len(), is_top);
            stack.push(entry);
        }

        let catch_up = self
            .catch_up
            .get_or_insert_with(|| MotionValue::new(0., now));
        if let Some((id, leaned, told)) = self.advance.take() {
            let kept = stack.iter_mut().find(|card| card.card.id == id);
            if let Some(kept) = kept {
                if !told {
                    self.advance = Some((id, leaned, told));
                } else {
                    // The caller, who keeps the swipes, didn't take this one.
                    let (x, y) = (kept.x.velocity(now), kept.y.velocity(now));
                    kept.go_home(x, y, reduce, now);
                }
            } else {
                // Every card moved up a slot; start them where they were drawn.
                let start = catch_up.get() + leaned - 1.;
                catch_up.set(start.max(-(setup.visible as f32)), now);
                self.lean = 0.;
                if reduce {
                    catch_up.set(0., now);
                } else {
                    catch_up.animate(0., SPRING_LAYOUT, now);
                }
            }
        }

        for card in &mut left {
            if !card.present {
                continue;
            }
            card.present = false;
            if card.is_top {
                self.drag = None;
            }
            card.is_top = false;
            match self.exits.iter().find(|exit| exit.id == card.card.id) {
                Some(exit) if !reduce => card.throw(exit, setup.width, now),
                _ => card.fade_to(0., 0.15, now),
            }
        }
        if reduce && let Some(top) = stack.first() {
            // It jumped home, between two frames.
            self.lean = top.lean(setup.threshold);
        }
        // Those that leave come before the ones they covered.
        left.append(&mut stack);
        self.cards = left;
    }

    pub fn moves(&self) -> bool {
        self.drag.is_some()
            || self.catch_up.as_ref().is_some_and(MotionValue::is_moving)
            || self.cards.iter().any(Card::moves)
    }

    /// The cards from back to front.
    pub fn poses(&self, setup: Setup) -> Vec<Pose> {
        let mut cards: Vec<&Card> = self.cards.iter().collect();
        cards.sort_by_key(|card| {
            if card.present {
                card.count - card.depth
            } else {
                card.count + 1
            }
        });
        let catch_up = self.catch_up.as_ref().map_or(0., MotionValue::get);
        let pose = |card: &Card| {
            let depth = if card.present {
                (card.depth as f32 - self.lean - catch_up).max(0.)
            } else {
                0.
            };
            let (x, y) = (card.x.get(), card.y.get());
            let stamp = |x: f32| {
                let start = setup.threshold * 0.25;
                ((x - start) / (setup.threshold - start)).clamp(0., 1.)
            };
            Pose {
                card: card.card.clone(),
                is_top: card.is_top,
                scale: 1. - depth * DEPTH_SCALE,
                drop: depth * DEPTH_OFFSET,
                x,
                y: if setup.reduce { y } else { rubber(y) },
                rotate: card.rotate.get(),
                skew: card.skew.get(),
                opacity: card.opacity,
                stamps: [stamp(-x), stamp(x)],
            }
        };
        cards.into_iter().map(pose).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{IntoElement, div, point};

    const SETUP: Setup = Setup {
        threshold: 110.,
        visible: 2,
        reduce: false,
        width: 240.,
    };
    const FRAME: f64 = 0.016;

    fn cards(ids: &[&'static str]) -> Vec<SwipeCard> {
        let card = |id: &&'static str| SwipeCard::new(*id, *id, |_, _| div().into_any_element());
        ids.iter().map(card).collect()
    }

    struct Table {
        deck: Deck,
        now: f64,
    }

    impl Table {
        fn new(ids: &[&'static str]) -> Self {
            let mut deck = Deck::default();
            deck.show(&cards(ids), SETUP, 0.);
            Self { deck, now: 0. }
        }

        fn frames(&mut self, count: usize) -> Option<(SharedString, SwipeDirection, (f32, f32))> {
            (0..count).fold(None, |swipe, _| {
                self.now += FRAME;
                self.deck.frame(SETUP, self.now).or(swipe)
            })
        }

        fn drag(&mut self, x: f32, velocity: f32) -> Option<SwipeDirection> {
            self.deck.press(true);
            self.deck.pull(point(x, 0.));
            self.frames(3);
            self.deck.release((velocity, 0.), self.now);
            self.frames(1).map(|(_, direction, _)| direction)
        }

        fn x(&mut self) -> f32 {
            self.deck.top().unwrap().x.get()
        }
    }

    #[test]
    fn far_or_fast_enough_swipes() {
        let drag = |x, velocity| Table::new(&["a", "b"]).drag(x, velocity);
        assert_eq!(drag(111., 0.), Some(SwipeDirection::Right));
        assert_eq!(drag(-111., 0.), Some(SwipeDirection::Left));
        assert_eq!(drag(109., 0.), None);
        assert_eq!(drag(31., 601.), Some(SwipeDirection::Right));
        assert_eq!(drag(29., 601.), None);
        assert_eq!(drag(31., -601.), None);
    }

    #[test]
    fn a_card_let_go_early_springs_home() {
        let mut table = Table::new(&["a", "b"]);
        table.drag(60., 0.);
        assert_eq!(table.x(), 60.);
        table.frames(8);
        assert!(table.x() < 30.);
        // A press alone doesn't stop it, a drag takes over from where it is.
        table.deck.press(true);
        let pressed = table.x();
        table.frames(1);
        assert!(table.x() < pressed);
        let caught = table.x();
        table.deck.pull(point(10., 0.));
        table.frames(1);
        assert!((table.x() - caught - 10.).abs() < 10.);
        let held = table.x();
        table.frames(5);
        assert_eq!(table.x(), held);
        table.deck.release((0., 0.), table.now);
        table.frames(200);
        assert_eq!(table.x(), 0.);
        assert!(!table.deck.moves());
    }

    #[test]
    fn with_reduced_motion_the_others_go_back_too() {
        let mut table = Table::new(&["a", "b"]);
        let setup = Setup {
            reduce: true,
            ..SETUP
        };
        table.deck.press(true);
        table.deck.pull(point(60., 0.));
        table.now += FRAME;
        table.deck.frame(setup, table.now);
        assert!(table.deck.poses(setup)[0].drop < 6.);
        table.deck.release((0., 0.), table.now);
        table.now += FRAME;
        table.deck.frame(setup, table.now);
        table.deck.show(&cards(&["a", "b"]), setup, table.now);
        let poses = table.deck.poses(setup);
        assert_eq!((poses[0].drop, poses[1].x), (DEPTH_OFFSET, 0.));
    }

    #[test]
    fn a_swipe_moves_the_others_up_without_a_jump() {
        let mut table = Table::new(&["a", "b"]);
        table.drag(60., 0.);
        let before = table.deck.poses(SETUP)[0].drop;
        table
            .deck
            .swipe("a".into(), SwipeDirection::Right, (500., 0.));
        table.deck.show(&cards(&["b", "c"]), SETUP, table.now);
        let poses = table.deck.poses(SETUP);
        let ids: Vec<_> = poses.iter().map(|pose| pose.card.id.as_ref()).collect();
        assert_eq!(ids, ["c", "b", "a"]);
        assert!((poses[1].drop - before).abs() < 1e-3);
        table.frames(20);
        assert_eq!(table.deck.poses(SETUP).len(), 2);
        table.frames(200);
        assert_eq!(table.deck.poses(SETUP)[1].drop, 0.);
    }

    #[test]
    fn undo_catches_a_card_in_flight_and_brings_back_one_that_left() {
        let mut table = Table::new(&["a", "b"]);
        let last = SwipeDecision::new("a", SwipeDirection::Left);
        for frames in [5, 60] {
            table.deck.swipe("a".into(), SwipeDirection::Left, (0., 0.));
            table.deck.show(&cards(&["b"]), SETUP, table.now);
            table.frames(frames);
            table.deck.undo(last.clone());
            table.deck.show(&cards(&["a", "b"]), SETUP, table.now);
            assert!(table.x() < -30.);
            table.frames(200);
            assert_eq!(table.x(), 0.);
            assert_eq!(table.deck.poses(SETUP)[1].opacity, 1.);
        }
    }

    #[test]
    fn a_swipe_the_caller_refuses_springs_back() {
        let mut table = Table::new(&["a", "b"]);
        table.drag(200., 0.);
        table
            .deck
            .swipe("a".into(), SwipeDirection::Right, (0., 0.));
        table.deck.show(&cards(&["a", "b"]), SETUP, table.now);
        table.frames(5);
        assert_eq!(table.x(), 200.);
        table.deck.told();
        table.deck.show(&cards(&["a", "b"]), SETUP, table.now);
        table.frames(200);
        assert_eq!(table.x(), 0.);
    }
}
