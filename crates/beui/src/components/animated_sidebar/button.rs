//! The buttons in a sidebar's menus.

use super::context::{AnimatedSidebarContext, State};
use crate::{
    interaction::{PointerTracker, focus_visible},
    motion::Animatable as _,
    prelude::*,
};
use gpui::{
    AbsoluteLength, Bounds, CursorStyle, FocusHandle, Role, Stateful, WeakEntity,
    accesskit::AriaCurrent,
};

type OnSelect = Box<dyn Fn(&mut Window, &mut App)>;

/// What both kinds of button are made of.
struct Item {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    href: Option<SharedString>,
    active: bool,
    disabled: bool,
    close_on_select: Option<bool>,
    on_select: Option<OnSelect>,
    style: StyleRefinement,
}

impl Item {
    fn new(id: ElementId, label: SharedString) -> Self {
        Self {
            id,
            label,
            icon: None,
            href: None,
            active: false,
            disabled: false,
            close_on_select: None,
            on_select: None,
            style: StyleRefinement::default(),
        }
    }
}

macro_rules! item {
    ($name:ident) => {
        impl $name {
            /// Opens a web address, and announces a link instead of a button.
            pub fn href(mut self, url: impl Into<SharedString>) -> Self {
                self.item.href = Some(url.into());
                self
            }

            /// Marks the page that is shown.
            pub fn active(mut self, active: bool) -> Self {
                self.item.active = active;
                self
            }

            /// Dims the button and blocks it.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.item.disabled = disabled;
                self
            }

            /// Called when the user chooses it.
            pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
                self.item.on_select = Some(Box::new(handler));
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.item.style
            }
        }
    };
}

/// The button of an [`AnimatedSidebarMenuItem`](super::AnimatedSidebarMenuItem): an icon, which
/// stays when the sidebar folds, and a label. The highlight of the active one glides from button
/// to button through the whole sidebar.
#[derive(IntoElement)]
pub struct AnimatedSidebarMenuButton {
    item: Item,
    badge: Option<AnyElement>,
    expanded: Option<bool>,
}

item!(AnimatedSidebarMenuButton);

impl AnimatedSidebarMenuButton {
    /// `label` is its text, and still its name while the sidebar shows only icons. `id` must be
    /// unique among its siblings.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            item: Item::new(id.into(), label.into()),
            badge: None,
            expanded: None,
        }
    }

    /// Shown before the label, centred in 20px.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.item.icon = Some(icon.into_any_element());
        self
    }

    /// Something short behind the label, such as a count. Hidden while the sidebar is folded.
    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }

    /// Whether the submenu that this button toggles is open. Shows a chevron. Choosing the button
    /// also unfolds the sidebar, because a submenu can't be shown in a rail.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Whether choosing it closes the sheet of a narrow window. By default it does, unless it
    /// toggles a submenu.
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.item.close_on_select = Some(close);
        self
    }
}

/// A button in an [`AnimatedSidebarMenuSub`](super::AnimatedSidebarMenuSub).
#[derive(IntoElement)]
pub struct AnimatedSidebarMenuSubButton {
    item: Item,
}

item!(AnimatedSidebarMenuSubButton);

impl AnimatedSidebarMenuSubButton {
    /// `label` is its text and its name. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            item: Item::new(id.into(), label.into()),
        }
    }

    /// Shown before the label in place of the dot, centred in 16px.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.item.icon = Some(icon.into_any_element());
        self
    }

    /// Whether choosing it closes the sheet of a narrow window, which it does by default.
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.item.close_on_select = Some(close);
        self
    }
}

const LABEL_ENTER: Transition = Transition::tween(0.2, Ease::OUT).delay(0.08);
const LABEL_EXIT: Transition = Transition::tween(0.12, Ease::OUT);
const REDUCED: Transition = Transition::tween(0.16, Ease::OUT);

/// The parts of a button that depend on the pointer and the keyboard.
struct Feel {
    pointer: PointerTracker,
    focus: FocusHandle,
    ringed: bool,
    scale: f32,
}

impl Feel {
    fn new(disabled: bool, window: &mut Window, cx: &mut App) -> Self {
        let pointer = pointer("pointer", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_stop(!disabled);
        let ringed = focus_visible("ringed", &focus, window, cx);
        let pressed = pointer.pressed && !disabled && !motion::reduced_motion(cx);
        let scale = if pressed { 0.98 } else { 1. };
        let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
        Self {
            pointer,
            focus,
            ringed,
            scale,
        }
    }
}

/// The button around `content`: its shape, its name and what a click does.
fn row(
    item: Item,
    feel: Feel,
    context: AnimatedSidebarContext,
    // Whether it toggles a submenu, and whether that is open.
    expanded: Option<bool>,
    radius: Pixels,
    content: gpui::Div,
    theme: &crate::Theme,
) -> impl IntoElement + use<> {
    let link = item.href.is_some();
    let close = item.close_on_select.unwrap_or(expanded.is_none());
    let (href, on_select) = (item.href, item.on_select);
    let (active, disabled) = (item.active, item.disabled);
    let button: Stateful<gpui::Div> = feel
        .pointer
        .track(div().id(item.id))
        .relative()
        .w_full()
        .min_w_0()
        .rounded(radius)
        .role(if link { Role::Link } else { Role::Button })
        .aria_label(item.label)
        .aria(move |node| {
            if active {
                node.set_aria_current(AriaCurrent::Page);
            }
            if disabled {
                node.set_disabled();
            }
        })
        .when_some(expanded, |this, expanded| this.aria_expanded(expanded))
        .when(feel.ringed, |this| {
            this.child(box_shadow(radius, [ring(2., theme.ring)]))
        })
        .child(content);
    let button = if item.disabled {
        button.cursor(CursorStyle::OperationNotAllowed)
    } else {
        button
            .cursor(CursorStyle::PointingHand)
            .track_focus(&feel.focus)
            .on_click(move |_, window, cx| {
                if let Some(on_select) = &on_select {
                    on_select(window, cx);
                }
                if let Some(href) = &href {
                    cx.open_url(href);
                }
                if context.is_mobile() && close {
                    context.set_open_mobile(false, window, cx);
                }
                if expanded.is_some() && context.is_collapsed() && !context.is_mobile() {
                    context.set_open(true, window, cx);
                }
            })
    };
    effect(button)
        .opacity(if item.disabled { 0.4 } else { 1. })
        .transform(crate::Transform::new().scale(feel.scale))
}

/// The corner radius from `style`, or a pill's.
fn radius(style: &StyleRefinement, height: f32, window: &Window) -> Pixels {
    match style.corner_radii.top_left {
        Some(AbsoluteLength::Pixels(radius)) => radius.min(px(height / 2.)),
        Some(radius) => radius.to_pixels(window.rem_size()).min(px(height / 2.)),
        None => px(height / 2.),
    }
}

impl RenderOnce for AnimatedSidebarMenuButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mut item,
            badge,
            expanded,
        } = self;
        let theme = *cx.theme();
        let context = AnimatedSidebarContext::current();
        let collapsed = context.is_collapsed();
        let reduced = motion::reduced_motion(cx);
        window.with_id(item.id.clone(), |window| {
            let feel = Feel::new(item.disabled, window, cx);
            let lit = item.active || feel.pointer.hovered;
            let color = if lit {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let color = animated("color", color, Transition::CSS, window, cx);
            let ground = if feel.ringed {
                alpha(theme.muted, 0.7)
            } else {
                gpui::transparent_black()
            };
            let ground = animated("ground", ground, Transition::CSS, window, cx);
            let radius = radius(&item.style, 36., window);
            let pill = item.active.then(|| {
                let me = window.use_keyed_state("me", cx, |_, _| ()).entity_id();
                let context = context.clone();
                pill(context, me, radius, theme.muted)
            });

            let fade = match (reduced, collapsed) {
                (true, _) => REDUCED,
                (_, true) => LABEL_EXIT,
                _ => LABEL_ENTER,
            };
            let shown = animated("label", if collapsed { 0. } else { 1. }, fade, window, cx);
            let label = div().flex_1().min_w_0().when(shown > 0., |this| {
                this.child(text(item.label.clone()).truncate())
            });
            let label = effect(label)
                .opacity(shown)
                .transform(crate::Transform::new().translate(-4. * (1. - shown), 0.));
            let chevron = expanded.map(|expanded| {
                let spring = if reduced {
                    Transition::NONE
                } else {
                    motion::SPRING_LAYOUT
                };
                let shown = if collapsed { 0. } else { 1. };
                let shown = animated("chevron", shown, spring, window, cx);
                let turned = if expanded { 90. } else { 0. };
                let turned = animated("turned", turned, spring, window, cx);
                effect(
                    div()
                        .flex()
                        .flex_none()
                        .size_4()
                        .items_center()
                        .justify_center()
                        .text_color(theme.muted_foreground)
                        .child(lucide::CHEVRON_RIGHT.size_3p5().rotate(turned)),
                )
                .opacity(shown.clamp(0., 1.))
                .transform(crate::Transform::new().translate(4. * (1. - shown), 0.))
            });
            let mut content = div()
                .relative()
                .flex()
                .items_center()
                .min_h_9()
                .w_full()
                .gap_2p5()
                .overflow_hidden()
                .rounded(radius)
                .bg(ground)
                .px_3()
                .type_sm()
                .medium()
                .text_color(color);
            content.style().refine(&item.style);
            let content = content
                .children(pill)
                .children(item.icon.take().map(|icon| {
                    div()
                        .flex()
                        .flex_none()
                        .size_5()
                        .items_center()
                        .justify_center()
                        .child(icon)
                }))
                .child(label)
                .children(badge.filter(|_| !collapsed).map(|badge| {
                    div()
                        .flex_none()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(badge)
                }))
                .children(chevron);
            row(item, feel, context, expanded, radius, content, &theme)
        })
    }
}

impl RenderOnce for AnimatedSidebarMenuSubButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut item = self.item;
        let theme = *cx.theme();
        let context = AnimatedSidebarContext::current();
        window.with_id(item.id.clone(), |window| {
            let feel = Feel::new(item.disabled, window, cx);
            let hovered = feel.pointer.hovered;
            let color = if item.active || hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let color = animated("color", color, Transition::CSS, window, cx);
            let ground = match (feel.ringed, hovered, item.active) {
                (true, ..) => alpha(theme.muted, 0.7),
                (_, true, _) => alpha(theme.muted, 0.6),
                (.., true) => alpha(theme.muted, 0.7),
                _ => gpui::transparent_black(),
            };
            let ground = animated("ground", ground, Transition::CSS, window, cx);
            let radius = radius(&item.style, 32., window);
            let icon = item
                .icon
                .take()
                .unwrap_or_else(|| div().size_1().rounded_full().bg(color).into_any_element());
            let mut content = div()
                .flex()
                .items_center()
                .min_h_8()
                .w_full()
                .min_w_0()
                .gap_2()
                .rounded(radius)
                .bg(ground)
                .px_3()
                .type_xs()
                .text_color(color);
            content.style().refine(&item.style);
            let content = content
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .size_4()
                        .items_center()
                        .justify_center()
                        .child(icon),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(text(item.label.clone()).truncate()),
                );
            row(item, feel, context, None, radius, content, &theme)
        })
    }
}

/// The highlight of the active button: `motion`'s `layoutId`. It comes from the button that had it
/// before, but can only be seen inside this one.
fn pill(
    context: AnimatedSidebarContext,
    me: gpui::EntityId,
    radius: Pixels,
    color: Hsla,
) -> impl IntoElement {
    let state = context.shared().state.clone();
    let collapsed = context.is_collapsed();
    let anchor = context.anchor;
    gpui::canvas(
        move |bounds, window, cx| {
            let origin = bounds.origin - anchor.get();
            let target = [origin.x, origin.y, bounds.size.width, bounds.size.height];
            let target = target.map(f32::from);
            let at = glide(&state, (me, collapsed), target, window, cx);
            let still = at == target;
            let shape = Bounds::new(
                point(px(at[0] - target[0]), px(at[1] - target[1])),
                size(px(at[2].max(0.)), px(at[3].max(0.))),
            );
            let pill = div()
                .absolute()
                .left(shape.origin.x)
                .top(shape.origin.y)
                .w(shape.size.width)
                .h(shape.size.height)
                .rounded(radius)
                .bg(color);
            let layer = div().size_full().relative().child(pill);
            let mut layer = if still {
                layer.into_any_element()
            } else {
                effect(layer).rounded(radius).clip().into_any_element()
            };
            layer.prepaint_as_root(bounds.origin, bounds.size.map(Into::into), window, cx);
            layer
        },
        |_, mut layer, window, cx| layer.paint(window, cx),
    )
    .absolute()
    .inset_0()
}

/// Where the pill is now if it belongs at `target`, which is where `me` is.
fn glide(
    state: &WeakEntity<State>,
    (me, collapsed): (gpui::EntityId, bool),
    target: [f32; 4],
    window: &mut Window,
    cx: &mut App,
) -> [f32; 4] {
    let claim = state.update(cx, |state, _| {
        let pill = state.claim(me, collapsed, target)?;
        let mut from = pill.from;
        if pill.folds {
            (from[0], from[2]) = (target[0], target[2]);
        }
        Some((pill.trips, from))
    });
    let Ok(Some((trips, from))) = claim else {
        return target;
    };
    let at = if trips == 0 || motion::reduced_motion(cx) {
        target
    } else {
        // `motion` runs these from 0 to 1000. A new id for each trip starts it at rest.
        let spring = motion::SPRING_LAYOUT_FROM_REST;
        let progress = animated_from(("trip", trips), 0., 1000., spring, window, cx);
        from.between(&target, progress / 1000.)
    };
    let _ = state.update(cx, |state, _| {
        if let Some(pill) = &mut state.pill {
            pill.at = at;
        }
    });
    at
}
