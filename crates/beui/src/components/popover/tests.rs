use super::*;
use gpui::{
    Context, FocusHandle, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render,
    TestAppContext, VisualTestContext,
};
use std::time::Duration;

type Draw = fn(&mut Window, &mut App) -> AnyElement;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = (self.0)(window, cx);
        let page = div().size_full().items_start().flex().child(page);
        crate::interaction::browser_focus(page, window, cx)
    }
}

#[derive(Default)]
struct Log {
    lines: Vec<String>,
    open: bool,
    trigger: Option<FocusHandle>,
    field: Option<FocusHandle>,
}

impl Global for Log {}

fn log(cx: &mut App, line: &str) {
    cx.global_mut::<Log>().lines.push(line.into());
    cx.refresh_windows();
}

fn stage(draw: Draw, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        if !cx.has_global::<Log>() {
            crate::init(cx);
        }
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(640.), px(480.)));
    frames(cx, 1);
    cx
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn move_to(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    frames(cx, 1);
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    move_to(cx, x, y);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 1);
    }
}

/// What happened since the last call.
fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().lines).join(" "))
}

fn trigger_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let trigger = cx.global::<Log>().trigger.clone();
        trigger.is_some_and(|trigger| trigger.is_focused(window))
    })
}

/// 100 by 40 in the window's corner.
fn trigger(popover: &PopoverHandle, _: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    cx.global_mut::<Log>().trigger = Some(popover.focus_handle.clone());
    popover.attach(div().id("button").w(px(100.)).h(px(40.)))
}

fn changed(open: bool, _: &mut Window, cx: &mut App) {
    log(cx, if open { "open" } else { "close" });
    cx.global_mut::<Log>().open = open;
}

/// Two buttons of 40px each. The second one closes.
fn buttons(popover: &PopoverHandle, _: &mut Window, _: &mut App) -> impl IntoElement + use<> {
    let popover = popover.clone();
    let button = |id: &'static str| div().id(id).h(px(40.)).w_full().tab_index(0);
    div()
        .child(button("stay").on_click(|_, _, cx| log(cx, "stay")))
        .child(button("done").on_click(move |_, window, cx| {
            log(cx, "done");
            popover.close(window, cx);
        }))
}

fn gooey() -> Popover {
    Popover::new("popover")
        .align(Align::Start)
        .w(px(200.))
        .trigger(trigger)
        .content(buttons)
        .on_open_change(changed)
}

fn morph() -> MorphPopover {
    morph_as("popover")
}

fn morph_as(id: &'static str) -> MorphPopover {
    MorphPopover::new(id)
        .align(Align::Start)
        .w(px(200.))
        .trigger(trigger)
        .content(buttons)
        .on_open_change(changed)
}

/// Where the middle of the first button is: below the gap and the panel's padding.
const GOOEY: f32 = 40. + 14. + 16. + 20.;
const MORPH: f32 = 40. + 8. + 1. + 20.;

#[gpui::test]
fn the_pointer_opens_uses_and_closes(cx: &mut TestAppContext) {
    let stories: [(Draw, f32); 2] = [
        (|_, _| gooey().into_any_element(), GOOEY),
        (|_, _| morph().into_any_element(), MORPH),
    ];
    for (draw, first) in stories {
        let cx = stage(draw, cx);
        click(cx, 50., 20.);
        assert!(trigger_focused(cx));
        frames(cx, 60);
        click(cx, 50., first);
        assert_eq!(lines(cx), "open stay");
        click(cx, 50., first + 40.);
        assert_eq!(lines(cx), "done close");
        assert!(trigger_focused(cx));
        // What is leaving takes no clicks.
        click(cx, 50., first);
        assert_eq!(lines(cx), "");
        frames(cx, 60);
        click(cx, 50., 20.);
        click(cx, 600., 400.);
        assert_eq!(lines(cx), "open close");
        for _ in 0..5 {
            click(cx, 50., 20.);
        }
        assert_eq!(lines(cx), "open close open close open");
        keys(cx, "escape escape");
        assert_eq!(lines(cx), "close");
    }
}

#[gpui::test]
fn the_keyboard_moves_into_a_morphing_panel(cx: &mut TestAppContext) {
    let cx = stage(|_, _| morph().into_any_element(), cx);
    keys(cx, "tab enter");
    assert_eq!(lines(cx), "open");
    assert!(!trigger_focused(cx));
    keys(cx, "enter tab space");
    assert_eq!(lines(cx), "stay done close");
    assert!(trigger_focused(cx));
    keys(cx, "space escape");
    assert_eq!(lines(cx), "open close");
    assert!(trigger_focused(cx));
}

#[gpui::test]
fn a_panel_with_nothing_to_focus_takes_the_focus(cx: &mut TestAppContext) {
    let cx = stage(
        |_, _| {
            morph()
                .content(|_, _, _| text("Nothing here"))
                .into_any_element()
        },
        cx,
    );
    keys(cx, "tab enter");
    assert!(!trigger_focused(cx));
    keys(cx, "escape");
    assert!(trigger_focused(cx));
}

#[gpui::test]
fn the_owner_says_what_takes_the_focus(cx: &mut TestAppContext) {
    let cx = stage(
        |window, cx| {
            let field = window.use_keyed_state("field", cx, |_, cx| cx.focus_handle());
            let field = field.read(cx).clone();
            let popover = morph().on_open_auto_focus(|_, cx| log(cx, "focus"));
            div()
                .flex()
                .child(popover)
                .child(
                    morph_as("other")
                        .initial_focus(&field)
                        .content(move |_, _, cx| {
                            cx.global_mut::<Log>().field = Some(field.clone());
                            div().track_focus(&field).child(text("Field"))
                        }),
                )
                .into_any_element()
        },
        cx,
    );
    click(cx, 50., 20.);
    assert_eq!(lines(cx), "open focus");
    keys(cx, "escape");
    lines(cx);
    keys(cx, "tab enter");
    assert_eq!(lines(cx), "open");
    cx.update(|window, cx| {
        let field = cx.global::<Log>().field.clone();
        assert!(field.is_some_and(|field| field.is_focused(window)));
    });
}

#[gpui::test]
fn it_opens_while_the_pointer_rests(cx: &mut TestAppContext) {
    let cx = stage(|_, _| gooey().open_on_hover(true).into_any_element(), cx);
    // On its way elsewhere.
    move_to(cx, 50., 20.);
    frames(cx, 3);
    move_to(cx, 300., 20.);
    frames(cx, 20);
    assert_eq!(lines(cx), "");
    move_to(cx, 50., 20.);
    frames(cx, 7);
    assert_eq!(lines(cx), "open");
    // Across the gap, into the panel and back.
    move_to(cx, 50., 48.);
    frames(cx, 3);
    move_to(cx, 50., GOOEY);
    frames(cx, 30);
    move_to(cx, 50., 20.);
    frames(cx, 30);
    assert_eq!(lines(cx), "");
    move_to(cx, 300., 20.);
    frames(cx, 10);
    assert_eq!(lines(cx), "close");
    // One that is pressed isn't resting.
    let at = point(px(50.), px(20.));
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
    frames(cx, 20);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn it_opens_while_the_trigger_has_focus(cx: &mut TestAppContext) {
    let cx = stage(|_, _| gooey().open_on_hover(true).into_any_element(), cx);
    keys(cx, "tab");
    assert_eq!(lines(cx), "open");
    // Escape gives the focus back, which must not open it again.
    move_to(cx, 50., GOOEY);
    click(cx, 50., GOOEY);
    keys(cx, "escape");
    frames(cx, 30);
    assert_eq!(lines(cx), "stay close");
    assert!(trigger_focused(cx));
}

#[gpui::test]
fn a_controlled_popover_follows_its_owner(cx: &mut TestAppContext) {
    let cx = stage(
        |_, cx| {
            let open = cx.global::<Log>().open;
            morph().open(open).into_any_element()
        },
        cx,
    );
    cx.update(|_, cx| {
        cx.global_mut::<Log>().open = true;
        cx.refresh_windows();
    });
    frames(cx, 30);
    click(cx, 50., MORPH + 40.);
    assert_eq!(lines(cx), "done close");
    let cx = stage(|_, _| morph().open(false).into_any_element(), cx);
    keys(cx, "tab enter");
    frames(cx, 10);
    assert_eq!(lines(cx), "open");
    assert!(trigger_focused(cx));
}

#[gpui::test]
fn a_disabled_trigger_does_nothing(cx: &mut TestAppContext) {
    let cx = stage(
        |_, _| div().child(morph().disabled(true)).into_any_element(),
        cx,
    );
    keys(cx, "tab enter");
    click(cx, 50., 20.);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn a_popover_inside_another_keeps_it_open(cx: &mut TestAppContext) {
    let cx = stage(
        |_, _| {
            morph()
                .content(|_, _, _| {
                    MorphPopover::new("inner")
                        .align(Align::Start)
                        .w(px(200.))
                        .trigger(|popover, _, _| {
                            popover.attach(div().id("button").w(px(100.)).h(px(40.)))
                        })
                        .content(buttons)
                        .on_open_change(|open, _, cx| log(cx, if open { "in" } else { "out" }))
                })
                .into_any_element()
        },
        cx,
    );
    click(cx, 50., 20.);
    frames(cx, 30);
    click(cx, 50., MORPH);
    frames(cx, 30);
    click(cx, 50., MORPH + 20. + 8. + 1. + 20.);
    assert_eq!(lines(cx), "open in stay");
    keys(cx, "escape");
    assert_eq!(lines(cx), "out");
    keys(cx, "escape");
    assert_eq!(lines(cx), "close");
}

#[gpui::test]
fn a_tall_panel_stays_in_the_window_and_scrolls(cx: &mut TestAppContext) {
    let cx = stage(
        |_, _| {
            morph()
                .content(|_, _, _| {
                    div().children((0..40usize).map(|i| {
                        div().id(i).h(px(40.)).on_click(move |_, _, cx| {
                            log(cx, &i.to_string());
                        })
                    }))
                })
                .into_any_element()
        },
        cx,
    );
    click(cx, 50., 20.);
    frames(cx, 30);
    move_to(cx, 50., 200.);
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(50.), px(200.)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-9000.))),
        ..Default::default()
    });
    frames(cx, 2);
    // The last row ends inside the border, 12px above the end of the window.
    click(cx, 50., 480. - 12. - 1. - 20.);
    assert_eq!(lines(cx), "open 39");
}

#[gpui::test]
fn a_screen_reader_knows_what_it_opens(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        Popover::new("profile")
            .aria_label("Profile")
            .default_open(true)
            .trigger(|popover, _, _| popover.attach(div().id("open")).aria_label("Edit"))
            .content(|_, _, _| div())
    });
    assert!(
        tree.contains(r#"Button "Edit" opens dialog expanded"#),
        "{tree}"
    );
    assert!(tree.contains(r#"Dialog "Profile""#), "{tree}");
}
