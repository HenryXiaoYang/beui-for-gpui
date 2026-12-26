use super::*;
use gpui::{
    Context, KeyUpEvent, Keystroke, Modifiers, MouseButton, Point, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

/// In a stage of 400 by 400 pixels.
const TRIGGER_AT: Point<Pixels> = Point {
    x: px(360.),
    y: px(360.),
};
const SUBMIT_AT: Point<Pixels> = Point {
    x: px(302.),
    y: px(355.),
};
const RETRY_AT: Point<Pixels> = Point {
    x: px(224.),
    y: px(340.),
};

/// Its first submission fails; each takes 500 milliseconds.
struct Stage {
    shows: bool,
    asked: Vec<SharedString>,
    sent: usize,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let widget = FeedbackWidget::new("feedback").on_submit(move |data, _, cx| {
            let nth = this.update(cx, |this, _| {
                this.asked.push(data.message);
                this.asked.len()
            });
            let this = this.clone();
            cx.spawn(async move |cx| {
                let timer = cx.background_executor().timer(Duration::from_millis(500));
                timer.await;
                if nth == 1 {
                    return Err(());
                }
                this.update(cx, |this, _| this.sent += 1);
                Ok(())
            })
        });
        div()
            .relative()
            .size(px(400.))
            .children(self.shows.then_some(widget))
    }
}

fn stage(cx: &mut TestAppContext) -> (Entity<Stage>, &mut VisualTestContext) {
    cx.update(crate::init);
    cx.add_window_view(|_, _| Stage {
        shows: true,
        asked: Vec::new(),
        sent: 0,
    })
}

fn wait(cx: &mut VisualTestContext, milliseconds: u64) {
    for _ in 0..milliseconds / 16 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(at: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
}

fn asked(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> Vec<SharedString> {
    stage.read_with(cx, |stage, _| stage.asked.clone())
}

#[gpui::test]
fn a_failed_message_is_kept_and_sent_again_once(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    click(TRIGGER_AT, cx);
    wait(cx, 500);
    cx.simulate_input("  ");
    click(SUBMIT_AT, cx);
    assert!(asked(&stage, cx).is_empty(), "a blank message is not sent");

    click(point(px(200.), px(240.)), cx);
    cx.simulate_input("Hi");
    wait(cx, 32);
    for _ in 0..3 {
        click(SUBMIT_AT, cx);
        wait(cx, 32);
    }
    assert_eq!(asked(&stage, cx), ["  Hi"]);
    let tree = crate::aria::testing::tree(cx);
    for line in [
        r#"Button "Sending" disabled busy"#,
        r#"Button "Cancel" disabled"#,
    ] {
        assert!(tree.contains(line), "{tree}");
    }
    wait(cx, 900);
    let tree = crate::aria::testing::tree(cx);
    assert!(tree.contains(" assertive"), "{tree}");
    click(RETRY_AT, cx);
    click(RETRY_AT, cx);
    wait(cx, 550);
    // The form is leaving, with its button where it was.
    click(SUBMIT_AT, cx);
    wait(cx, 300);
    assert_eq!(asked(&stage, cx), ["  Hi", "  Hi"]);
    assert_eq!(stage.read_with(cx, |stage, _| stage.sent), 1);
    let tree = crate::aria::testing::tree(cx);
    assert!(tree.contains(" polite"), "{tree}");
}

#[gpui::test]
fn focus_goes_in_and_comes_back(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| window.focused(cx));
    click(TRIGGER_AT, cx);
    let trigger = focused(cx);
    assert!(trigger.is_some());
    wait(cx, 500);
    assert_ne!(focused(cx), trigger);
    cx.simulate_input("Hi");
    cx.simulate_keystrokes("escape");
    wait(cx, 500);
    assert_eq!(focused(cx), trigger);

    cx.simulate_keystrokes("enter");
    let keystroke = Keystroke::parse("enter").expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    wait(cx, 500);
    assert_ne!(focused(cx), trigger);
    click(SUBMIT_AT, cx);
    assert!(asked(&stage, cx).is_empty(), "closing clears the message");
}

#[gpui::test]
fn an_answer_does_not_replace_a_new_message(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    click(TRIGGER_AT, cx);
    wait(cx, 500);
    cx.simulate_input("one");
    wait(cx, 32);
    click(SUBMIT_AT, cx);
    wait(cx, 32);
    cx.simulate_keystrokes("escape");
    // The cross closes it even so.
    click(point(px(352.), px(194.)), cx);
    wait(cx, 100);
    click(TRIGGER_AT, cx);
    wait(cx, 450);
    cx.simulate_input("two");
    wait(cx, 32);
    click(SUBMIT_AT, cx);
    assert_eq!(asked(&stage, cx), ["one", "two"]);
}

#[gpui::test]
fn it_is_sent_though_the_widget_is_gone(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    stage.update(cx, |stage, _| stage.asked.push("".into()));
    click(TRIGGER_AT, cx);
    wait(cx, 500);
    let long = "long words ".repeat(2000);
    cx.write_to_clipboard(gpui::ClipboardItem::new_string(long));
    cx.simulate_keystrokes("cmd-v");
    wait(cx, 32);
    click(SUBMIT_AT, cx);
    wait(cx, 100);
    stage.update(cx, |stage, cx| {
        stage.shows = false;
        cx.notify();
    });
    wait(cx, 600);
    assert_eq!(stage.read_with(cx, |stage, _| stage.sent), 1);
}
