use super::*;
use crate::testing::frames;
use gpui::{
    Context, Global, Modifiers, MouseButton, Point, Render, TestAppContext, VisualTestContext,
};

#[derive(Default)]
struct Setup {
    /// The caller's own order, when it keeps it.
    items: Option<Vec<SharedString>>,
    refuses: bool,
    disabled: bool,
    scroll: ScrollHandle,
    seen: Vec<String>,
}

impl Global for Setup {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let setup = cx.global::<Setup>();
        let list = SortableList::new("list", SharedString::clone, SharedString::clone)
            .default_items(["a", "b", "c", "d"].map(SharedString::from))
            .render_item(|id, _, _, _| {
                let name = id.to_string();
                let label = text(id.clone()).id("label");
                div().debug_selector(|| name).child(label)
            })
            .disabled(setup.disabled)
            .scroll_handle(&setup.scroll)
            .on_items_change(|items, _, cx| {
                let setup = cx.global_mut::<Setup>();
                setup.seen.push(items.concat());
                if !setup.refuses && setup.items.is_some() {
                    setup.items = Some(items.to_vec());
                }
                cx.refresh_windows();
            });
        let list = match &setup.items {
            Some(items) => list.items(items.clone()),
            None => list,
        };
        // Rows are 62 high and 8 apart.
        let page = div()
            .id("page")
            .size_full()
            .track_scroll(&setup.scroll)
            .overflow_y_scroll()
            .child(list)
            .child(div().h(px(3000.)));
        crate::interaction::browser_focus(div().size_full(), window, cx).child(page)
    }
}

fn stage(setup: Setup, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(setup);
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    frames(cx, 2);
    cx
}

/// On the handle of a row.
fn grip(row: usize) -> Point<Pixels> {
    point(px(30.), px(31. + 70. * row as f32))
}

fn drag(cx: &mut VisualTestContext, from: usize, by: f32) {
    let at = grip(from);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    for step in 1..=10 {
        let to = at + point(px(0.), px(by * step as f32 / 10.));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        frames(cx, 1);
    }
}

fn drop_at(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 60);
}

fn seen(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Setup>().seen))
}

#[gpui::test]
fn dragging_passes_one_row_at_a_time(cx: &mut TestAppContext) {
    let cx = stage(Setup::default(), cx);
    drag(cx, 0, 150.);
    drop_at(cx, grip(0) + point(px(0.), px(150.)));
    assert_eq!(seen(cx), ["bacd", "bcad"]);
    // The row is where it was dropped.
    drag(cx, 2, -140.);
    drop_at(cx, grip(0));
    assert_eq!(seen(cx), ["bacd", "abcd"]);
    // Enough for a press, not for a drag.
    drag(cx, 0, 2.);
    drop_at(cx, grip(0));
    assert!(seen(cx).is_empty());
}

#[gpui::test]
fn keys_move_the_row_and_undo_takes_it_back(cx: &mut TestAppContext) {
    let cx = stage(Setup::default(), cx);
    cx.simulate_keystrokes("tab down down end up home up alt-down");
    assert_eq!(seen(cx), ["bacd", "bcad", "bcda", "bcad", "abcd"]);
    // Past the other handles, to Undo.
    cx.simulate_keystrokes("tab tab tab tab enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").expect("a key"),
    });
    frames(cx, 1);
    assert_eq!(seen(cx), ["bcad"]);
    // It gives the focus to the first row that went back, and has nothing left to undo.
    cx.simulate_keystrokes("up");
    assert!(seen(cx).is_empty(), "b is first already");
    cx.simulate_keystrokes("down");
    assert_eq!(seen(cx), ["cbad"]);
}

#[gpui::test]
fn a_caller_can_keep_the_order_or_refuse_another(cx: &mut TestAppContext) {
    let items = || Some(["x", "y"].map(SharedString::from).to_vec());
    let setup = Setup {
        items: items(),
        ..Setup::default()
    };
    let cx = stage(setup, cx);
    cx.simulate_keystrokes("tab down");
    frames(cx, 1);
    assert_eq!(seen(cx), ["yx"]);
    cx.update(|_, cx| {
        let setup = cx.global_mut::<Setup>();
        (setup.items, setup.refuses) = (items(), true);
        cx.refresh_windows();
    });
    frames(cx, 1);
    drag(cx, 0, 60.);
    drop_at(cx, grip(1));
    let asked = seen(cx);
    assert!(!asked.is_empty() && asked.iter().all(|order| order == "yx"));
}

#[gpui::test]
fn a_disabled_or_empty_list_does_nothing(cx: &mut TestAppContext) {
    let setup = Setup {
        disabled: true,
        ..Setup::default()
    };
    let cx = stage(setup, cx);
    drag(cx, 0, 150.);
    drop_at(cx, grip(2));
    cx.simulate_keystrokes("tab down end");
    assert!(seen(cx).is_empty());
    cx.update(|_, cx| {
        let setup = cx.global_mut::<Setup>();
        (setup.items, setup.disabled) = (Some(Vec::new()), false);
        cx.refresh_windows();
    });
    frames(cx, 2);
    cx.simulate_keystrokes("tab down enter");
    assert!(seen(cx).is_empty());
}

#[gpui::test]
fn a_row_can_go_while_it_is_dragged(cx: &mut TestAppContext) {
    let setup = Setup {
        items: Some(["x", "y", "z"].map(SharedString::from).to_vec()),
        ..Setup::default()
    };
    let cx = stage(setup, cx);
    drag(cx, 0, 20.);
    cx.update(|_, cx| {
        cx.global_mut::<Setup>().items = Some(["y", "z"].map(SharedString::from).to_vec());
        cx.refresh_windows();
    });
    frames(cx, 1);
    cx.simulate_mouse_move(grip(2), MouseButton::Left, Modifiers::default());
    frames(cx, 2);
    drop_at(cx, grip(2));
    assert!(seen(cx).is_empty());
}

#[gpui::test]
fn undo_keeps_a_row_that_came_during_the_drag(cx: &mut TestAppContext) {
    let setup = Setup {
        items: Some(["x", "y"].map(SharedString::from).to_vec()),
        ..Setup::default()
    };
    let cx = stage(setup, cx);
    drag(cx, 0, 60.);
    cx.update(|_, cx| {
        let items = cx.global_mut::<Setup>().items.as_mut();
        items.expect("the caller's order").push("new".into());
        cx.refresh_windows();
    });
    frames(cx, 2);
    drop_at(cx, grip(1));
    assert_eq!(seen(cx), ["yx"]);
    // There is no order to go back to that has the new row in it.
    cx.simulate_click(point(px(40.), px(228.)), Modifiers::default());
    assert!(seen(cx).is_empty());
}

#[gpui::test]
fn a_list_that_is_disabled_in_a_drag_lets_go(cx: &mut TestAppContext) {
    let cx = stage(Setup::default(), cx);
    let rest = cx.debug_bounds("a").expect("a row");
    drag(cx, 0, 30.);
    cx.update(|_, cx| {
        cx.global_mut::<Setup>().disabled = true;
        cx.refresh_windows();
    });
    drop_at(cx, grip(1));
    assert_eq!(cx.debug_bounds("a"), Some(rest));
}

#[gpui::test]
fn holding_a_row_at_the_edge_scrolls(cx: &mut TestAppContext) {
    let items = (0..40).map(|nth| SharedString::from(format!("{nth},")));
    let setup = Setup {
        items: Some(items.collect()),
        ..Setup::default()
    };
    let cx = stage(setup, cx);
    let height: f32 = cx.update(|window, _| window.viewport_size().height.into());
    drag(cx, 0, height - 41.);
    let passed = seen(cx).len();
    frames(cx, 60);
    let offset: f32 = cx.update(|_, cx| cx.global::<Setup>().scroll.offset().y.into());
    assert!(offset < -300., "scrolled to {offset}");
    assert!(seen(cx).len() > passed.min(3), "passes rows meanwhile");
    drop_at(cx, point(px(30.), px(height - 10.)));
    let rested: f32 = cx.update(|_, cx| cx.global::<Setup>().scroll.offset().y.into());
    frames(cx, 10);
    let after: f32 = cx.update(|_, cx| cx.global::<Setup>().scroll.offset().y.into());
    assert_eq!(rested, after, "stops once it is dropped");
}

#[gpui::test]
fn assistive_technology_hears_a_move(cx: &mut TestAppContext) {
    let cx = stage(Setup::default(), cx);
    let tree = crate::aria::testing::tree(cx);
    assert!(!tree.contains("polite"), "nothing has moved: {tree}");
    cx.simulate_keystrokes("tab down");
    frames(cx, 1);
    let tree = crate::aria::testing::tree(cx);
    for said in [
        r#"Label ="a moved to position 2 of 4." polite"#,
        r#"Button "Reorder b""#,
        "Label =\"b\"\n",
    ] {
        assert!(tree.contains(said), "{said} is missing in {tree}");
    }
}
