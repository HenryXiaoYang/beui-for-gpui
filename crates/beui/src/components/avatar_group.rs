//! Avatars, alone and in a group that fans apart under the pointer.

use crate::{
    Transform,
    format::NumberFormat,
    interaction::focus_visible,
    prelude::*,
    shared::rows::{Rows, Shift, gliding},
    tooltip::{Tooltip, TooltipProvider},
};
use gpui::{CursorStyle, Entity, ImageSource, ObjectFit, Role};
use std::{rc::Rc, time::Duration};

/// Someone in an [`AvatarGroup`].
#[derive(Clone)]
pub struct AvatarGroupMember {
    id: SharedString,
    name: SharedString,
    src: Option<ImageSource>,
}

impl AvatarGroupMember {
    /// `id` tells them from the others. The name shows in the tooltip, and as initials.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            src: None,
        }
    }

    /// Their picture. Initials show without one, or if it can't be loaded.
    pub fn src(mut self, src: impl Into<ImageSource>) -> Self {
        self.src = Some(src.into());
        self
    }
}

/// How large an avatar is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    /// 28px.
    Sm,
    /// 36px.
    #[default]
    Md,
    /// 44px.
    Lg,
}

impl AvatarSize {
    fn px(self) -> f32 {
        match self {
            Self::Sm => 28.,
            Self::Md => 36.,
            Self::Lg => 44.,
        }
    }

    fn text<T: Styled>(self, element: T) -> T {
        match self {
            Self::Sm => element.type_ratio(11.),
            Self::Md => element.type_xs(),
            Self::Lg => element.type_sm(),
        }
    }
}

/// The first letters of the first and last name, or the first two of a single one.
fn initials(name: &str) -> String {
    let mut parts = name.split_whitespace();
    let first = parts.next().unwrap_or("?");
    let letters: String = match parts.next_back() {
        Some(last) => first.chars().take(1).chain(last.chars().take(1)).collect(),
        None => first.chars().take(2).collect(),
    };
    letters.to_uppercase()
}

/// A round picture of someone, or their initials without one or if it can't be loaded.
///
/// ```
/// # use beui::{avatar_group::{Avatar, AvatarSize}, prelude::*};
/// Avatar::new("maya", "Maya Chen").size(AvatarSize::Lg);
/// ```
#[derive(IntoElement)]
pub struct Avatar {
    id: ElementId,
    name: SharedString,
    src: Option<ImageSource>,
    size: AvatarSize,
    style: StyleRefinement,
}

impl Avatar {
    /// `name` is read out, and shows as initials.
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            src: None,
            size: AvatarSize::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The picture, cut to a circle. Initials show without one, or if it can't be loaded.
    pub fn src(mut self, src: impl Into<ImageSource>) -> Self {
        self.src = Some(src.into());
        self
    }

    /// Its diameter, [`AvatarSize::Md`] by default.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }
}

impl Styled for Avatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let letters = SharedString::from(initials(&self.name));
        let letters = move || {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(text(letters.clone()).nowrap())
                .into_any_element()
        };
        let face = match self.src {
            Some(src) => gpui::img(src)
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .with_fallback(letters)
                .into_any_element(),
            None => letters(),
        };
        let mut avatar = self
            .size
            .text(div())
            .id(self.id)
            .size(px(self.size.px()))
            .rounded_full()
            .bg(theme.card)
            .medium()
            .text_color(theme.muted_foreground)
            .role(Role::Image)
            .aria_label(self.name)
            .child(face);
        avatar.style().refine(&self.style);
        rimmed(avatar, theme.background)
    }
}

/// Tailwind's `ring-2` around something round and opaque.
fn rimmed(child: impl IntoElement, color: Hsla) -> gpui::Div {
    div()
        .relative()
        .flex_none()
        .child(div().absolute().inset(px(-2.)).rounded_full().bg(color))
        .child(child)
}

/// What an [`AvatarGroup`] says, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct AvatarGroupLabels {
    /// Name of the group for screen readers when it has no `aria_label`, "Members" by default.
    pub label: SharedString,
    /// Name of the count for screen readers while all show, "Show fewer members" by default.
    pub show_fewer: SharedString,
    /// Name of the count for screen readers while some are hidden, "Show {count} more members" by
    /// default.
    pub show_more: SharedString,
}

impl Default for AvatarGroupLabels {
    fn default() -> Self {
        Self {
            label: "Members".into(),
            show_fewer: "Show fewer members".into(),
            show_more: "Show {count} more members".into(),
        }
    }
}

type OnExpandedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Overlapping avatars that part around the one under the pointer, which rises and shows its name.
/// Those that don't fit are behind a count, which brings them all out when it is pressed.
///
/// ```
/// # use beui::{avatar_group::{AvatarGroup, AvatarGroupMember}, prelude::*};
/// let members = ["Maya Chen", "Leo Hart"].map(|name| AvatarGroupMember::new(name, name));
/// AvatarGroup::new("members", members).max(4).aria_label("Project members");
/// ```
#[derive(IntoElement)]
pub struct AvatarGroup {
    id: ElementId,
    members: Vec<AvatarGroupMember>,
    max: usize,
    size: AvatarSize,
    expanded: Option<bool>,
    default_expanded: bool,
    on_expanded_change: Option<OnExpandedChange>,
    label: Option<SharedString>,
    labels: AvatarGroupLabels,
    style: StyleRefinement,
}

impl AvatarGroup {
    /// The ids of `members` must differ.
    pub fn new(
        id: impl Into<ElementId>,
        members: impl IntoIterator<Item = AvatarGroupMember>,
    ) -> Self {
        Self {
            id: id.into(),
            members: members.into_iter().collect(),
            max: 4,
            size: AvatarSize::default(),
            expanded: None,
            default_expanded: false,
            on_expanded_change: None,
            label: None,
            labels: AvatarGroupLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// How many show before the rest becomes a count. 4 by default, and at least 1.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// The diameter of the avatars and the count, [`AvatarSize::Md`] by default.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Makes it controlled: all members show exactly while this is `true`.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Whether all members show at first.
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// Called when the count is pressed, with whether all members show then.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }

    /// Names the group, such as "Project members".
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces all texts.
    pub fn labels(mut self, labels: AvatarGroupLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for AvatarGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the pointer is over. The count is the slot after the last avatar.
#[derive(Default)]
struct Hover {
    slot: Option<usize>,
    /// The slot whose avatar is under the pointer right now, which may stick out of the group.
    on: Option<usize>,
    inside: bool,
}

impl Hover {
    fn avatar(&mut self, slot: usize, hovered: bool) {
        if hovered {
            (self.on, self.slot) = (Some(slot), Some(slot));
        } else if self.on == Some(slot) {
            self.on = None;
            self.group(self.inside);
        }
    }

    /// GPUI doesn't say that the pointer has left an avatar that is gone.
    fn keep(&mut self, slots: usize) {
        if let Some(gone) = self.on.filter(|on| *on >= slots) {
            self.avatar(gone, false);
        }
    }

    fn group(&mut self, inside: bool) {
        self.inside = inside;
        if !inside && self.on.is_none() {
            self.slot = None;
        }
    }
}

/// Where a slot is.
#[derive(Clone, Copy)]
struct Spot {
    slot: usize,
    /// How far it makes way, and whether it is the one that is made way for.
    x: f32,
    raised: bool,
    /// Whether it has a picture.
    tall: bool,
    /// Whether it has come in since the group appeared, and whether it is on its way out.
    new: bool,
    leaving: bool,
}

/// beUI's pictures stand on a line of text, whose descenders are this much space below them. So
/// they sit 3.25px higher than initials and the count.
const BELOW: f32 = 6.5;

/// Those before the hovered one move back and those after it on, so that it shows in full while
/// the group stays in place.
fn spot(slot: usize, hovered: Option<usize>, push: f32) -> Spot {
    let x = match hovered {
        Some(hovered) if slot < hovered => -push,
        Some(hovered) if slot > hovered => push,
        _ => 0.,
    };
    Spot {
        slot,
        x,
        raised: hovered == Some(slot),
        tall: false,
        new: false,
        leaving: false,
    }
}

const ENTER: Transition = Transition::tween(0.18, Ease::OUT);
const LEAVE: Transition = Transition::tween(0.14, Ease::OUT);
const TURN: Transition = Transition::tween(0.16, Ease::OUT);

impl RenderOnce for AvatarGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_expanded = self.default_expanded;
            let own = window.use_keyed_state("expanded", cx, |_, _| default_expanded);
            let expanded = self.expanded.unwrap_or(*own.read(cx));
            let hover = window.use_keyed_state("hover", cx, |_, _| Hover::default());

            let limit = self.max.max(1);
            let overflow = self.members.len().saturating_sub(limit);
            let visible = match expanded {
                true => self.members.as_slice(),
                false => &self.members[..limit.min(self.members.len())],
            };
            let size = self.size.px();
            let overlap = (size / 3.).round();
            let push = (overlap * 0.75).round();
            let slots = visible.len() + usize::from(overflow > 0);
            hover.update(cx, |hover, _| hover.keep(slots));
            let hovered = hover.read(cx).slot.filter(|_| !reduce);
            let pictured = |member: &AvatarGroupMember| member.src.is_some();
            let height = match visible.iter().any(pictured) {
                true => size + BELOW,
                false => size,
            };
            let width = size + slots.saturating_sub(1) as f32 * (size - overlap);

            let rows = window.use_keyed_state("rows", cx, |_, _| Rows::hugging());
            let stage = Stage {
                size,
                height,
                step: size - overlap,
                rows: (!reduce).then(|| rows.clone()),
                hover: hover.clone(),
            };
            // Those that leave stay where they were until they are gone.
            let last = window.use_keyed_state("last", cx, |_, _| Vec::<(usize, _)>::new());
            let keys: Vec<_> = visible.iter().map(|member| member.id.clone()).collect();
            let present =
                motion::presence_list("present", &keys, Transition::NONE, LEAVE, window, cx);
            let shown: Vec<_> = present
                .iter()
                .filter_map(|item| {
                    let known = |member: &AvatarGroupMember| member.id == item.key;
                    let place = visible.iter().position(known);
                    let (slot, member) = match place {
                        Some(slot) => (slot, visible[slot].clone()),
                        None => {
                            let last = last.read(cx).iter();
                            last.clone().find(|(_, member)| known(member))?.clone()
                        }
                    };
                    Some((slot, member, item.presence.open, item.initial))
                })
                .collect();
            last.update(cx, |last, _| {
                let shown = shown.iter();
                *last = shown
                    .map(|(slot, member, ..)| (*slot, member.clone()))
                    .collect();
            });

            let mut items = Vec::with_capacity(slots);
            let (mut front, mut leaving) = (None, Vec::new());
            for (slot, member, open, initial) in shown {
                let spot = spot(slot, hovered.filter(|_| open), push);
                let item = window.with_id(ElementId::from(member.id.clone()), |window| {
                    let from = if initial { 1. } else { 0. };
                    let (to, fade, grow) = match open {
                        true => (1., ENTER, motion::SPRING_LAYOUT),
                        false => (0., LEAVE, LEAVE),
                    };
                    let opacity = animated_from("opacity", from, to, fade, window, cx);
                    let scale = |shown: f32| if reduce { 1. } else { 0.6 + 0.4 * shown };
                    let grown = animated_from("grown", scale(from), scale(to), grow, window, cx);
                    let spot = Spot {
                        tall: member.src.is_some(),
                        new: !initial,
                        leaving: !open,
                        ..spot
                    };
                    let mut avatar = Avatar::new("avatar", member.name.clone()).size(self.size);
                    avatar.src = member.src;
                    let (avatar, sticks_out) = stage.fan(spot, true, avatar, window, cx);
                    let avatar = Tooltip::new("name")
                        .side_offset(px(8. + sticks_out))
                        .disabled(!open)
                        .label(member.name)
                        .child(avatar);
                    stage.place(&member.id, spot, avatar, opacity, grown)
                });
                match (spot.raised, open) {
                    (true, _) => front = Some(item),
                    // Those that leave from beyond the count's new place are above it.
                    (_, false) if slot > visible.len() => leaving.push(item),
                    _ => items.push(item),
                }
            }
            let more = (overflow > 0).then(|| {
                let spot = spot(visible.len(), hovered, push);
                let count = Count {
                    size: self.size,
                    overflow,
                    expanded,
                };
                let controlled = self.expanded.is_some();
                let (own, on_change) = (own.clone(), self.on_expanded_change.clone());
                let toggle = move |window: &mut Window, cx: &mut App| {
                    if !controlled {
                        own.update(cx, |own, cx| {
                            *own = !expanded;
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(!expanded, window, cx);
                    }
                };
                window.with_id("more", |window| {
                    let button = count.button(&self.labels, toggle, window, cx);
                    let (button, _) = stage.fan(spot, false, button, window, cx);
                    // No member has an empty id.
                    stage.place(&SharedString::default(), spot, button, 1., 1.)
                })
            });

            let list = div()
                .id("list")
                .role(Role::List)
                .aria_label(self.label.unwrap_or(self.labels.label))
                .relative()
                .w(px(width))
                .h(px(height))
                .when(slots == 0, |this| this.w_0())
                .child(Rows::probe(&rows))
                .children(items)
                .children(more)
                .children(leaving)
                .children(front);
            let mut root = div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .child(list)
                .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                .on_hover(move |inside, _, cx| {
                    hover.update(cx, |hover, cx| {
                        hover.group(*inside);
                        cx.notify();
                    });
                });
            root.style().refine(&self.style);
            TooltipProvider::new(root).skip_delay(Duration::from_millis(400))
        })
    }
}

/// What the slots of a group have in common.
struct Stage {
    size: f32,
    height: f32,
    /// From one slot to the next.
    step: f32,
    rows: Option<Entity<Rows>>,
    hover: Entity<Hover>,
}

impl Stage {
    fn tall(&self, spot: Spot) -> f32 {
        self.size + if spot.tall { BELOW } else { 0. }
    }

    /// Puts a slot in its place, or on its way there.
    fn place(
        &self,
        key: &SharedString,
        spot: Spot,
        child: impl IntoElement,
        opacity: f32,
        scale: f32,
    ) -> AnyElement {
        // `motion` takes a leaving item out of the row by its left edge, which its negative margin
        // moves once more.
        let pulled = if spot.leaving && spot.slot > 0 {
            self.size - self.step
        } else {
            0.
        };
        let left = spot.slot as f32 * self.step - pulled;
        let item = div()
            .id(key.clone())
            .role(Role::ListItem)
            .absolute()
            .top(px((self.height - self.tall(spot)) / 2.))
            .left(px(left))
            .w(px(self.size))
            .h(px(self.tall(spot)))
            .child(child);
        gliding(
            effect(item).opacity(opacity),
            self.rows.clone(),
            key,
            motion::SPRING_LAYOUT,
            Shift::new(0., scale),
        )
        .into_any_element()
    }

    /// Lets a slot make way for the hovered one, or rise if it is that and `rises`.
    /// Also returns how far its top is above that of its box.
    fn fan(
        &self,
        spot: Spot,
        rises: bool,
        child: impl IntoElement,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::Stateful<gpui::Div>, f32) {
        let (y, scale) = if spot.raised && rises {
            (-3., 1.06)
        } else {
            (0., 1.)
        };
        let spring = motion::SPRING_LAYOUT;
        let mut moved = |id, rest: f32, to: f32| {
            let from = if spot.new { rest } else { to };
            animated_from(id, from, to, spring, window, cx)
        };
        let x = moved("x", 0., spot.x);
        let y = moved("y", 0., y);
        let scale = moved("scale", 1., scale);
        // It really moves, for the pointer and the tooltip. What is left of a pixel is for show.
        let device = window.scale_factor();
        let whole = |by: f32| (by * device).round() / device;
        let (left, top) = (whole(x), whole(y));
        let hover = self.hover.clone();
        let fan = div()
            .id("fan")
            .debug_selector(|| format!("slot {}", spot.slot))
            .relative()
            .left(px(left))
            .top(px(top))
            .w(px(self.size))
            .h(px(self.tall(spot)))
            .rounded_full()
            // Only the uppermost of those that overlap is under the pointer.
            .block_mouse_except_scroll()
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |hover, cx| {
                    hover.avatar(spot.slot, *hovered);
                    cx.notify();
                });
            })
            .child(
                effect(div().size_full().child(child))
                    .transform(Transform::new().translate(x - left, y - top).scale(scale)),
            );
        (fan, self.tall(spot) * (scale - 1.) / 2.)
    }
}

/// The button with the number of members that don't show.
struct Count {
    size: AvatarSize,
    overflow: usize,
    expanded: bool,
}

impl Count {
    fn button(
        &self,
        labels: &AvatarGroupLabels,
        toggle: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let count = NumberFormat::new().format(self.overflow as f64);
        let label = match self.expanded {
            true => labels.show_fewer.clone(),
            false => labels.show_more.replace("{count}", &count).into(),
        };
        let pointer = pointer("pointer", window, cx);
        let held = pointer.pressed && !reduce;
        let scale = if held { 0.92 } else { 1. };
        let scale = animated("press", scale, motion::SPRING_PRESS, window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_index(0).tab_stop(true);
        let ringed = focus_visible("ring", &focus, window, cx);

        let keys = [self.expanded];
        let faces = motion::presence_list("faces", &keys, TURN, TURN, window, cx);
        let moving = faces.len() > 1 || faces.iter().any(|face| face.presence.progress != 1.);
        let faces = faces.into_iter().map(|face| {
            let shown = if face.initial && face.presence.open {
                1.
            } else {
                face.presence.progress
            };
            // The minus comes and goes above, and the count too.
            let away = if face.key { 8. } else { -8. };
            let away = if face.presence.open { away } else { -away };
            let y = if reduce { 0. } else { away * (1. - shown) };
            let words = match face.key {
                true => "−".into(),
                false => format!("+{count}"),
            };
            effect(
                div()
                    .cover()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(text(words).tabular().nowrap()),
            )
            .transform(Transform::new().translate(0., y))
            .opacity(shown)
        });
        let faces = div().size_full().children(faces);
        let size = self.size.px();
        let button = self
            .size
            .text(div())
            .id("button")
            .relative()
            .size(px(size))
            .rounded_full()
            .bg(theme.muted)
            .medium()
            .text_color(theme.foreground)
            .role(Role::Button)
            .aria_label(label)
            .aria_expanded(self.expanded)
            .cursor(CursorStyle::PointingHand)
            .track_focus(&focus)
            .when(ringed, |this| {
                this.child(box_shadow(px(size / 2.), [ring(2., theme.ring)]))
            })
            .child(match moving {
                true => effect(faces)
                    .rounded(px(size / 2.))
                    .clip()
                    .into_any_element(),
                false => faces.into_any_element(),
            })
            .on_click(move |_, window, cx| toggle(window, cx));
        let rim = match ringed {
            true => gpui::transparent_black(),
            false => theme.background,
        };
        effect(rimmed(pointer.track(button), rim))
            .transform(Transform::new().scale(scale))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Global, Modifiers, Render, TestAppContext, VisualTestContext};

    /// The members, whether the group is controlled, and what it reports.
    struct Log(usize, Option<bool>, Vec<bool>);

    impl Global for Log {}

    struct Stage;

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let Log(count, expanded, _) = *cx.global::<Log>();
            let members = (0..count).map(|nth| AvatarGroupMember::new(nth.to_string(), "A B"));
            let mut group = AvatarGroup::new("group", members)
                .max(2)
                .on_expanded_change(|expanded, _, cx| cx.global_mut::<Log>().2.push(expanded));
            group.expanded = expanded;
            crate::interaction::browser_focus(div().size_full().child(group), window, cx)
        }
    }

    fn stage(
        count: usize,
        expanded: Option<bool>,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_global(Log(count, expanded, Vec::new()));
        });
        cx.add_window_view(|_, _| Stage).1
    }

    fn frames(cx: &mut VisualTestContext, count: usize) {
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn the_count_brings_out_the_rest(cx: &mut TestAppContext) {
        let cx = stage(5, None, cx);
        // The third slot, and then the sixth. Clicked again before it has come to rest.
        let slot = |nth: f32| point(px(18. + nth * 24.), px(18.));
        cx.simulate_click(slot(2.), Modifiers::default());
        frames(cx, 60);
        cx.simulate_click(slot(5.), Modifiers::default());
        frames(cx, 3);
        cx.simulate_keystrokes("space");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        frames(cx, 60);
        assert_eq!(
            cx.update(|_, cx| cx.global::<Log>().2.clone()),
            [true, false, true]
        );
    }

    #[gpui::test]
    fn a_controlled_group_only_asks(cx: &mut TestAppContext) {
        let cx = stage(3, Some(true), cx);
        for _ in 0..2 {
            cx.simulate_click(point(px(90.), px(18.)), Modifiers::default());
            frames(cx, 2);
        }
        assert_eq!(
            cx.update(|_, cx| cx.global::<Log>().2.clone()),
            [false, false]
        );
        // Nobody, and nobody left out.
        for count in [0, 1, 2] {
            cx.update(|window, cx| {
                cx.global_mut::<Log>().0 = count;
                window.refresh();
            });
            frames(cx, 20);
        }
    }

    #[gpui::test]
    fn the_group_closes_when_what_was_hovered_is_gone(cx: &mut TestAppContext) {
        let cx = stage(6, None, cx);
        let slot = |nth: f32| point(px(18. + nth * 24.), px(18.));
        frames(cx, 1);
        let rest = cx.debug_bounds("slot 0").unwrap();
        cx.simulate_click(slot(2.), Modifiers::default());
        frames(cx, 60);
        cx.simulate_mouse_move(slot(5.), None, Modifiers::default());
        frames(cx, 60);
        assert!(cx.debug_bounds("slot 0").unwrap().origin.x < rest.origin.x);
        // The count has the focus since it was clicked.
        cx.simulate_keystrokes("space");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        frames(cx, 60);
        cx.simulate_mouse_move(point(px(400.), px(300.)), None, Modifiers::default());
        frames(cx, 60);
        assert_eq!(cx.debug_bounds("slot 0").unwrap(), rest);
    }

    struct Namesakes;

    impl Render for Namesakes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().children([0, 1].map(|nth| Avatar::new(nth, "Maya Chen")))
        }
    }

    #[gpui::test]
    fn people_may_share_a_name(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Namesakes);
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let tree = cx.update(|window, _| window.debug_a11y_tree_json());
        assert_eq!(tree.unwrap().matches("Maya Chen").count(), 2);
    }

    #[test]
    fn initials_come_from_the_first_and_last_name() {
        for (name, letters) in [
            ("Maya Chen", "MC"),
            ("  ana maria de souza ", "AS"),
            ("Zoë", "ZO"),
            ("é", "É"),
            ("", "?"),
        ] {
            assert_eq!(initials(name), letters);
        }
    }

    #[test]
    fn avatars_make_way_for_the_hovered_one() {
        let row = |hovered| [0, 1, 2].map(|slot| spot(slot, hovered, 11.).x);
        assert_eq!(row(None), [0.; 3]);
        assert_eq!(row(Some(1)), [-11., 0., 11.]);
        assert!(spot(1, Some(1), 11.).raised);
    }

    #[test]
    fn a_hover_ends_outside_the_group_and_its_avatars() {
        let mut hover = Hover::default();
        hover.group(true);
        hover.avatar(1, true);
        // Over to the next one, in either order.
        hover.avatar(2, true);
        hover.avatar(1, false);
        assert_eq!(hover.slot, Some(2));
        // On the part of it that sticks out.
        hover.group(false);
        assert_eq!(hover.slot, Some(2));
        hover.avatar(2, false);
        assert_eq!(hover.slot, None);
        // Between two avatars.
        hover.group(true);
        hover.avatar(0, true);
        hover.avatar(0, false);
        assert_eq!(hover.slot, Some(0));
    }
}
