use super::*;
use gpui::{
    Context, KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels, Point, Render, TestAppContext,
    VisualTestContext,
};

struct Stage {
    controlled: Option<bool>,
    many: usize,
    room: Pixels,
    heard: Vec<String>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hear = || {
            let this = cx.entity();
            move |what: String, cx: &mut App| this.update(cx, |this, _| this.heard.push(what))
        };
        let (own, any, change) = (hear(), hear(), hear());
        let many = (0..self.many).map(|nth| {
            let label = "Quite a long label".repeat(nth % 9);
            ExpandableActionBarItem::new(format!("{nth}"), label).badge("")
        });
        let mut bar = ExpandableActionBar::new("bar")
            .item(
                ExpandableActionBarItem::new("copy", "Copy")
                    .on_click(move |_, cx| own("own".into(), cx)),
            )
            .item(ExpandableActionBarItem::new("cut", "Cut").disabled(true))
            .item(ExpandableActionBarItem::new("paste", "Paste").shortcut("P"))
            .items(many)
            .on_action(move |id, _, cx| any(id.to_string(), cx))
            .on_expanded_change(move |expanded, _, cx| change(expanded.to_string(), cx));
        if let Some(expanded) = self.controlled {
            bar = bar.expanded(expanded);
        }
        let root = crate::interaction::browser_focus(div(), window, cx);
        root.size_full().child(div().flex().w(self.room).child(bar))
    }
}

fn stage(
    controlled: Option<bool>,
    many: usize,
    room: Pixels,
    cx: &mut TestAppContext,
) -> (Entity<Stage>, &mut VisualTestContext) {
    cx.update(crate::init);
    cx.add_window_view(|_, _| Stage {
        controlled,
        many,
        room,
        heard: Vec::new(),
    })
}

fn wait(cx: &mut VisualTestContext, milliseconds: u64) {
    for _ in 0..milliseconds / 16 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn point_at(x: f32, y: f32, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
}

fn enter(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("enter");
    let keystroke = Keystroke::parse("enter").expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
}

fn heard(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> Vec<String> {
    stage.update(cx, |stage, _| std::mem::take(&mut stage.heard))
}

#[gpui::test]
fn the_keyboard_expands_runs_and_moves_on(cx: &mut TestAppContext) {
    let (stage, cx) = stage(None, 0, px(600.), cx);
    cx.simulate_keystrokes("tab");
    wait(cx, 32);
    assert_eq!(heard(&stage, cx), ["true"]);
    enter(cx);
    wait(cx, 200);
    assert_eq!(heard(&stage, cx), ["own", "copy", "false"]);
    // Past the disabled one.
    cx.simulate_keystrokes("tab");
    wait(cx, 32);
    enter(cx);
    wait(cx, 200);
    assert_eq!(heard(&stage, cx), ["true", "paste", "false"]);
}

#[gpui::test]
fn it_collapses_as_the_pointer_leaves_after_a_key_press(cx: &mut TestAppContext) {
    let (stage, cx) = stage(None, 0, px(600.), cx);
    point_at(20., 20., cx);
    wait(cx, 32);
    cx.simulate_keystrokes("tab");
    wait(cx, 200);
    assert_eq!(heard(&stage, cx), ["true"]);
    // Back within the delay.
    point_at(20., 300., cx);
    wait(cx, 48);
    point_at(20., 20., cx);
    wait(cx, 200);
    assert!(heard(&stage, cx).is_empty());
    point_at(20., 300., cx);
    wait(cx, 200);
    assert_eq!(heard(&stage, cx), ["false"]);
}

#[gpui::test]
fn a_controlled_bar_only_asks(cx: &mut TestAppContext) {
    let (stage, cx) = stage(Some(false), 0, px(600.), cx);
    point_at(20., 20., cx);
    wait(cx, 32);
    assert_eq!(heard(&stage, cx), ["true"]);
    cx.simulate_mouse_down(
        point(px(20.), px(20.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        point(px(20.), px(20.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    // The press gives it the focus, for which it asks again.
    assert_eq!(heard(&stage, cx), ["true", "own", "copy"]);
}

#[gpui::test]
fn many_actions_scroll_in_little_room_and_can_go(cx: &mut TestAppContext) {
    let (stage, cx) = stage(None, 300, px(200.), cx);
    cx.simulate_keystrokes("shift-tab");
    wait(cx, 1000);
    // The last one has scrolled into view.
    let at: Point<Pixels> = point(px(150.), px(22.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    assert_eq!(heard(&stage, cx), ["true", "299"]);
    stage.update(cx, |stage, cx| {
        stage.many = 0;
        cx.notify();
    });
    point_at(150., 300., cx);
    wait(cx, 300);
    assert_eq!(heard(&stage, cx), ["false"]);
}

#[gpui::test]
fn a_screen_reader_knows_a_disabled_action(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        ExpandableActionBar::new("bar")
            .item(ExpandableActionBarItem::new("copy", "Copy").disabled(true))
    });
    assert!(tree.contains(r#"Button "Copy" disabled"#), "{tree}");
}
