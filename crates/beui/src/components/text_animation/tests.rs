use super::*;
use crate::interaction::in_view;
use gpui::{Context, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

type Draw = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

fn stage(
    cx: &mut TestAppContext,
    draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(crate::init);
    let (_, cx) = cx.add_window_view(move |_, _| Stage(Box::new(draw)));
    cx.simulate_resize(size(px(400.), px(300.)));
    cx
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

#[gpui::test]
fn in_view_needs_two_fifths_and_can_forget(cx: &mut TestAppContext) {
    let top = std::rc::Rc::new(std::cell::Cell::new(5000.));
    let seen = std::rc::Rc::new(std::cell::Cell::new([false; 2]));
    let cx = stage(cx, {
        let (top, seen) = (top.clone(), seen.clone());
        move |window, cx| {
            let mut now = [false; 2];
            let boxes = [true, false].map(|once| {
                window.with_id(("box", once as usize), |window| {
                    let view = in_view("in-view", VISIBLE, window, cx).once(once);
                    now[usize::from(!once)] = view.seen(cx);
                    let place = div().absolute().top(px(top.get())).size(px(100.));
                    place.child(view.probe())
                })
            });
            seen.set(now);
            div().size_full().children(boxes).into_any_element()
        }
    });
    for (at, expected) in [
        (261., [false, false]),
        (259., [true, true]),
        (301., [true, false]),
    ] {
        top.set(at);
        cx.update(|window, _| window.refresh());
        frames(cx, 3);
        assert_eq!(seen.get(), expected, "at {at}");
    }
}

#[gpui::test]
fn nothing_to_say_is_fine(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        div()
            .child(TextReveal::new("reveal", ""))
            .child(TextReveal::lines("lines", ["", "  ", "\t a"]).split(TextRevealSplit::Char))
            .child(TextReveal::lines("none", [""; 0]).while_in_view(true))
            .child(TextShimmer::new("shimmer", "").duration(Duration::ZERO))
            .child(TextCascade::new("cascade", ""))
            .child(TextScramble::new("scramble", "").duration(Duration::ZERO))
            .child(ChromaticTextReveal::new("words", "", [""; 0]))
            .child(ChromaticTextReveal::new("word", "", [""]).duration(Duration::ZERO))
            .into_any_element()
    });
    frames(cx, 100);
}

#[gpui::test]
fn a_scramble_ends_with_its_last_text(cx: &mut TestAppContext) {
    let target = std::rc::Rc::new(std::cell::Cell::new("one"));
    let shown = std::rc::Rc::new(std::cell::RefCell::new(SharedString::default()));
    let cx = stage(cx, {
        let (target, shown) = (target.clone(), shown.clone());
        move |window, cx| {
            let scramble = scramble::Scramble::default();
            *shown.borrow_mut() = scramble.show("text", target.get().into(), window, cx);
            div().into_any_element()
        }
    });
    let change = |text, cx: &mut VisualTestContext| {
        target.set(text);
        cx.update(|window, _| window.refresh());
        frames(cx, 2);
    };
    assert_eq!(&*shown.borrow(), "one");
    change("two words", cx);
    let halfway = shown.borrow().clone();
    assert!(halfway != "one" && halfway != "two words" && &halfway[3..4] == " ");
    change("three", cx);
    frames(cx, 40);
    assert_eq!(&*shown.borrow(), "three");
}

/// How many frames were asked for in the next `count`.
fn asked(cx: &mut VisualTestContext, count: usize) -> usize {
    let mut asked = 0;
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        asked += cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    asked
}

#[gpui::test]
fn nothing_is_drawn_while_nothing_moves(cx: &mut TestAppContext) {
    let cx = stage(cx, |_, _| {
        div()
            .child(
                ChromaticTextReveal::new("words", "It is", ["one.", "two."])
                    .pause_duration(Duration::from_secs(5)),
            )
            .child(TextReveal::new("reveal", "One two").split(TextRevealSplit::Char))
            .child(TextReveal::new("seen", "One two").while_in_view(true))
            .child(TextCascade::new("cascade", "One two"))
            .child(TextScramble::new("scramble", "One two"))
            .into_any_element()
    });
    assert!(asked(cx, 60) > 0);
    frames(cx, 130);
    assert_eq!(asked(cx, 60), 0, "the first word has arrived");
    assert!(asked(cx, 200) > 0, "the second one comes");
}

#[gpui::test]
fn a_screen_reader_reads_the_text(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || TextReveal::new("title", "Hello there"));
    assert!(tree.contains(r#"Label ="Hello there""#), "{tree}");
}
