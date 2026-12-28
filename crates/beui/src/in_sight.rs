//! Decoration that never ends, and rests while nobody can see it.

// Only some components use it.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};
use std::panic::Location;

/// Shows `child`, and has the view drawn again and again while `moves` and any of it can be seen.
/// For endless loops, whose time comes from [`elapsed_exact`](crate::motion::elapsed_exact) with
/// `run_for: Some(0.)`. It runs on out of sight, so that they come back where they would have been.
pub(crate) fn in_sight(moves: bool, child: impl IntoElement) -> InSight {
    InSight {
        moves,
        child: child.into_any_element(),
    }
}

/// Takes no part in the layout: its child is where it would be.
pub(crate) struct InSight {
    moves: bool,
    child: AnyElement,
}

impl Element for InSight {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // Some grow, glow or hop out of their box.
        let reach = bounds.dilate(bounds.size.width.min(bounds.size.height));
        let seen = !reach.intersect(&window.content_mask().bounds).is_empty();
        if self.moves && (seen || beui_enhance::displaced()) {
            window.request_animation_frame();
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(all(test, feature = "all"))]
mod tests {
    use super::in_sight;
    use crate::testing::frames;
    use crate::{
        Transform,
        animated_badge::{AnimatedBadge, AnimatedBadgeStatus},
        animated_toast_stack::{AnimatedToastStack, Toast},
        button::{ButtonState, StatefulButton},
        loading_states::{AgentProgress, ReasoningText, ThinkingShimmer},
        message::MessageTyping,
        morphing_search::{MorphingSearchChips, SearchSide},
        prelude::*,
        prompt_input::PromptInput,
        status_bar::{StatusBar, StatusBarDatum},
        todo_list::{TodoItem, TodoItemStatus, TodoList},
    };
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

    type Draw = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;
    /// A name and what draws it.
    type Loop = (&'static str, fn() -> AnyElement);

    /// Loops of which every frame looks different.
    const TURNING: [Loop; 7] = [
        ("progress", || AgentProgress::new("loop").into_any_element()),
        ("badge", || {
            let badge = AnimatedBadge::new("loop").status(AnimatedBadgeStatus::Loading);
            badge.into_any_element()
        }),
        ("button", || {
            let button = StatefulButton::new("loop");
            button.state(ButtonState::Loading).into_any_element()
        }),
        ("tasks", || {
            let task = TodoItem::new("write", "Write").status(TodoItemStatus::InProgress);
            TodoList::new("loop").items([task]).into_any_element()
        }),
        ("toast", || {
            let toasts = AnimatedToastStack::new("loop").toasts([Toast::loading("Saving")]);
            toasts.into_any_element()
        }),
        ("prompt", || {
            let prompt = PromptInput::new("loop").loading(true);
            prompt.into_any_element()
        }),
        ("search", || {
            let search = MorphingSearchChips::new("loop").side(SearchSide::Bottom);
            let search = search.default_open(true).loading(true);
            search.into_any_element()
        }),
    ];
    const OTHERS: [Loop; 4] = [
        ("shimmer", || {
            ThinkingShimmer::new("loop").into_any_element()
        }),
        ("reasoning", || {
            // One phrase, as every other one moves in.
            let text = ReasoningText::new("loop").phrase("Thinking");
            text.into_any_element()
        }),
        ("typing", || MessageTyping::new("loop").into_any_element()),
        // Moves in once it is seen.
        ("bars", || {
            let day = StatusBarDatum::new("monday", "Monday", "operational");
            StatusBar::new("loop", [day]).into_any_element()
        }),
    ];

    /// Scrolls what it draws up by so many pixels, in a box of 300 by 200.
    struct Stage(Rc<Cell<f32>>, Draw);

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let content = div().absolute().w_full().top(px(400. - self.0.get()));
            let content = content.child((self.1)(window, cx));
            div()
                .relative()
                .w(px(300.))
                .h(px(200.))
                .overflow_hidden()
                .child(content)
        }
    }

    fn stage(
        cx: &mut TestAppContext,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> (&mut VisualTestContext, Rc<Cell<f32>>) {
        cx.update(crate::init);
        let scrolled = Rc::new(Cell::new(0.));
        let stage = Stage(scrolled.clone(), Box::new(draw));
        let (_, cx) = cx.add_window_view(move |_, _| stage);
        // What moves as it appears has arrived by then.
        frames(cx, 100);
        (cx, scrolled)
    }

    #[gpui::test]
    fn loops_rest_while_nobody_sees_them(cx: &mut TestAppContext) {
        for (name, draw) in TURNING.into_iter().chain(OTHERS) {
            let (cx, scrolled) = stage(cx, move |_, _| draw());
            assert_eq!(frames(cx, 20), 0, "{name} out of sight");
            scrolled.set(400.);
            cx.update(|window, _| window.refresh());
            assert_eq!(frames(cx, 20), 20, "{name} in sight");
        }
    }

    #[gpui::test]
    fn a_loop_comes_back_where_it_would_have_been(cx: &mut TestAppContext) {
        let shown = Rc::new(Cell::new(0.));
        let (cx, scrolled) = stage(cx, {
            let shown = shown.clone();
            move |window, cx| {
                shown.set(motion::elapsed("loop", (), Some(0.), window, cx));
                in_sight(true, div().size_4()).into_any_element()
            }
        });
        assert_eq!((frames(cx, 50), shown.get()), (0, 0.));
        scrolled.set(400.);
        cx.update(|window, _| window.refresh());
        assert!(
            (shown.get() - 150. * 0.016).abs() < 0.001,
            "{}",
            shown.get()
        );
    }

    /// In an app that stays open over a long weekend.
    #[test]
    fn loops_turn_in_every_frame_after_days() {
        const FRAME: Duration = Duration::from_millis(16);
        for (name, draw) in TURNING {
            let mut cx = beui_enhance::headless_app(Arc::new(()));
            cx.update(crate::init);
            let stage = Stage(Rc::new(Cell::new(400.)), Box::new(move |_, _| draw()));
            let size = gpui::size(px(300.), px(200.));
            let window = cx.open_window(size, |_, cx| cx.new(|_| stage)).unwrap();
            let next = |after, cx: &mut gpui::HeadlessAppContext| {
                cx.advance_clock(after);
                let frame = |_, window: &mut Window, cx: &mut App| window.simulate_next_frame(cx);
                cx.update_window(window.into(), frame).unwrap();
            };
            // What moves as it appears has arrived by then.
            for _ in 0..100 {
                next(FRAME, &mut cx);
            }
            next(Duration::from_secs(4 * 24 * 3600), &mut cx);
            let mut picture = |after| {
                next(after, &mut cx);
                cx.capture_screenshot(window.into()).unwrap()
            };
            let mut before = picture(FRAME);
            for frame in 0..20 {
                let now = picture(FRAME);
                assert!(now != before, "{name} stands still in frame {frame}");
                before = now;
            }
        }
    }

    #[gpui::test]
    fn what_an_effect_moves_may_be_in_sight(cx: &mut TestAppContext) {
        let (cx, _) = stage(cx, |_, _| {
            effect(in_sight(true, div().size_4()))
                .transform(Transform::new().translate(0., -400.))
                .into_any_element()
        });
        assert_eq!(frames(cx, 10), 10);
    }
}
