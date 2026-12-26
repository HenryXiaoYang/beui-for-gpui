//! Content that opens and closes under a trigger.

use crate::{interaction::focus_visible, modal::inert, prelude::*, reveal::reveal};
use gpui::{Entity, FocusHandle};
use std::rc::Rc;

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type RenderTrigger = Box<dyn FnOnce(&CollapsibleState, &mut Window, &mut App) -> AnyElement>;

/// A trigger and the content it shows, whose height follows with a spring.
///
/// ```
/// # use beui::{collapsible::*, prelude::*};
/// Collapsible::new("details")
///     .trigger(CollapsibleTrigger::new().label("More details").indicator(true))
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
    /// Closed, without a trigger or content. Whether it is open is kept under `id`, so it must be
    /// unique among its siblings.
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

    /// The row that is always visible and toggles the content. It takes the place of a
    /// [`custom_trigger`](Self::custom_trigger), and the other way round.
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

    /// What the trigger shows and hides. For a button in it that closes it, keep the state yourself
    /// with [`open`](Self::open).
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
    /// Whether the content shows, as of this frame.
    pub open: bool,
    /// Whether the whole [`Collapsible`] is disabled. [`toggle`](Self::toggle) does nothing then,
    /// but dimming a custom trigger is up to you.
    pub disabled: bool,
    /// Track it on the trigger, which takes the focus over from content that closes.
    pub focus: FocusHandle,
    own: Option<Entity<bool>>,
    on_open_change: Option<OnOpenChange>,
}

impl CollapsibleState {
    /// Opens or closes the content and calls [`Collapsible::on_open_change`]. Does nothing while
    /// disabled or if it already is like that. A controlled one only reports.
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

    /// Opens the content if it is closed and closes it if it is open, as
    /// [`set_open`](Self::set_open) does. Call it from the trigger's click.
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
    /// An empty row, at least 40px high. Without a [`label`](Self::label) or an
    /// [`aria_label`](Self::aria_label) it has no name for screen readers.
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
    pub fn indicator(mut self, indicator: bool) -> Self {
        self.indicator = indicator.then_some(lucide::CHEVRON_DOWN);
        self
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
        let focused = focus_visible("focus-ring", &state.focus, window, cx) && !disabled;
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
            // Disabled with the focus, it keeps its place for Tab.
            .track_focus(&state.focus.clone().tab_stop(!disabled));
        row.style().refine(&self.style);
        let row = pointer.track(row).map(|this| {
            if disabled {
                this.opacity(0.5).aria(|node| node.set_disabled())
            } else {
                let state = state.clone();
                this.on_click(move |_, window, cx| state.toggle(window, cx))
            }
        });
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
    /// Starts empty and without padding; add children and styles.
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
                let region = inert(region, !open);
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::{
        cell::{Cell, RefCell},
        time::Duration,
    };

    struct Page(Rc<dyn Fn() -> AnyElement>);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let page = div().size_full().child((self.0)());
            crate::interaction::browser_focus(page, window, cx)
        }
    }

    fn stage(
        cx: &mut TestAppContext,
        draw: impl Fn() -> AnyElement + 'static,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(move |_, _| Page(Rc::new(draw)));
        cx.simulate_resize(size(px(400.), px(400.)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Lets frames of 16ms pass, and says how many asked for another one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        (0..count)
            .filter(|_| {
                cx.executor().advance_clock(Duration::from_millis(16));
                let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
                cx.run_until_parked();
                asked > 0
            })
            .count()
    }

    fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
        cx.simulate_click(point(px(x), px(y)), gpui::Modifiers::default());
        frames(cx, 1);
    }

    fn key(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        let keystroke = gpui::Keystroke::parse(key).expect("a key");
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        frames(cx, 1);
    }

    fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
        cx.update(|window, cx| window.focused(cx))
    }

    type Log = Rc<RefCell<Vec<String>>>;

    fn lines(log: &Log) -> String {
        log.take().join(" ")
    }

    /// A collapsible with something to press in it, both 40px high, and a place to tab to after it.
    fn details(
        state: Rc<Cell<usize>>,
        log: &Log,
        cx: &mut TestAppContext,
    ) -> impl Fn() -> AnyElement + use<> {
        let [inside, after] = [0, 1].map(|_| cx.update(|cx| cx.focus_handle().tab_stop(true)));
        let log = log.clone();
        move || {
            let (opened, pressed) = (log.clone(), log.clone());
            let inside = div().id("inside").h(px(40.)).track_focus(&inside);
            let inside = inside.on_click(move |_, _, _| pressed.borrow_mut().push("inside".into()));
            let details = Collapsible::new("details")
                .disabled(state.get() == 1)
                .map(|this| {
                    if state.get() == 2 {
                        this.open(true)
                    } else {
                        this
                    }
                })
                .on_open_change(move |open, _, _| opened.borrow_mut().push(open.to_string()))
                .trigger(CollapsibleTrigger::new().label("Details").indicator(true))
                .content(CollapsibleContent::new().child(inside));
            let after = div().id("after").h(px(40.)).track_focus(&after);
            div().child(details).child(after).into_any_element()
        }
    }

    #[gpui::test]
    fn content_only_takes_input_while_open(cx: &mut TestAppContext) {
        let log = Log::default();
        let page = details(Rc::default(), &log, cx);
        let cx = stage(cx, page);
        click(cx, 20., 20.);
        assert!(frames(cx, 120) < 119, "it comes to rest");
        click(cx, 20., 60.);
        assert_eq!(lines(&log), "true inside");
        click(cx, 20., 20.);
        // Still on its way out.
        click(cx, 20., 50.);
        assert_eq!(lines(&log), "false");
    }

    #[gpui::test]
    fn focus_goes_to_the_trigger_as_the_content_closes(cx: &mut TestAppContext) {
        let log = Log::default();
        let page = details(Rc::default(), &log, cx);
        let cx = stage(cx, page);
        key(cx, "tab");
        let trigger = focused(cx);
        key(cx, "enter");
        frames(cx, 60);
        key(cx, "tab");
        assert_ne!(focused(cx), trigger);
        click(cx, 20., 20.);
        frames(cx, 2);
        assert_eq!(focused(cx), trigger);
        assert_eq!(lines(&log), "true false");
    }

    #[gpui::test]
    fn disabled_with_the_focus_it_keeps_its_place(cx: &mut TestAppContext) {
        let (log, state) = (Log::default(), Rc::new(Cell::new(0)));
        let page = details(state.clone(), &log, cx);
        let cx = stage(cx, page);
        key(cx, "tab");
        let trigger = focused(cx);
        state.set(1);
        redraw(cx);
        key(cx, "enter");
        click(cx, 20., 20.);
        assert_eq!((focused(cx), lines(&log)), (trigger.clone(), String::new()));
        key(cx, "tab");
        assert_ne!(focused(cx), trigger);
        key(cx, "tab");
        assert_ne!(focused(cx), trigger);
    }

    #[gpui::test]
    fn the_app_can_keep_it_open(cx: &mut TestAppContext) {
        let (log, state) = (Log::default(), Rc::new(Cell::new(2)));
        let page = details(state, &log, cx);
        let cx = stage(cx, page);
        click(cx, 20., 20.);
        click(cx, 20., 60.);
        assert_eq!(lines(&log), "false inside");
    }

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, _| window.refresh());
        frames(cx, 1);
    }
}
