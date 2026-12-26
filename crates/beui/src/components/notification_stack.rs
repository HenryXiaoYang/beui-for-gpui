//! Notifications in a stack that fans out into a list.

mod fan;

use crate::{
    action_swap::{ActionSwapText, SwapContent},
    interaction::focus_visible,
    palette,
    prelude::*,
};
use fan::Fan;
use gpui::{Context, CursorStyle, FocusHandle, HoverListenerMode, MouseButton, Role, Subscription};
use std::rc::Rc;

type Trailing = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// One card of a [`NotificationStack`].
#[derive(Clone)]
pub struct NotificationStackItem {
    id: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    trailing: Option<Trailing>,
}

impl NotificationStackItem {
    /// `id` tells it from the others.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            trailing: None,
        }
    }

    /// Smaller text under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What is in the top right corner, such as a time. It takes the pointer's presses for the
    /// whole stack, so it should not be a control.
    pub fn trailing<E: IntoElement>(
        mut self,
        trailing: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trailing = Some(Rc::new(move |window, cx| {
            trailing(window, cx).into_any_element()
        }));
        self
    }

    /// The card without its surface, on which it is inset.
    fn content(&self, window: &mut Window, cx: &mut App) -> gpui::Div {
        let theme = *cx.theme();
        let trailing = self.trailing.as_ref().map(|build| build(window, cx));
        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .py_4()
            .font_family(crate::font::SANS)
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .min_w_0()
                            .type_px(14., 19.25)
                            .medium()
                            .text_color(theme.foreground)
                            .child(text(self.title.clone())),
                    )
                    .children(trailing.map(|trailing| {
                        div()
                            .flex_none()
                            .type_xs()
                            .text_color(theme.foreground)
                            .child(trailing)
                    })),
            )
            .children(self.description.clone().map(|description| {
                div()
                    .type_px(12., 19.5)
                    .text_color(theme.muted_foreground)
                    .child(text(description))
            }))
    }
}

/// What a [`NotificationStack`] says, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct NotificationStackLabels {
    /// The text under the cards while they lie on one another, after their count. "Notifications"
    /// by default.
    pub collapsed: SharedString,
    /// The text under the cards while they are a list. "View all" by default.
    pub expanded: SharedString,
    /// Shown in place of the cards when there are no notifications. "All caught up" by default.
    pub empty: SharedString,
    /// Names the stack for assistive technology. `{count}` is how many notifications there are.
    /// "Notifications: {count}. Expand notifications." by default.
    pub collapsed_aria: SharedString,
    /// Names the list for assistive technology, with `{count}` and with the text under it for
    /// `{label}`. "Notifications: {count}. {label}." by default.
    pub expanded_aria: SharedString,
}

impl Default for NotificationStackLabels {
    fn default() -> Self {
        Self {
            collapsed: "Notifications".into(),
            expanded: "View all".into(),
            empty: "All caught up".into(),
            collapsed_aria: "Notifications: {count}. Expand notifications.".into(),
            expanded_aria: "Notifications: {count}. {label}.".into(),
        }
    }
}

type OnExpandedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnViewAll = Rc<dyn Fn(&mut Window, &mut App)>;

/// Notification cards that lie on one another, and spring into a list while the pointer rests on
/// them or they have the focus.
///
/// The list opens upwards over what is there, and the stack keeps its own place in the layout. A
/// press on the list follows [`on_view_all`](Self::on_view_all), or closes it, as Escape does.
///
/// ```
/// # use beui::{notification_stack::{NotificationStack, NotificationStackItem}, prelude::*};
/// let items = [
///     NotificationStackItem::new("import", "Orders import failed").description("42s ago"),
///     NotificationStackItem::new("sync", "Product sync fixed").description("5m ago"),
/// ];
/// NotificationStack::new("notifications", items)
///     .on_view_all(|_, _| println!("open the inbox"));
/// ```
#[derive(IntoElement)]
pub struct NotificationStack {
    id: ElementId,
    items: Vec<NotificationStackItem>,
    expanded: Option<bool>,
    default_expanded: bool,
    on_expanded_change: Option<OnExpandedChange>,
    on_view_all: Option<OnViewAll>,
    max_visible: usize,
    labels: NotificationStackLabels,
    style: StyleRefinement,
}

impl NotificationStack {
    /// The newest notification comes first, and is on top. Their ids must differ.
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = NotificationStackItem>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().collect(),
            expanded: None,
            default_expanded: false,
            on_expanded_change: None,
            on_view_all: None,
            max_visible: 3,
            labels: NotificationStackLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Makes it controlled: it is a list exactly while this is `true`.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Whether it is a list at first.
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// Called with the new state when it opens or closes, or asks to when controlled.
    pub fn on_expanded_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expanded_change = Some(Rc::new(handler));
        self
    }

    /// Called when the list is pressed, which closes it otherwise.
    pub fn on_view_all(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_view_all = Some(Rc::new(handler));
        self
    }

    /// The most cards to show, 3 by default and at least 1. The count is that of all items.
    pub fn max_visible(mut self, max: usize) -> Self {
        self.max_visible = max;
        self
    }

    /// Replaces all texts.
    pub fn labels(mut self, labels: NotificationStackLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for NotificationStack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    expanded: bool,
    controlled: bool,
    on_expanded_change: Option<OnExpandedChange>,
    hovered: bool,
    pressed: bool,
    /// Whether it was a list when it was last pressed.
    pressed_expanded: bool,
    focus: FocusHandle,
    focused: bool,
    _subscriptions: [Subscription; 2],
}

impl State {
    fn new(expanded: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // GPUI is drawing while it calls these, and would miss the change.
        let focused = cx.on_focus(&focus, window, |_, window, cx| {
            cx.defer_in(window, |this, window, cx| {
                this.focused = true;
                this.expand(true, window, cx);
            });
        });
        let blurred = cx.on_blur(&focus, window, |_, window, cx| {
            cx.defer_in(window, |this, window, cx| {
                this.focused = false;
                this.expand(false, window, cx);
            });
        });
        Self {
            expanded,
            controlled: false,
            on_expanded_change: None,
            hovered: false,
            pressed: false,
            pressed_expanded: false,
            focus,
            focused: false,
            _subscriptions: [focused, blurred],
        }
    }

    fn expand(&mut self, expanded: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.expanded == expanded {
            return;
        }
        if !self.controlled {
            self.expanded = expanded;
        }
        cx.notify();
        if let Some(on_change) = self.on_expanded_change.clone() {
            window.defer(cx, move |window, cx| on_change(expanded, window, cx));
        }
    }

    fn hover(&mut self, hovered: bool, window: &mut Window, cx: &mut Context<Self>) {
        // GPUI also says that a hover ends when something is pressed.
        if self.pressed || self.hovered == hovered {
            return;
        }
        self.hovered = hovered;
        if hovered || !self.focused {
            self.expand(hovered, window, cx);
        }
    }
}

impl RenderOnce for NotificationStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        let Some(first) = self.items.first().cloned() else {
            let mut empty = div()
                .id(id)
                .flex()
                .w_full()
                .max_w(px(352.))
                .items_center()
                .justify_center()
                .gap_2()
                .rounded(px(24.))
                .bg(alpha(theme.muted, 0.7))
                .px_5()
                .py_8()
                .type_sm()
                .medium()
                .text_color(theme.muted_foreground)
                .child(lucide::BELL_OFF.size_4())
                .child(text(self.labels.empty).id("empty"));
            empty.style().refine(&self.style);
            return empty;
        };
        window.with_id(id.clone(), |window| {
            let default_expanded = self.default_expanded;
            let state = window.use_keyed_state("state", cx, |window, cx| {
                State::new(default_expanded, window, cx)
            });
            let (expanded, focus) = state.update(cx, |state, _| {
                state.controlled = self.expanded.is_some();
                state.expanded = self.expanded.unwrap_or(state.expanded);
                state.on_expanded_change = self.on_expanded_change.clone();
                (state.expanded, state.focus.clone())
            });
            let ringed = focus_visible("ring", &focus, window, cx);
            let count = self.items.len();
            let label = match expanded {
                true => self
                    .labels
                    .expanded_aria
                    .replace("{label}", &self.labels.expanded),
                false => self.labels.collapsed_aria.to_string(),
            };
            let label = label.replace("{count}", &count.to_string());

            // The first card gives the stack its place in the layout.
            let footprint = div()
                .p_3()
                .invisible()
                .child(div().border_1().px_4().child(first.content(window, cx)));
            let footprint = footprint.child(div().mt_2().h_9());

            let footer = footer(expanded, count, &self.labels, cx);
            let mut items = self.items;
            items.truncate(self.max_visible.max(1));
            let height = window.use_keyed_state("height", cx, |_, _| None);
            let fan = Fan::new(items, expanded, footer, &height, window, cx);

            let [hovered, pressed, released, left, keys, clicked] = [(); 6].map(|_| state.clone());
            let on_view_all = self.on_view_all;
            let area = div()
                .id("area")
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .map(|this| match *height.read(cx) {
                    Some(height) => this.h(height),
                    None => this.top_0(),
                })
                .cursor(CursorStyle::PointingHand)
                .block_mouse_except_scroll()
                .role(Role::Button)
                .aria_label(label)
                .aria_expanded(expanded)
                .track_focus(&focus.tab_index(0).tab_stop(true))
                .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                .on_hover(move |inside, window, cx| {
                    hovered.update(cx, |state, cx| state.hover(*inside, window, cx));
                })
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    pressed.update(cx, |state, _| {
                        state.pressed = true;
                        state.pressed_expanded = state.expanded;
                    });
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    released.update(cx, |state, _| state.pressed = false);
                })
                .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                    left.update(cx, |state, cx| {
                        if std::mem::take(&mut state.pressed) {
                            state.hover(false, window, cx);
                        }
                    });
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" && keys.read(cx).expanded {
                        cx.stop_propagation();
                        keys.update(cx, |state, cx| state.expand(false, window, cx));
                    }
                })
                .on_click(move |event, window, cx| {
                    let was_expanded = clicked.update(cx, |state, cx| {
                        let was_expanded = match event {
                            // Focus comes with the press, and may have made it a list.
                            gpui::ClickEvent::Mouse(_) => state.pressed_expanded,
                            _ => state.expanded,
                        };
                        if !was_expanded {
                            state.expand(true, window, cx);
                        } else if on_view_all.is_none() {
                            state.expand(false, window, cx);
                        }
                        was_expanded
                    });
                    if let Some(on_view_all) = on_view_all.as_ref().filter(|_| was_expanded) {
                        on_view_all(window, cx);
                    }
                })
                .child(fan);

            let mut root = div()
                .id(id)
                .relative()
                .w_full()
                .max_w(px(352.))
                .rounded(px(24.));
            root.style().refine(&self.style);
            root.when(ringed, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                this.child(box_shadow(px(24.), rings))
            })
            .child(footprint)
            .child(area)
        })
    }
}

/// The count, and what a press does.
fn footer(expanded: bool, count: usize, labels: &NotificationStackLabels, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let orange = match theme.dark {
        true => palette::ORANGE_500,
        false => palette::ORANGE_600,
    };
    let (value, content) = if expanded {
        let label = labels.expanded.clone();
        let content = SwapContent::new(move |_, _| {
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(text(label.clone()).nowrap())
                .child(lucide::ARROW_UP_RIGHT.size_4())
        });
        ("expanded", content)
    } else {
        ("collapsed", labels.collapsed.clone().into())
    };
    div()
        .flex()
        .min_h(px(36.))
        .items_center()
        .gap_2()
        .px_1()
        .font_family(crate::font::SANS)
        .text_color(theme.foreground)
        .child(
            div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size_7()
                .rounded_full()
                .bg(orange)
                .type_xs()
                .medium()
                .text_color(gpui::white())
                .child(box_shadow(
                    px(14.),
                    [
                        shadow(0., 1., 2., 0., alpha(gpui::black(), 0.2)).inset(),
                        shadow(0., -1., 0., 0., alpha(gpui::white(), 0.16)).inset(),
                    ],
                ))
                .child(text(count.to_string()).nowrap()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .type_sm()
                .medium()
                .child(ActionSwapText::new("label", value, content).roll()),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests;
