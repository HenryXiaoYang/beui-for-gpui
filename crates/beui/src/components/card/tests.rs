use super::*;
use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[test]
fn a_target_reaches_the_cards_edges_and_no_less_than_its_own() {
    let card = Bounds::new(point(px(10.), px(20.)), size(px(300.), px(80.)));
    let control = Bounds::new(point(px(274.), px(36.)), size(px(20.), px(20.)));
    let edges = reach(card, control);
    assert_eq!(
        [edges.top, edges.right, edges.bottom, edges.left],
        [px(16.), px(16.), px(44.), px(264.)]
    );
    let outside = Bounds::new(point(px(0.), px(0.)), size(px(400.), px(200.)));
    assert_eq!(reach(card, outside), Edges::default());
}

/// A card of 300 by 200 with a link above its target, in the header, and a button in the footer.
#[derive(Default)]
struct Stage {
    log: Vec<&'static str>,
    pressed: bool,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let control = |name: &'static str, stops: bool| {
            let stage = cx.entity();
            div()
                .id(name)
                .tab_index(0)
                .size_5()
                .on_click(move |_, _, cx| stage.update(cx, |stage, _| stage.log.push(name)))
                .when(stops, |this| {
                    this.on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                })
        };
        let card = Card::new("card")
            .interactive(true)
            .w(px(300.))
            .h(px(200.))
            .overflow_hidden()
            .child(
                CardHeader::new()
                    .child(
                        CardTitle::new("Invoice").child(above_card_target(control("link", false))),
                    )
                    .description("Itemised")
                    .action(card_target(control("target", false))),
            )
            .child(CardFooter::new().child(above_card_target(control("button", true))));
        // Where the card keeps its state.
        self.pressed = window.with_id(std::any::type_name::<Card>(), |window| {
            window.with_id("card", |window| {
                *window.use_keyed_state("press", cx, |_, _| false).read(cx)
            })
        });
        crate::interaction::browser_focus(div(), window, cx)
            .size_full()
            .child(card)
    }
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn stage(cx: &mut TestAppContext) -> (Entity<Stage>, &mut VisualTestContext) {
    cx.update(crate::init);
    let (stage, cx) = cx.add_window_view(|_, _| Stage::default());
    cx.simulate_resize(size(px(500.), px(400.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 4);
    (stage, cx)
}

/// What a click reaches, and whether the card was held meanwhile.
fn click(
    stage: &Entity<Stage>,
    x: f32,
    y: f32,
    cx: &mut VisualTestContext,
) -> (Vec<&'static str>, bool) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
    let held = stage.read_with(cx, |stage, _| stage.pressed);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
    assert!(!stage.read_with(cx, |stage, _| stage.pressed), "let go");
    let log = stage.update(cx, |stage, _| std::mem::take(&mut stage.log));
    (log, held)
}

#[gpui::test]
fn a_click_reaches_the_target_or_the_control_above_it(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    assert_eq!(click(&stage, 150., 120., cx), (vec!["target"], true));
    assert_eq!(click(&stage, 3., 195., cx), (vec!["target"], true));
    assert_eq!(click(&stage, 320., 120., cx), (vec![], false));
    // After the title and a gap.
    let link = (24..200).step_by(4).filter(|x| {
        let (log, held) = click(&stage, *x as f32, 36., cx);
        assert!(held);
        assert_eq!(log.len(), 1, "{log:?}");
        log == ["link"]
    });
    assert_eq!(link.count(), 5);
    let button = (72..200).step_by(4).filter(|y| {
        let (log, held) = click(&stage, 30., *y as f32, cx);
        assert!(held);
        assert_eq!(log.len(), 1, "{log:?}");
        log == ["button"]
    });
    assert_eq!(button.count(), 5);
}

#[gpui::test]
fn every_control_in_a_card_works_by_keyboard_and_does_not_press_it(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    for _ in 0..3 {
        cx.simulate_keystrokes("tab enter");
        frames(cx, 1);
        assert!(!stage.read_with(cx, |stage, _| stage.pressed));
        let keystroke = gpui::Keystroke::parse("enter").expect("a key");
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
    }
    let log = stage.update(cx, |stage, _| std::mem::take(&mut stage.log));
    assert_eq!(log.len(), 3, "{log:?}");
    assert_eq!(log[0], "target");
}

#[gpui::test]
fn its_texts_are_read(cx: &mut TestAppContext) {
    let card = || {
        let header = CardHeader::new().title("Invoice").description("Due in May");
        let section = CardHeader::new().child(CardTitle::new("Plan").heading(3));
        Card::new("card").child(header).child(section)
    };
    let expected = "Label =\"Invoice\"\nLabel =\"Due in May\"\nHeading \"Plan\"\n";
    assert_eq!(crate::aria::testing::read(cx, card), expected);
}

#[gpui::test]
fn parts_can_say_the_same(cx: &mut TestAppContext) {
    let card = || {
        let header = || {
            let title = CardTitle::new("Pro").heading(3);
            CardHeader::new().child(title).description("Pro")
        };
        let small = CardHeader::new().title("Pro").description("Pro");
        let card = Card::new("plan").child(header()).child(header());
        card.child(small)
    };
    let read = crate::aria::testing::read(cx, card);
    assert_eq!(read.matches("Pro").count(), 6, "{read}");
}
