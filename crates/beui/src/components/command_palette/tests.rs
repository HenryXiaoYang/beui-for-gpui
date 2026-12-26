use super::{list::*, *};
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

struct Stage;

/// What happened, and what the page shows.
#[derive(Default)]
struct Log {
    controlled: Option<bool>,
    commands: usize,
    chosen: Vec<usize>,
    changes: Vec<bool>,
    recents: Vec<SharedString>,
    trigger: Option<FocusHandle>,
    palette: Option<Entity<Palette>>,
}

impl Global for Log {}

/// Lets the tests look inside.
pub(super) fn rendered(palette: &Entity<Palette>, cx: &mut App) {
    if cx.has_global::<Log>() {
        cx.global_mut::<Log>().palette = Some(palette.clone());
    }
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = cx.global::<Log>();
        let mut palette = CommandPalette::new("palette")
            .recent(true)
            .default_recents(["row 2", "gone"])
            .on_open_change(|open, _, cx| {
                let log = cx.global_mut::<Log>();
                log.changes.push(open);
            })
            .on_recents_change(|ids, _, cx| cx.global_mut::<Log>().recents = ids.to_vec())
            .items((0..log.commands).map(|nth| {
                CommandItem::new(format!("row {nth}"), format!("Row {nth}"))
                    .on_select(move |_, cx| cx.global_mut::<Log>().chosen.push(nth))
            }));
        palette.open = log.controlled;
        let trigger = log.trigger.clone().map(|focus| {
            div()
                .id("trigger")
                .size(px(20.))
                .track_focus(&focus.tab_stop(true))
        });
        let page = div().size_full().children(trigger).child(palette);
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(commands: usize, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        let trigger = Some(cx.focus_handle());
        cx.set_global(Log {
            commands,
            trigger,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    cx.update(|window, cx| {
        let trigger = cx.global::<Log>().trigger.clone();
        trigger.unwrap().focus(window, cx);
    });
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

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        // Enter clicks a focused button as it comes up.
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
    }
    frames(cx, 2);
}

fn log<R>(cx: &mut VisualTestContext, read: impl FnOnce(&Log) -> R) -> R {
    cx.update(|_, cx| read(cx.global::<Log>()))
}

fn palette<R>(cx: &mut VisualTestContext, read: impl FnOnce(&Palette, &Window, &App) -> R) -> R {
    cx.update(|window, cx| {
        let palette = cx.global::<Log>().palette.clone().unwrap();
        read(palette.read(cx), window, cx)
    })
}

fn field_focused(cx: &mut VisualTestContext) -> bool {
    palette(cx, |palette, window, cx| {
        palette.field.read(cx).is_focused(window)
    })
}

fn trigger_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let trigger = cx.global::<Log>().trigger.as_ref();
        trigger.is_some_and(|trigger| trigger.is_focused(window))
    })
}

#[gpui::test]
fn runs_commands_from_the_keyboard(cx: &mut TestAppContext) {
    let cx = stage(30, cx);
    keys(cx, "cmd-k");
    assert_eq!(log(cx, |log| log.changes.clone()), [true]);
    assert!(field_focused(cx));
    // The recent one comes first: row 2, row 0, row 1, row 3.
    keys(cx, "down down down");
    assert!(field_focused(cx), "the arrows took focus from the field");
    keys(cx, "enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), [3]);
    assert_eq!(
        log(cx, |log| log.recents.clone()),
        ["row 3", "row 2", "gone"]
    );
    assert_eq!(log(cx, |log| log.changes.clone()), [true, false]);
    assert!(trigger_focused(cx), "focus goes back while it still fades");

    // Reopened halfway out, it starts afresh.
    keys(cx, "ctrl-k 2 9 enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), [3, 29]);
    keys(cx, "cmd-k z enter");
    assert_eq!(log(cx, |log| log.chosen.len()), 2, "nothing matches");
    keys(cx, "backspace up up enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), [3, 29, 29]);
}

#[gpui::test]
fn keeps_the_active_row_in_view(cx: &mut TestAppContext) {
    let cx = stage(500, cx);
    keys(cx, "cmd-k");
    let top = |cx: &mut VisualTestContext| {
        palette(cx, |palette, _, _| -f32::from(palette.scroll.offset().y))
    };
    for _ in 0..40 {
        cx.simulate_keystrokes("down");
    }
    frames(cx, 2);
    // Headings of 26 and 34, and the 41st row, whose end is at the bottom of the list.
    let end = LIST_PAD + 26. + 34. + 41. * ROW;
    assert_eq!(top(cx), end - LIST_MAX);
    keys(cx, "up");
    assert_eq!(top(cx), end - LIST_MAX, "the row was in view already");
    keys(cx, "7");
    assert_eq!(top(cx), 0., "a new query starts at the top");
    // Tab goes from row to row, and the list follows.
    for _ in 0..12 {
        keys(cx, "tab");
    }
    assert!(top(cx) > 0.);
}

#[gpui::test]
fn tab_stays_inside(cx: &mut TestAppContext) {
    let cx = stage(3, cx);
    keys(cx, "cmd-k");
    // Three rows and Clear recent.
    keys(cx, "tab");
    assert!(!field_focused(cx));
    keys(cx, "tab tab tab tab");
    assert!(field_focused(cx));
    assert_eq!(palette(cx, |palette, _, _| palette.recents.len()), 2);
    keys(cx, "shift-tab enter");
    assert_eq!(palette(cx, |palette, _, _| palette.recents.len()), 0);
    assert_eq!(log(cx, |log| log.changes.clone()), [true], "it stays open");
    assert!(field_focused(cx), "the button is gone");
    keys(cx, "tab enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), [0], "the focused row");
}

#[gpui::test]
fn a_caller_that_controls_it_decides(cx: &mut TestAppContext) {
    let cx = stage(3, cx);
    cx.update(|_, cx| {
        cx.global_mut::<Log>().controlled = Some(false);
        cx.refresh_windows();
    });
    frames(cx, 2);
    keys(cx, "cmd-k");
    assert_eq!(log(cx, |log| log.changes.clone()), [true]);
    assert!(trigger_focused(cx));
    cx.update(|_, cx| {
        cx.global_mut::<Log>().controlled = Some(true);
        cx.refresh_windows();
    });
    frames(cx, 3);
    keys(cx, "escape");
    assert_eq!(log(cx, |log| log.changes.clone()), [true, false]);
    assert!(field_focused(cx));
}

#[gpui::test]
fn a_press_beside_it_closes_and_a_leaving_one_takes_none(cx: &mut TestAppContext) {
    let cx = stage(3, cx);
    let view = cx.update(|window, _| window.viewport_size());
    let click = |cx: &mut VisualTestContext, x: Pixels, y: Pixels| {
        let at = point(x, y);
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        frames(cx, 1);
    };
    let row = view.height * 0.18 + px(1. + 49. + LIST_PAD + GROUP_LABEL + ROW / 2.);
    keys(cx, "cmd-k");
    click(cx, view.width / 2., view.height * 0.18 + px(24.));
    assert_eq!(log(cx, |log| log.changes.len()), 1, "a press on the field");
    click(cx, view.width / 2., row);
    click(cx, view.width / 2., row);
    assert_eq!(log(cx, |log| log.chosen.clone()), [2]);
    frames(cx, 20);
    keys(cx, "cmd-k");
    click(cx, px(4.), view.height - px(4.));
    assert_eq!(
        log(cx, |log| log.changes.clone()),
        [true, false, true, false]
    );
}

#[test]
fn lays_out_and_reveals_rows() {
    let groups = [("a".into(), vec![0, 1]), ("b".into(), vec![2])];
    let (entries, total) = arrange(&groups);
    let tops: Vec<f32> = entries.iter().map(|(_, place)| place.start).collect();
    assert_eq!(tops, [8., 34., 70., 106., 140.]);
    assert_eq!(total, 184.);
    assert_eq!(full_height(2, 5), 256.);
    assert_eq!(
        (full_height(0, 0), full_height(9, 99)),
        (LIST_MIN, LIST_MAX)
    );

    let show = |row: std::ops::Range<f32>, top| reveal(&row, false, top, 100., total);
    assert_eq!(show(34. ..70., 0.), 0.);
    assert_eq!(show(70. ..106., 0.), 6.);
    assert_eq!(show(34. ..70., 50.), 34.);
    assert_eq!(show(140. ..176., 0.), 84., "the padding after the last row");
    assert_eq!(reveal(&(34. ..70.), true, 50., 100., total), 0.);

    let focus = |row: std::ops::Range<f32>, top| reveal_focused(&row, top, 100., 400.);
    assert_eq!(focus(200. ..236., 0.), 168., "centred");
    assert_eq!(focus(80. ..116., 0.), 16., "partly in view");
    assert_eq!(focus(20. ..56., 0.), 0.);
}

#[gpui::test]
fn thousands_of_commands(cx: &mut TestAppContext) {
    let cx = stage(5_000, cx);
    keys(cx, "cmd-k");
    keys(cx, "4 9 9 9");
    keys(cx, "enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), [4_999]);
}

gpui::actions!(test, [Paste]);

/// A page with an editor, whose command opens a dialog, acts on the editor or closes the window.
struct Editor {
    editor: FocusHandle,
    dialog: Option<FocusHandle>,
    pasted: usize,
    commands: Vec<&'static str>,
    kept_open: bool,
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let commands = self.commands.iter().map(|&name| {
            let this = this.clone();
            CommandItem::new(name, name).on_select(move |window, cx| match name {
                "paste" => window.dispatch_action(Box::new(Paste), cx),
                "close" => window.remove_window(),
                _ => {
                    this.update(cx, |this, cx| {
                        this.dialog = Some(cx.focus_handle());
                        cx.notify();
                    })
                    .ok();
                }
            })
        });
        let mut palette = CommandPalette::new("palette").items(commands);
        palette.open = self.kept_open.then_some(true);
        let dialog = self.dialog.clone().map(|focus| {
            let body = div().size(px(50.)).track_focus(&focus);
            overlay("dialog", body)
                .focus(&focus)
                .modal()
                .on_dismiss(cx.processor(|this, _, _, cx| {
                    this.dialog = None;
                    cx.notify();
                }))
        });
        let editor = div()
            .id("editor")
            .size(px(20.))
            .key_context("Input")
            .track_focus(&self.editor)
            .on_action(cx.listener(|this, _: &Paste, _, _| this.pasted += 1));
        let page = div().size_full().child(palette).children(dialog);
        crate::interaction::browser_focus(page.child(editor), window, cx)
    }
}

fn editor(cx: &mut TestAppContext) -> (Entity<Editor>, &mut VisualTestContext) {
    cx.update(crate::init);
    let (page, cx) = cx.add_window_view(|_, cx| Editor {
        editor: cx.focus_handle(),
        dialog: None,
        pasted: 0,
        commands: vec!["paste", "dialog", "close"],
        kept_open: false,
    });
    page.update_in(cx, |page, window, cx| page.editor.focus(window, cx));
    frames(cx, 1);
    (page, cx)
}

#[gpui::test]
fn a_command_acts_where_focus_was(cx: &mut TestAppContext) {
    let (page, cx) = editor(cx);
    let in_editor = |cx: &mut VisualTestContext| {
        page.update_in(cx, |page, window, _| page.editor.is_focused(window))
    };
    keys(cx, "cmd-k");
    assert!(!in_editor(cx));
    keys(cx, "enter");
    assert_eq!(page.read_with(cx, |page, _| page.pasted), 1);
    assert!(in_editor(cx));

    keys(cx, "cmd-k d i a enter");
    frames(cx, 20);
    let dialog = page.read_with(cx, |page, _| page.dialog.clone()).unwrap();
    assert!(cx.update(|window, _| dialog.is_focused(window)));
    keys(cx, "escape");
    frames(cx, 2);
    assert!(in_editor(cx), "the dialog gives focus to the editor");
}

#[gpui::test]
fn a_command_can_close_the_window(cx: &mut TestAppContext) {
    let (_, cx) = editor(cx);
    cx.simulate_keystrokes("cmd-k");
    frames(cx, 2);
    cx.simulate_keystrokes("c l o s e enter");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}

#[gpui::test]
fn commands_may_change_while_it_is_open(cx: &mut TestAppContext) {
    let (page, cx) = editor(cx);
    keys(cx, "cmd-k down");
    page.update(cx, |page, cx| {
        page.commands = vec!["new", "dialog", "paste"];
        cx.notify();
    });
    frames(cx, 1);
    keys(cx, "enter");
    let opened = page.read_with(cx, |page, _| page.dialog.is_some());
    assert!(opened, "the active row is still the same command");
    page.update(cx, |page, cx| {
        page.dialog = None;
        page.commands.clear();
        cx.notify();
    });
    frames(cx, 20);
    keys(cx, "cmd-k down enter escape");
}

#[gpui::test]
fn one_that_stays_open_takes_focus_again(cx: &mut TestAppContext) {
    let (page, cx) = editor(cx);
    page.update(cx, |page, cx| {
        page.kept_open = true;
        cx.notify();
    });
    frames(cx, 2);
    keys(cx, "enter");
    frames(cx, 2);
    assert_eq!(page.read_with(cx, |page, _| page.pasted), 1);
    keys(cx, "enter");
    assert_eq!(page.read_with(cx, |page, _| page.pasted), 2);
}

/// Text that an input method is still composing is searched too, and Enter comes once it is done.
#[gpui::test]
fn it_works_with_an_input_method(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    let cx = stage(30, cx);
    keys(cx, "cmd-k");
    let field = palette(cx, |palette, _, _| palette.field.clone());
    field.update_in(cx, |field, window, cx| {
        field.replace_and_mark_text_in_range(None, "2", None, window, cx);
        field.replace_and_mark_text_in_range(None, "17", None, window, cx);
    });
    frames(cx, 1);
    assert_eq!(
        field.read_with(cx, |field, _| field.text().to_string()),
        "17"
    );
    let listed = palette(cx, |palette, _, _| {
        palette.listing.as_ref().map(|listing| listing.order.len())
    });
    assert_eq!(listed, Some(1));
    field.update_in(cx, |field, window, cx| {
        field.replace_text_in_range(None, "17", window, cx)
    });
    keys(cx, "enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), [17]);
}
