//! Content that opens and closes under a trigger.

use crate::{interaction::focus_visible, prelude::*, reveal::reveal};
use gpui::{Entity, FocusHandle};
use std::rc::Rc;

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type RenderTrigger = Box<dyn FnOnce(&CollapsibleState, &mut Window, &mut App) -> AnyElement>;

/// A trigger and the content it shows, whose height follows with a spring.
///
/// ```
/// # use beui::{collapsible::*, prelude::*};
/// Collapsible::new("details")
///     .trigger(CollapsibleTrigger::new().label("More details").indicator())
///     .content(CollapsibleContent::new().px_3().child(text("Hidden until you need it.")));
/// ```
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    on_open_change: Option<OnOpenChange>,
    trigger: Option<Trigger>,
    content: Option<CollapsibleContent>,
    style: StyleRefinement,
}

enum Trigger {
    Default(Box<CollapsibleTrigger>),
    Custom(RenderTrigger),
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            disabled: false,
            on_open_change: None,
            trigger: None,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// Controls whether the content shows. Without it the component keeps track itself.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the content shows at first, when uncontrolled.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Ignores toggles, so the content stays as it is.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the new state when the trigger asks for a change.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn trigger(mut self, trigger: CollapsibleTrigger) -> Self {
        self.trigger = Some(Trigger::Default(Box::new(trigger)));
        self
    }

    /// Uses another element as the trigger, such as a [`Button`](crate::button::Button). It has
    /// to call [`CollapsibleState::toggle`] when clicked.
    pub fn custom_trigger<E: IntoElement>(
        mut self,
        render: impl FnOnce(&CollapsibleState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trigger = Some(Trigger::Custom(Box::new(|state, window, cx| {
            render(state, window, cx).into_any_element()
        })));
        self
    }

    pub fn content(mut self, content: CollapsibleContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a custom trigger needs to know and do.
#[derive(Clone)]
pub struct CollapsibleState {
    pub open: bool,
    pub disabled: bool,
    /// Track it on the trigger, which takes the focus over from content that closes.
    pub focus: FocusHandle,
    own: Option<Entity<bool>>,
    on_open_change: Option<OnOpenChange>,
}

impl CollapsibleState {
    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        // Two clicks can arrive before the next frame.
        let now = self.own.as_ref().map_or(self.open, |own| *own.read(cx));
        if self.disabled || open == now {
            return;
        }
        if let Some(own) = &self.own {
            own.update(cx, |own, cx| {
                *own = open;
                cx.notify();
            });
        }
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change(open, window, cx);
        }
    }

    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        let now = self.own.as_ref().map_or(self.open, |own| *own.read(cx));
        self.set_open(!now, window, cx);
    }
}

/// The row that toggles a [`Collapsible`].
#[derive(Default)]
pub struct CollapsibleTrigger {
    label: Option<SharedString>,
    disabled: bool,
    indicator: Option<Icon>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CollapsibleTrigger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a text child, and names the trigger for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.label.get_or_insert_with(|| label.clone());
        self.child(text(label))
    }

    /// Names a trigger that has no text.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Stops this trigger only; [`Collapsible::disabled`] stops every change.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Ends the row with a chevron that turns over when the content opens.
    pub fn indicator(self) -> Self {
        self.indicator_icon(lucide::CHEVRON_DOWN)
    }

    /// Like [`indicator`](Self::indicator) with another icon.
    pub fn indicator_icon(mut self, icon: Icon) -> Self {
        self.indicator = Some(icon);
        self
    }

    fn render(self, state: &CollapsibleState, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let disabled = self.disabled || state.disabled;
        let pointer = pointer("trigger-pointer", window, cx);
        let background = if pointer.hovered && !disabled {
            alpha(theme.muted, 0.6)
        } else {
            gpui::transparent_black()
        };
        let background = animated("trigger-hover", background, Transition::CSS, window, cx);
        let turn = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT_FROM_REST
        };
        let degrees = if state.open { 180. } else { 0. };
        let degrees = animated("indicator", degrees, turn, window, cx);
        let focused = focus_visible("focus-ring", &state.focus, window, cx);
        let mut row = div()
            .id("trigger")
            .relative()
            .flex()
            .min_h_10()
            .w_full()
            .items_center()
            .gap_3()
            .rounded_2xl()
            .px_3()
            .py_2()
            .type_sm()
            .medium()
            .bg(background)
            .role(gpui::Role::Button)
            .aria_expanded(state.open)
            .when_some(self.label, |this, label| this.aria_label(label))
            .when(focused, |this| {
                this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
            })
            .when(disabled, |this| this.opacity(0.5));
        row.style().refine(&self.style);
        if !disabled {
            let state = state.clone();
            row = pointer
                .track(row)
                .track_focus(&state.focus)
                .on_click(move |_, window, cx| state.toggle(window, cx));
        }
        row.children(self.children)
            .when_some(self.indicator, |this, icon| {
                this.child(
                    icon.size_4()
                        .rotate(degrees)
                        .ml_auto()
                        .text_color(theme.muted_foreground),
                )
            })
            .into_any_element()
    }
}

impl ParentElement for CollapsibleTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CollapsibleTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a [`Collapsible`] shows when open. Its styles, such as padding, are part of the height.
#[derive(Default)]
pub struct CollapsibleContent {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CollapsibleContent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for CollapsibleContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for CollapsibleContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// beUI keeps closed content a pixel high.
const CLOSED: Pixels = px(1.);

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("open", cx, |_, _| self.default_open);
            let focus =
                window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
            let inside = window.use_keyed_state("content-focus", cx, |_, cx| cx.focus_handle());
            let inside = inside.read(cx).clone();
            let state = CollapsibleState {
                open: self.open.unwrap_or(*own.read(cx)),
                disabled: self.disabled,
                focus: focus.read(cx).clone(),
                own: self.open.is_none().then_some(own),
                on_open_change: self.on_open_change,
            };
            let open = state.open;
            if !open && inside.contains_focused(window, cx) {
                state.focus.focus(window, cx);
            }
            let mut label = None;
            let trigger = self.trigger.map(|trigger| match trigger {
                Trigger::Default(trigger) => {
                    label = trigger.label.clone();
                    trigger.render(&state, window, cx)
                }
                Trigger::Custom(render) => render(&state, window, cx),
            });
            let content = self.content.map(|content| {
                let fade = Transition::tween(if open { 0.18 } else { 0.12 }, Ease::OUT);
                let opacity = if open { 1. } else { 0. };
                let opacity = animated("fade", opacity, fade, window, cx);
                let mut region = div()
                    .id("content")
                    .track_focus(&inside)
                    .role(gpui::Role::Region)
                    .when_some(label, |this, label| this.aria_label(label));
                region.style().refine(&content.style);
                let region = effect(region.children(content.children)).opacity(opacity);
                let transition = if motion::reduced_motion(cx) {
                    Transition::NONE
                } else {
                    motion::SPRING_LAYOUT_FROM_REST
                };
                reveal("height", open, CLOSED, transition, region, window, cx)
            });
            let mut root = div().id(id).relative().w_full();
            root.style().refine(&self.style);
            root.children(trigger).children(content)
        })
    }
}
