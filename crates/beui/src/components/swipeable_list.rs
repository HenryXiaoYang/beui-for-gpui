//! Swipeable list.

use crate::{
    interaction::{draggable, focus_visible},
    palette,
    prelude::*,
};
use gpui::{CursorStyle, FocusHandle};
use row::{Dragged, Reach, Row};
use std::rc::Rc;

mod row;

/// The side of a row its actions are on. Swiping right shows the left ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SwipeSide {
    /// At the left edge, shown by swiping the row to the right.
    Left,
    /// At the right edge, shown by swiping the row to the left.
    Right,
}

/// The color of an action's icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwipeTone {
    /// Muted until it is hovered.
    #[default]
    Neutral,
    /// The theme's foreground, for the action that matters most.
    Primary,
    /// Green, for something that is settled or kept.
    Success,
    /// Amber, for something to think about first.
    Warning,
    /// The theme's destructive color, for deleting.
    Danger,
}

/// A row that is open, and which of its actions show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwipeOpen {
    /// The id of the [`SwipeItem`].
    pub item: SharedString,
    /// The side whose actions show.
    pub side: SwipeSide,
}

impl SwipeOpen {
    /// The row with the id `item`, open at `side`. A side without actions shows nothing.
    pub fn new(item: impl Into<SharedString>, side: SwipeSide) -> Self {
        Self {
            item: item.into(),
            side,
        }
    }
}

/// An action that was pressed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwipeActionEvent {
    /// The id of the [`SwipeItem`] it belongs to.
    pub item: SharedString,
    /// The id of the [`SwipeAction`].
    pub action: SharedString,
    /// The side of the row that the action is on.
    pub side: SwipeSide,
}

type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;
type OnChange = Rc<dyn Fn(Option<&SwipeOpen>, &mut Window, &mut App)>;
type OnAction = Rc<dyn Fn(&SwipeActionEvent, &mut Window, &mut App)>;

/// A round button behind a row of a [`SwipeableList`].
pub struct SwipeAction {
    id: SharedString,
    label: SharedString,
    icon: AnyElement,
    tone: SwipeTone,
    disabled: bool,
    on_click: Option<OnClick>,
}

impl SwipeAction {
    /// `id` has to be unique within the row. `label` names the button for assistive technology.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into_any_element(),
            tone: SwipeTone::default(),
            disabled: false,
            on_click: None,
        }
    }

    /// The color of the icon, [`SwipeTone::Neutral`] by default.
    pub fn tone(mut self, tone: SwipeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Dims the button and blocks presses.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called before the list's [`SwipeableList::on_action`].
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A row of a [`SwipeableList`].
pub struct SwipeItem {
    id: SharedString,
    title: Option<SharedString>,
    description: Option<SharedString>,
    meta: Option<SharedString>,
    leading: Option<AnyElement>,
    content: Option<AnyElement>,
    left: Vec<SwipeAction>,
    right: Vec<SwipeAction>,
    disabled: bool,
}

impl SwipeItem {
    /// `id` has to be unique within the list.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            meta: None,
            leading: None,
            content: None,
            left: Vec::new(),
            right: Vec::new(),
            disabled: false,
        }
    }

    /// Main line of the row, which also names the button that shows its actions.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Muted line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Small text at the end of the row, such as a time.
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Goes before the text, such as an avatar or an icon.
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    /// Replaces the row's own layout of its texts.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// One of the [`left_actions`](Self::left_actions).
    pub fn left_action(self, action: SwipeAction) -> Self {
        self.left_actions([action])
    }

    /// What swiping right shows.
    pub fn left_actions(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
        self.left.extend(actions);
        self
    }

    /// One of the [`right_actions`](Self::right_actions).
    pub fn right_action(self, action: SwipeAction) -> Self {
        self.right_actions([action])
    }

    /// What swiping left shows.
    pub fn right_actions(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
        self.right.extend(actions);
        self
    }

    /// Dims the row and turns off swiping.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The words of a [`SwipeableList`], for translation. `{title}` is filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct SwipeableListLabels {
    /// Names the button that shows the actions of a row. "Actions for {title}" by default.
    pub actions_for: SharedString,
    /// Names that button where the row has no title. "Show actions" by default.
    pub show_actions: SharedString,
}

impl Default for SwipeableListLabels {
    fn default() -> Self {
        Self {
            actions_for: "Actions for {title}".into(),
            show_actions: "Show actions".into(),
        }
    }
}

/// Rows that swipe left or right to show buttons behind them. One row is open at a time.
///
/// With the keyboard, Tab reaches a button on each row: the arrow keys move the row as a swipe
/// would, Enter shows its actions and Escape hides them.
///
/// ```
/// # use beui::{swipeable_list::*, prelude::*};
/// SwipeableList::new("inbox")
///     .item(
///         SwipeItem::new("brief")
///             .title("Launch brief")
///             .right_actions([
///                 SwipeAction::new("trash", "Trash", lucide::TRASH_2).tone(SwipeTone::Danger)
///             ]),
///     )
///     .on_action(|event, _, _| println!("{} {}", event.action, event.item));
/// ```
#[derive(IntoElement)]
pub struct SwipeableList {
    id: ElementId,
    items: Vec<SwipeItem>,
    value: Option<Option<SwipeOpen>>,
    default_value: Option<SwipeOpen>,
    on_change: Option<OnChange>,
    on_action: Option<OnAction>,
    action_width: f32,
    reveal_threshold: f32,
    close_on_action: bool,
    labels: SwipeableListLabels,
    style: StyleRefinement,
}

impl SwipeableList {
    /// An empty list. `id` is unique among its siblings, as the open row is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            on_action: None,
            action_width: 56.,
            reveal_threshold: 34.,
            close_on_action: true,
            labels: SwipeableListLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a row below the ones before it.
    pub fn item(mut self, item: SwipeItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds rows below the ones before them.
    pub fn items(mut self, items: impl IntoIterator<Item = SwipeItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Controls which row is open. `None` is all closed.
    pub fn value(mut self, value: Option<SwipeOpen>) -> Self {
        self.value = Some(value);
        self
    }

    /// Which row is open at first.
    pub fn default_value(mut self, value: SwipeOpen) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Called when a row opens or closes.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<&SwipeOpen>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called when an action is pressed.
    pub fn on_action(
        mut self,
        handler: impl Fn(&SwipeActionEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Width of each action in pixels. 56 by default.
    pub fn action_width(mut self, width: impl Into<Pixels>) -> Self {
        self.action_width = f32::from(width.into());
        self
    }

    /// The least a row has to be dragged to open when it is let go, 34px by default. It is never
    /// less than 46% of the width of its actions, but a flick needs less.
    pub fn reveal_threshold(mut self, distance: impl Into<Pixels>) -> Self {
        self.reveal_threshold = f32::from(distance.into());
        self
    }

    /// Whether a row closes after one of its actions, which it does by default.
    pub fn close_on_action(mut self, close: bool) -> Self {
        self.close_on_action = close;
        self
    }

    /// Replaces the names of the buttons that show a row's actions, which only screen readers hear.
    pub fn labels(mut self, labels: SwipeableListLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for SwipeableList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Runs `then` on the first frame after `since`. A frame can come without time having passed.
fn on_later_frame(
    since: f64,
    window: &mut Window,
    then: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    window.on_next_frame(move |window, cx| {
        if motion::now(cx) > since {
            then(window, cx);
        } else {
            on_later_frame(since, window, then);
        }
    });
}

/// Which row is open, and how to change it.
#[derive(Clone)]
struct Opening {
    state: gpui::Entity<Option<SwipeOpen>>,
    controlled: Option<Option<SwipeOpen>>,
    on_change: Option<OnChange>,
}

impl Opening {
    fn get(&self, cx: &App) -> Option<SwipeOpen> {
        match &self.controlled {
            Some(value) => value.clone(),
            None => self.state.read(cx).clone(),
        }
    }

    fn set(&self, value: Option<SwipeOpen>, window: &mut Window, cx: &mut App) {
        if self.get(cx) == value {
            return;
        }
        if self.controlled.is_none() {
            self.state.update(cx, |state, cx| {
                *state = value.clone();
                cx.notify();
            });
        }
        if let Some(on_change) = &self.on_change {
            on_change(value.as_ref(), window, cx);
        }
    }
}

/// What all rows share.
struct List {
    opening: Opening,
    on_action: Option<OnAction>,
    action_width: f32,
    reveal_threshold: f32,
    close_on_action: bool,
    labels: SwipeableListLabels,
}

impl RenderOnce for SwipeableList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_value = self.default_value;
            let state = window.use_keyed_state("open", cx, |_, _| default_value);
            let list = List {
                opening: Opening {
                    state,
                    controlled: self.value,
                    on_change: self.on_change,
                },
                on_action: self.on_action,
                action_width: self.action_width,
                reveal_threshold: self.reveal_threshold,
                close_on_action: self.close_on_action,
                labels: self.labels,
            };
            let mut root = div().id(id).flex().flex_col().w_full().gap_2();
            for item in self.items {
                let id = ElementId::from(item.id.clone());
                root = root.child(window.with_id(id, |window| list.row(item, window, cx)));
            }
            root.style().refine(&self.style);
            root
        })
    }
}

impl List {
    fn row(&self, item: SwipeItem, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let reach = Reach {
            left: item.left.len() as f32 * self.action_width,
            right: item.right.len() as f32 * self.action_width,
            threshold: self.reveal_threshold,
        };
        let open = self.opening.get(cx);
        let side = open
            .as_ref()
            .filter(|open| open.item == item.id)
            .map(|open| open.side);
        let state = window.use_keyed_state("row", cx, |_, cx| Row::new(motion::now(cx)));
        let toggle = window
            .use_keyed_state("toggle", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let (x, held, moving, focus_actions) = state.update(cx, |row, _| {
            let target = reach.target(side);
            if item.disabled && row.grab.take().is_some() {
                row.target = None;
            }
            if row.grab.is_none() && row.target != Some(target) {
                row.settle(target, 0., reduce, now);
            }
            row.x.step(now);
            let focus_actions = side.is_some() && std::mem::take(&mut row.focus_actions);
            (
                row.x.get(),
                row.grab.is_some(),
                row.x.is_moving(),
                focus_actions,
            )
        });
        if moving {
            window.request_animation_frame();
        }

        let has_actions = reach.left > 0. || reach.right > 0.;
        let name = match &item.title {
            Some(title) => self.labels.actions_for.replace("{title}", title).into(),
            None => self.labels.show_actions.clone(),
        };
        let mut first = None;
        let mut rail = |actions: Vec<SwipeAction>, on: SwipeSide, window: &mut Window| {
            let group = div()
                .id(match on {
                    SwipeSide::Left => "left",
                    SwipeSide::Right => "right",
                })
                .flex()
                .h_full()
                .overflow_hidden();
            let shown = side == Some(on);
            let buttons: Vec<_> = actions
                .into_iter()
                .map(|action| {
                    let focus = window
                        .use_keyed_state(
                            (ElementId::from(action.id.clone()), "focus"),
                            cx,
                            |_, cx| cx.focus_handle(),
                        )
                        .read(cx)
                        .clone()
                        .tab_stop(shown && !action.disabled);
                    if shown && !action.disabled {
                        first.get_or_insert_with(|| focus.clone());
                    }
                    self.action(&item.id, action, on, shown, (&focus, &toggle), window, cx)
                })
                .collect();
            group.children(buttons)
        };
        // Behind the surface, so nothing to draw or press while that covers it.
        let rails = (x != 0. || side.is_some()).then(|| {
            let (toggle, opening) = (toggle.clone(), self.opening.clone());
            let left = rail(item.left, SwipeSide::Left, window);
            let right = rail(item.right, SwipeSide::Right, window);
            div()
                .id("rail")
                .cover()
                .flex()
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        toggle.focus(window, cx);
                        opening.set(None, window, cx);
                    }
                })
                .child(left)
                .child(right.ml_auto())
        });
        if focus_actions && let Some(first) = first {
            // It has to be painted before it can take focus.
            window.on_next_frame(move |window, cx| first.focus(window, cx));
        }

        let content = item.content.unwrap_or_else(|| {
            let line =
                |id: &'static str, label: SharedString| div().child(text(label).truncate().id(id));
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap_3()
                .children(item.leading.map(|leading| div().flex_none().child(leading)))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .children(item.title.map(|title| {
                            line("title", title)
                                .type_sm()
                                .medium()
                                .text_color(theme.foreground)
                        }))
                        .children(item.description.map(|description| {
                            line("description", description)
                                .mt_0p5()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                        })),
                )
                .children(item.meta.map(|meta| {
                    div()
                        .flex_none()
                        .type_xs()
                        .medium()
                        .text_color(theme.muted_foreground)
                        .child(text(meta).nowrap().id("meta"))
                }))
                .into_any_element()
        });
        let radius = px(16.);
        let mut surface = div()
            .id("surface")
            .relative()
            .left(px(x))
            .min_h(px(72.))
            .rounded(radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .px_4()
            .py_3()
            // Actions it still covers are out of reach.
            .block_mouse_except_scroll()
            // The row's own corners hide it while the surface is in its place.
            .when(x != 0., |this| {
                let black = alpha(gpui::black(), 0.1);
                this.child(
                    box_shadow(
                        radius,
                        [
                            shadow(0., 1., 3., 0., black),
                            shadow(0., 1., 2., -1., black),
                        ],
                    )
                    .border(1.),
                )
            })
            .child(content);
        if !item.disabled {
            surface = surface.cursor(if held {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            });
            if has_actions {
                surface = surface
                    .child(self.toggle(&item.id, name, side, reach, &state, &toggle, window, cx));
            }
            let (state, opening, id) = (state.clone(), self.opening.clone(), item.id.clone());
            surface = draggable("drag", surface, window, cx, move |event, window, cx| {
                let dragged = state.update(cx, |row, cx| {
                    cx.notify();
                    row.drag(event, reach, motion::now(cx))
                });
                match dragged {
                    Dragged::No => {}
                    Dragged::Started => {
                        if opening.get(cx).is_some_and(|open| open.item != id) {
                            let opening = opening.clone();
                            on_later_frame(motion::now(cx), window, move |window, cx| {
                                opening.set(None, window, cx)
                            });
                        }
                    }
                    Dragged::Ended(velocity) => {
                        let (state, opening, id) = (state.clone(), opening.clone(), id.clone());
                        // As in `motion`, which tells about the end of a drag on the next frame.
                        on_later_frame(motion::now(cx), window, move |window, cx| {
                            let (now, reduce) = (motion::now(cx), motion::reduced_motion(cx));
                            let next = state.update(cx, |row, cx| {
                                cx.notify();
                                let next = reach.release(side, row.x.get(), velocity);
                                row.settle(reach.target(next), velocity, reduce, now);
                                next
                            });
                            let next = next.map(|side| SwipeOpen { item: id, side });
                            opening.set(next, window, cx);
                        });
                    }
                }
            });
        }
        let row = div()
            .id(ElementId::from(item.id))
            .relative()
            .flex_none()
            .overflow_hidden()
            .rounded(radius)
            .bg(theme.muted)
            .children(rails)
            .child(surface);
        let row = effect(row).opacity(if item.disabled { 0.6 } else { 1. });
        if x == 0. {
            row.into_any_element()
        } else {
            row.rounded(radius).clip().into_any_element()
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn action(
        &self,
        item: &SharedString,
        action: SwipeAction,
        side: SwipeSide,
        shown: bool,
        (focus, toggle): (&FocusHandle, &FocusHandle),
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let id = ElementId::from(action.id.clone());
        let (dark, usable) = (theme.dark, shown && !action.disabled);
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && usable;
            let color: Hsla = match action.tone {
                SwipeTone::Neutral if hovered => theme.foreground,
                SwipeTone::Neutral => theme.muted_foreground,
                SwipeTone::Primary => theme.foreground,
                SwipeTone::Success if dark => palette::EMERALD_400.into(),
                SwipeTone::Success => palette::EMERALD_600.into(),
                SwipeTone::Warning if dark => palette::AMBER_400.into(),
                SwipeTone::Warning => palette::AMBER_600.into(),
                SwipeTone::Danger => theme.destructive,
            };
            let background = alpha(theme.background, if hovered { 1. } else { 0. });
            let scale = if pointer.pressed && usable { 0.95 } else { 1. };
            let css = Transition::CSS;
            let color = animated("color", color, css, window, cx);
            let background = animated("background", background, css, window, cx);
            let scale = animated("scale", scale, css, window, cx);
            let ringed = focus_visible("focus-visible", focus, window, cx);
            let icon = div()
                .size_9()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .text_color(color)
                .child(action.icon);
            let button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .h_full()
                .w(px(self.action_width))
                .items_center()
                .justify_center()
                .role(gpui::Role::Button)
                .aria_label(action.label)
                .aria_disabled(action.disabled)
                .track_focus(focus)
                .when(ringed, |this| {
                    this.child(box_shadow(
                        px(0.),
                        [ring(2., theme.background), ring(4., theme.ring)],
                    ))
                })
                .child(effect(icon).transform(crate::Transform::new().scale(scale)));
            let button = if usable {
                let (on_click, on_action) = (action.on_click, self.on_action.clone());
                let (opening, close, toggle) =
                    (self.opening.clone(), self.close_on_action, toggle.clone());
                let focus = focus.clone();
                let event = SwipeActionEvent {
                    item: item.clone(),
                    action: action.id,
                    side,
                };
                pointer
                    .track(button)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| {
                        if let Some(on_click) = &on_click {
                            on_click(window, cx);
                        }
                        if let Some(on_action) = &on_action {
                            on_action(&event, window, cx);
                        }
                        if close {
                            if focus.is_focused(window) {
                                toggle.focus(window, cx);
                            }
                            opening.set(None, window, cx);
                        }
                    })
            } else {
                button
            };
            effect(button).opacity(if action.disabled { 0.5 } else { 1. })
        })
    }

    /// The keyboard's stand-in for the swipe. It only shows while it has focus from there.
    #[expect(clippy::too_many_arguments)]
    fn toggle(
        &self,
        item: &SharedString,
        name: SharedString,
        side: Option<SwipeSide>,
        reach: Reach,
        row: &gpui::Entity<Row>,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let shown = focus_visible("toggle-visible", focus, window, cx);
        let turn = {
            let (row, opening, item) = (row.clone(), self.opening.clone(), item.clone());
            Rc::new(
                move |side: Option<SwipeSide>, window: &mut Window, cx: &mut App| {
                    if side.is_some() && reach.target(side) == 0. {
                        return;
                    }
                    row.update(cx, |row, _| row.focus_actions = side.is_some());
                    let open = side.map(|side| SwipeOpen {
                        item: item.clone(),
                        side,
                    });
                    opening.set(open, window, cx);
                },
            )
        };
        let click = turn.clone();
        div()
            .id("toggle")
            .absolute()
            .right_3()
            .top(gpui::relative(0.5))
            .mt(px(-16.))
            .size_8()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .role(gpui::Role::Button)
            .aria_label(name)
            .aria_expanded(side.is_some())
            .track_focus(focus)
            .when(shown, |this| {
                this.bg(theme.muted)
                    .text_color(theme.muted_foreground)
                    .child(box_shadow(px(16.), [ring(2., theme.ring)]))
                    .child(lucide::ELLIPSIS)
            })
            .on_click(move |event, window, cx| {
                // It is hidden from the pointer.
                if !matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    return;
                }
                let next = match side {
                    Some(_) => None,
                    None if reach.right > 0. => Some(SwipeSide::Right),
                    None => Some(SwipeSide::Left),
                };
                click(next, window, cx);
            })
            .on_key_down(move |event, window, cx| {
                let next = match (event.keystroke.key.as_str(), side) {
                    ("left", Some(SwipeSide::Left)) | ("right", Some(SwipeSide::Right)) => None,
                    ("left", _) => Some(SwipeSide::Right),
                    ("right", _) => Some(SwipeSide::Left),
                    ("escape", Some(_)) => None,
                    _ => return,
                };
                cx.stop_propagation();
                turn(next, window, cx);
            })
    }
}

#[cfg(test)]
mod tests;
