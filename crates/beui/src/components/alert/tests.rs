use super::*;
use crate::testing::frames;
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};

#[derive(Default)]
struct Log {
    /// Of a button outside the alert, and of an action in it.
    handles: Vec<FocusHandle>,
    changes: Vec<bool>,
    actions: usize,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let handles = cx.global::<Log>().handles.clone();
        let action = div()
            .id("action")
            .size(px(40.))
            .track_focus(&handles[1])
            .on_click(|_, _, cx| cx.global_mut::<Log>().actions += 1);
        div()
            .size_full()
            .child(div().size(px(40.)).track_focus(&handles[0]))
            .child(
                Alert::new("alert")
                    .w(px(400.))
                    .return_focus(&handles[0])
                    .on_open_change(|open, _, cx| cx.global_mut::<Log>().changes.push(open))
                    .action(action)
                    .close_button(true),
            )
    }
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
}

#[gpui::test]
fn closing_reports_once_and_hands_the_focus_back(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        let handles = vec![cx.focus_handle(), cx.focus_handle()];
        cx.set_global(Log {
            handles,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    frames(cx, 1);
    let action = (30., 80.);
    click(cx, action.0, action.1);
    frames(cx, 1);
    cx.update(|window, cx| {
        let log = cx.global::<Log>();
        assert!(log.actions == 1 && log.handles[1].is_focused(window));
    });

    // Twice before the next frame.
    let close = (376., 64.);
    click(cx, close.0, close.1);
    click(cx, close.0, close.1);
    frames(cx, 2);
    // It is still there, fading, and takes nothing.
    click(cx, action.0, action.1);
    frames(cx, 1);
    cx.update(|window, cx| {
        let log = cx.global::<Log>();
        assert_eq!(
            (log.changes.as_slice(), log.actions),
            ([false].as_slice(), 1)
        );
        assert!(log.handles[0].is_focused(window));
    });
}

#[gpui::test]
fn a_screen_reader_hears_the_alert(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        Alert::new("alert").title("Saved").description("All of it.")
    });
    assert_eq!(
        tree,
        "Status polite\n  Label =\"Saved\"\n  Label =\"All of it.\"\n"
    );
}

#[gpui::test]
fn only_another_variant_fades_its_icon_in(cx: &mut TestAppContext) {
    use crate::testing::{Test, set, stage};
    let page = |cx: &App| {
        let (variant, icon) = [
            (AlertVariant::Info, lucide::BELL),
            (AlertVariant::Info, lucide::MOON),
            (AlertVariant::Success, lucide::MOON),
        ][cx.global::<Test>().state];
        let alert = Alert::new("alert").variant(variant).icon(icon);
        alert.into_any_element()
    };
    let cx = stage(page, cx);
    frames(cx, 60);
    set(cx, 1);
    assert_eq!(frames(cx, 60), 0);
    set(cx, 2);
    assert!(frames(cx, 60) > 5);
}
