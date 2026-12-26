//! A bar of icon buttons whose labels unfold.

mod glide;
mod state;
#[cfg(test)]
mod tests;

use crate::{Filter, interaction::focus_visible, prelude::*};
use glide::{Bar, Glided, Layout};
use gpui::{
    AvailableSpace::MaxContent, CursorStyle, Entity, HoverListenerMode, Role, ScrollHandle,
};
use state::{Expansion, Settings};
use std::{rc::Rc, time::Duration};

/// How large the buttons, icons and labels of an [`ExpandableActionBar`] are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExpandableActionBarSize {
    /// 28px buttons with 14px icons and 12px text.
    Sm,
    /// 32px buttons with 16px icons and 14px text.
    #[default]
    Md,
}

type DrawIcon = Box<dyn FnOnce(bool, &mut Window, &mut App) -> AnyElement>;
type OnClick = Box<dyn Fn(&mut Window, &mut App)>;
type OnAction = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type RenderItem =
    Box<dyn Fn(&SharedString, ExpandableActionBarItemState, &mut Window, &mut App) -> AnyElement>;

/// One action of an [`ExpandableActionBar`].
pub struct ExpandableActionBarItem {
    id: SharedString,
    label: SharedString,
    icon: Option<DrawIcon>,
    badge: Option<SharedString>,
    shortcut: Option<SharedString>,
    disabled: bool,
    active: bool,
    on_click: Option<OnClick>,
}

impl ExpandableActionBarItem {
    /// `id` is unique in the bar and is what the bar's handlers get. `label` shows beside the icon
    /// while the bar is expanded, and always names the button.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            shortcut: None,
            disabled: false,
            active: false,
            on_click: None,
        }
    }

    /// The icon, in a box of 14px or 16px by the bar's size. Without one the box stays empty.
    pub fn icon(self, icon: impl IntoElement + 'static) -> Self {
        self.animated_icon(|_, _, _| icon)
    }

    /// An icon that is told whether the pointer is on its button, in place of [`icon`](Self::icon).
    pub fn animated_icon<E: IntoElement>(
        mut self,
        draw: impl FnOnce(bool, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.icon = Some(Box::new(|hovered, window, cx| {
            draw(hovered, window, cx).into_any_element()
        }));
        self
    }

    /// A small count, in the button's corner while the bar is collapsed and after the label while
    /// it is expanded.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// A keyboard hint after the label, in windows at least 640 pixels wide. It is only a hint:
    /// binding the key is up to you.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Fades it, and takes no presses and no focus from Tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Highlights the item while the pointer is on no other. See also
    /// [`ExpandableActionBar::active`].
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Called when the action runs, before [`ExpandableActionBar::on_action`].
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// What [`ExpandableActionBar::render_item`] is told about an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpandableActionBarItemState {
    /// Whether the bar is expanded or on its way there.
    pub expanded: bool,
    /// Whether the item is marked as active, by itself or by the bar. The pointer has no part in
    /// it.
    pub active: bool,
}

/// A pill of icon buttons that shows their labels while the pointer or the keyboard is on it.
///
/// Running an action collapses it again. beUI's way for fingers, where the first tap only
/// expands the bar, is left out, and so are the browser's tooltips, which repeat the labels.
///
/// ```
/// # use beui::{expandable_action_bar::*, prelude::*};
/// ExpandableActionBar::new("actions")
///     .item(ExpandableActionBarItem::new("copy", "Copy").icon(lucide::COPY).shortcut("C"))
///     .item(ExpandableActionBarItem::new("alerts", "Alerts").icon(lucide::BELL).badge("3"))
///     .on_action(|id, _, _| println!("{id}"));
/// ```
#[derive(IntoElement)]
pub struct ExpandableActionBar {
    id: ElementId,
    items: Vec<ExpandableActionBarItem>,
    expanded: Option<bool>,
    default_expanded: bool,
    on_expanded_change: Option<state::OnExpandedChange>,
    active: Option<SharedString>,
    on_action: Option<OnAction>,
    size: ExpandableActionBarSize,
    expand_on_hover: bool,
    expand_on_focus: bool,
    collapse_delay: Duration,
    render_item: Option<RenderItem>,
    style: StyleRefinement,
}

impl ExpandableActionBar {
    /// `id` is unique among its siblings: whether the bar is expanded is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            expanded: None,
            default_expanded: false,
            on_expanded_change: None,
            active: None,
            on_action: None,
            size: ExpandableActionBarSize::default(),
            expand_on_hover: true,
            expand_on_focus: true,
            collapse_delay: Duration::from_millis(90),
            render_item: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a button to the right end.
    pub fn item(mut self, item: ExpandableActionBarItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds buttons to the right end, after those there are.
    pub fn items(mut self, items: impl IntoIterator<Item = ExpandableActionBarItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Makes it controlled: the labels show exactly while this is `true`.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Whether the labels show at first, when uncontrolled.
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// Called when the bar expands or collapses, or asks to when controlled.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }

    /// The item to mark as active. With `None` the items' own
    /// [`active`](ExpandableActionBarItem::active) decides.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = id.map(Into::into);
        self
    }

    /// Called with the id of the item whose action runs.
    pub fn on_action(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// [`ExpandableActionBarSize::Md`] by default, with 32px buttons.
    pub fn size(mut self, size: ExpandableActionBarSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the pointer expands the bar. On by default.
    pub fn expand_on_hover(mut self, expand: bool) -> Self {
        self.expand_on_hover = expand;
        self
    }

    /// Whether focus expands the bar, as it does by default. If not, running an action doesn't
    /// collapse it either.
    pub fn expand_on_focus(mut self, expand: bool) -> Self {
        self.expand_on_focus = expand;
        self
    }

    /// How long the bar stays expanded after the pointer or focus has left. 90ms by default.
    pub fn collapse_delay(mut self, delay: Duration) -> Self {
        self.collapse_delay = delay;
        self
    }

    /// Draws what is in each button, in place of its icon, label, badge and shortcut.
    pub fn render_item<E: IntoElement>(
        mut self,
        render: impl Fn(&SharedString, ExpandableActionBarItemState, &mut Window, &mut App) -> E
        + 'static,
    ) -> Self {
        self.render_item = Some(Box::new(move |id, state, window, cx| {
            render(id, state, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the box around the pill.
impl Styled for ExpandableActionBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Lengths that differ between the sizes, in pixels.
struct Metrics {
    button: f32,
    padding: f32,
    icon: f32,
    track_padding: f32,
    gap: f32,
    min_height: f32,
    /// Size and line height.
    font: (f32, f32),
}

impl ExpandableActionBarSize {
    fn metrics(self) -> Metrics {
        match self {
            Self::Sm => Metrics {
                button: 28.,
                padding: 6.,
                icon: 14.,
                track_padding: 4.,
                gap: 4.,
                min_height: 36.,
                font: (12., 16.),
            },
            Self::Md => Metrics {
                button: 32.,
                padding: 8.,
                icon: 16.,
                track_padding: 6.,
                gap: 6.,
                min_height: 44.,
                font: (14., 20.),
            },
        }
    }
}

const BORDER: f32 = 1.;
/// The space before a label, and before a shortcut.
const LABEL_GAP: f32 = 8.;
const SHORTCUT_GAP: f32 = 4.;
const BADGE_GAP: f32 = 2.;
/// How far from the corner of its button a badge is while the bar is collapsed.
const BADGE_CORNER: f32 = 2.;

/// How far the labels and the shortcuts have unfolded.
#[derive(Clone, Copy)]
struct Unfolded {
    label: f32,
    shortcut: f32,
}

/// Text cut off at the part of its width that has unfolded.
fn unfolding(
    content: AnyElement,
    width: f32,
    gap: f32,
    progress: f32,
    line_height: f32,
) -> gpui::Div {
    div()
        .flex_none()
        .overflow_hidden()
        .w(px(width * progress))
        .h(px(line_height))
        .ml(px(gap * progress))
        .child(content)
}

fn natural_width(element: impl IntoElement, window: &mut Window, cx: &mut App) -> f32 {
    let mut element = element.into_any_element();
    let any = size(MaxContent, MaxContent);
    element.layout_as_root(any, window, cx).width.into()
}

impl RenderOnce for ExpandableActionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| self.render_in_scope(window, cx))
    }
}

impl ExpandableActionBar {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let metrics = self.size.metrics();
        let expansion = window.use_keyed_state("expansion", cx, |_, _| {
            Expansion::new(self.default_expanded)
        });
        let expanded = expansion.update(cx, |expansion, _| {
            expansion.sync(Settings {
                controlled: self.expanded,
                on_change: self.on_expanded_change.clone(),
                collapse_delay: self.collapse_delay,
            })
        });

        let controls: Vec<_> = self
            .items
            .iter()
            .map(|item| {
                window.with_id(ElementId::Name(item.id.clone()), |window| {
                    let pointer = pointer("pointer", window, cx);
                    let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                    let focus = focus.read(cx).clone().tab_stop(!item.disabled);
                    let ringed = focus_visible("focus-visible", &focus, window, cx);
                    (pointer, focus, ringed)
                })
            })
            .collect();
        let focused = controls
            .iter()
            .position(|(_, focus, _)| focus.is_focused(window));
        let scroll = window.use_keyed_state("scroll", cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        let refocused = state::follow_focus(&expansion, focused, self.expand_on_focus, window, cx);
        let on_item = controls
            .iter()
            .zip(&self.items)
            .find(|((pointer, ..), item)| pointer.hovered && !item.disabled)
            .map(|(_, item)| item.id.clone());
        let hovered = expansion.update(cx, |expansion, _| expansion.hover_item(on_item));

        let is_active =
            |item: &ExpandableActionBarItem| item.active || self.active.as_ref() == Some(&item.id);
        let active = match &self.active {
            Some(id) => Some(id.clone()),
            None => self
                .items
                .iter()
                .find(|item| item.active)
                .map(|item| item.id.clone()),
        };
        let highlighted = hovered.or(active);
        let highlight = self
            .items
            .iter()
            .position(|item| highlighted.as_ref() == Some(&item.id));

        let count = self.items.len();
        let bar = window.use_keyed_state("bar", cx, |_, _| Bar::default());
        let turned = bar.update(cx, |bar, _| bar.turn((expanded, highlight, count)));
        let reduce = motion::reduced_motion(cx);
        let target = if expanded { 1. } else { 0. };
        let label = if !reduce {
            animated("labels", target, motion::SPRING_LAYOUT, window, cx)
        } else if turned {
            // The glide needs a frame of the new layout before the labels jump in it.
            window.request_animation_frame();
            1. - target
        } else {
            animated("labels", target, Transition::NONE, window, cx)
        };
        // The labels of the others would push it out of view again as they unfold.
        if let Some(focused) = focused.filter(|_| refocused || label != target) {
            // The bar's probe comes before its buttons.
            scroll.scroll_to_item(focused + 1);
        }
        let unfolded = Unfolded {
            label,
            shortcut: animated("shortcuts", target, motion::SPRING_LAYOUT, window, cx),
        };

        let mut widths = Vec::with_capacity(count);
        let mut buttons = Vec::with_capacity(count);
        let sm = window.viewport_size().width >= px(640.);
        for (index, (item, (pointer, focus, ringed))) in
            self.items.into_iter().zip(controls).enumerate()
        {
            let state = ExpandableActionBarItemState {
                expanded,
                active: is_active(&item),
            };
            let id = ElementId::Name(item.id.clone());
            let (button, width) = window.with_id(id.clone(), |window| {
                let lit = highlight == Some(index) || ringed;
                let color = if lit {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let fade = Transition::css(0.15, Ease::OUT);
                let color = animated("color", color, fade, window, cx);
                let pressed = pointer.pressed && !item.disabled && !reduce;
                let scale = if pressed { 0.96 } else { 1. };
                let scale = animated("scale", scale, motion::SPRING_SWAP, window, cx);

                let content = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .type_px(metrics.font.0, metrics.font.1)
                    .medium();
                let (label, badge) = (item.label.clone(), item.badge.clone());
                let (content, inner) = match &self.render_item {
                    Some(render) => {
                        let custom = render(&item.id, state, window, cx);
                        let last = bar.read(cx).button_width(index) - 2. * metrics.padding;
                        (content.child(custom), last)
                    }
                    None => {
                        let parts = Parts {
                            icon: item.icon.map(|draw| draw(pointer.hovered, window, cx)),
                            label: item.label,
                            shortcut: item.shortcut.filter(|_| sm),
                            badge: item.badge,
                        };
                        parts.fill(content, &metrics, unfolded, expanded, window, cx)
                    }
                };
                let mut button = div()
                    .id(id)
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .h(px(metrics.button))
                    .min_w(px(metrics.button))
                    .px(px(metrics.padding))
                    .rounded_full()
                    .text_color(color)
                    .role(Role::Button)
                    .aria_label(label)
                    .aria_disabled(item.disabled)
                    .when_some(badge, |this, badge| this.aria_description(badge))
                    .track_focus(&focus)
                    .when(highlight == Some(index), |this| {
                        this.child(glide::highlight(&bar, alpha(theme.muted, 0.8), window, cx))
                    })
                    .child(content);
                if !item.disabled {
                    let (own, on_action) = (item.on_click, self.on_action.clone());
                    let (expansion, action) = (expansion.clone(), item.id);
                    let collapses = self.expand_on_focus;
                    button = pointer
                        .track(button)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(move |_, window, cx| {
                            // beUI drops the focus here, and with it the labels. A browser still
                            // remembers where Tab goes on from, so here the focus stays.
                            if collapses {
                                state::collapse(&expansion, window, cx);
                            }
                            if let Some(own) = &own {
                                own(window, cx);
                            }
                            if let Some(on_action) = &on_action {
                                on_action(&action, window, cx);
                            }
                        });
                }
                let button = effect(button)
                    .transform(crate::Transform::new().scale(scale))
                    .opacity(if item.disabled { 0.4 } else { 1. });
                let width = (inner + 2. * metrics.padding).max(metrics.button);
                (button, width)
            });
            widths.push(width);
            buttons.push(button);
        }

        let edges = 2. * (metrics.track_padding + BORDER);
        let gaps = count.saturating_sub(1) as f32 * metrics.gap;
        let width = widths.iter().sum::<f32>() + gaps + edges;
        let leg = bar.read(cx).leg();
        let progress = if leg == 0 {
            1.
        } else {
            animated_from(("leg", leg), 0., 1., motion::SPRING_SWAP, window, cx)
        };
        let layout = bar.update(cx, |bar, _| bar.layout(width, progress));
        self::track(
            Track {
                id: self.id,
                metrics,
                layout,
                bar,
                expansion,
                scroll,
                expand_on_hover: self.expand_on_hover,
                style: self.style,
            },
            buttons,
            cx,
        )
    }
}

/// What is in a button that isn't drawn by the caller.
struct Parts {
    icon: Option<AnyElement>,
    label: SharedString,
    shortcut: Option<SharedString>,
    badge: Option<SharedString>,
}

impl Parts {
    /// `row` with the parts in it, and how wide that is.
    fn fill(
        self,
        row: gpui::Div,
        metrics: &Metrics,
        unfolded: Unfolded,
        expanded: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::Div, f32) {
        let theme = *cx.theme();
        let (size, line_height) = metrics.font;
        let mut width = metrics.icon;
        let height = line_height.max(metrics.icon);
        let mut row = row.h(px(height)).child(
            div()
                .flex()
                .flex_none()
                .size(px(metrics.icon))
                .items_center()
                .justify_center()
                .children(self.icon),
        );
        if unfolded.label > 0. {
            let words = || {
                let words = text(self.label.clone()).nowrap();
                div().type_px(size, line_height).medium().child(words)
            };
            let natural = natural_width(words(), window, cx);
            let folded = 1. - unfolded.label;
            width += (natural + LABEL_GAP) * unfolded.label;
            let words = words().into_any_element();
            let label = unfolding(words, natural, LABEL_GAP, unfolded.label, line_height);
            let label =
                effect(label)
                    .opacity(unfolded.label)
                    .when(!motion::reduced_motion(cx), |this| {
                        this.transform(crate::Transform::new().translate(-4. * folded, 0.))
                            .blur(3. * folded.max(0.))
                    });
            row = row.child(label);
        }
        if let Some(shortcut) = self.shortcut.filter(|_| unfolded.shortcut > 0.) {
            // `text-[11px]` keeps the ratio of the bar's own line height.
            let line_height = 11. * line_height / size;
            let hint = || {
                let hint = text(shortcut.clone()).nowrap();
                div().type_px(11., line_height).medium().child(hint)
            };
            let natural = natural_width(hint(), window, cx);
            width += (natural + SHORTCUT_GAP) * unfolded.shortcut;
            let hint = hint().into_any_element();
            let hint = unfolding(hint, natural, SHORTCUT_GAP, unfolded.shortcut, line_height);
            let hint = hint.text_color(theme.muted_foreground);
            row = row.child(effect(hint).opacity(unfolded.shortcut));
        }
        if let Some(badge) = self.badge {
            let badge = || {
                div()
                    .flex()
                    .flex_none()
                    .h_4()
                    .min_w_4()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .px_1()
                    .bg(theme.destructive)
                    .type_px(11., 11.)
                    .medium()
                    .text_color(theme.primary_foreground)
                    .child(text(badge.clone()).nowrap())
            };
            row = if expanded {
                width += BADGE_GAP + natural_width(badge(), window, cx);
                row.child(badge().ml(px(BADGE_GAP)))
            } else {
                // In the corner of the button, which the row is inset from.
                let above = (metrics.button - height) / 2.;
                row.relative().child(
                    badge()
                        .absolute()
                        .right(px(BADGE_CORNER - metrics.padding))
                        .top(px(BADGE_CORNER - above)),
                )
            };
        }
        (row, width)
    }
}

struct Track {
    id: ElementId,
    metrics: Metrics,
    layout: Layout,
    bar: Entity<Bar>,
    expansion: Entity<Expansion>,
    scroll: ScrollHandle,
    expand_on_hover: bool,
    style: StyleRefinement,
}

fn track(this: Track, buttons: Vec<crate::Effect>, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let Track {
        id,
        metrics,
        layout,
        bar,
        expansion,
        scroll,
        expand_on_hover,
        style,
    } = this;
    let limited = bar.read(cx).limited();
    let full = px(9999.);
    let surface = div()
        .cover()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(alpha(theme.card, 0.9))
        .child(
            box_shadow(
                full,
                [shadow(0., 25., 50., -12., gpui::black().opacity(0.25))],
            )
            .border(BORDER),
        );
    let surface = effect(surface)
        .rounded(full)
        .backdrop(Filter::Blur(24.))
        .transform(
            crate::Transform::new()
                .translate(layout.shift, 0.)
                .scale_xy(layout.stretch, 1.),
        )
        .origin(0., 0.5);
    let row = div()
        .id("track")
        .relative()
        .flex()
        .max_w_full()
        .min_h(px(metrics.min_height))
        .items_center()
        .gap(px(metrics.gap))
        .p(px(metrics.track_padding + BORDER))
        .overflow_x_scroll()
        .track_scroll(&scroll)
        .child(Bar::probe(&bar))
        .children(
            buttons
                .into_iter()
                .enumerate()
                .map(|(index, button)| Glided::new(button, index, layout, &bar)),
        );
    let row = effect(row).rounded(full);
    // Only a bar that scrolls has buttons where its round ends would cut them.
    let row = if limited { row.clip() } else { row };
    let mut root = div()
        .id(id)
        .relative()
        .flex()
        .max_w_full()
        // As in a browser, a key press doesn't end a hover.
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(move |inside, window, cx| {
            state::pointer_on_bar(&expansion, *inside, expand_on_hover, window, cx)
        })
        .child(surface)
        .child(row);
    root.style().refine(&style);
    root
}
