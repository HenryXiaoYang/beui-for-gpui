use super::*;
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[derive(Default)]
struct Log {
    images: Vec<&'static str>,
    changes: Vec<Option<SharedString>>,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let images = cx.global::<Log>().images.clone().into_iter();
        let images = images.map(|id| LightboxImage::new(id, "/no/such/file.png", id, 100., 100.));
        let viewer = ImageViewer::new("viewer", images)
            .default_value("b")
            .on_value_change(|id, _, cx| cx.global_mut::<Log>().changes.push(id.cloned()));
        crate::interaction::browser_focus(div().size_full().child(viewer), window, cx)
    }
}

fn stage(reduce: bool, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(reduce);
        cx.set_global(Log {
            images: vec!["a", "b", "c"],
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    frames(cx, 60);
    cx
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn changes(cx: &mut VisualTestContext) -> Vec<Option<&'static str>> {
    let changes = cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().changes));
    let name = |id: SharedString| {
        ["a", "b", "c"]
            .into_iter()
            .find(|name| *name == id.as_ref())
    };
    changes.into_iter().map(|id| id.and_then(name)).collect()
}

/// Opens the first thumbnail, or presses beside the open image.
fn press(x: f32, y: f32, cx: &mut VisualTestContext) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn pages_and_closes(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("right right left left left");
    frames(cx, 3);
    let paged = changes(cx);
    assert_eq!(paged, ["c", "b", "a"].map(Some), "it stops at the ends");
    cx.simulate_keystrokes("escape escape left");
    assert_eq!(changes(cx), [None]);
    // The page is back before the image is.
    press(20., 20., cx);
    assert_eq!(changes(cx), [Some("a")]);
    let height = cx.update(|window, _| f32::from(window.viewport_size().height));
    frames(cx, 60);
    press(40., height / 2., cx);
    assert_eq!(changes(cx), [None], "a press beside the image");
    frames(cx, 90);
    cx.simulate_keystrokes("escape right");
    assert!(changes(cx).is_empty());
}

#[gpui::test]
fn it_pages_and_closes(cx: &mut TestAppContext) {
    pages_and_closes(stage(false, cx));
}

#[gpui::test]
fn it_pages_and_closes_with_less_motion(cx: &mut TestAppContext) {
    pages_and_closes(stage(true, cx));
}

#[gpui::test]
fn removing_the_open_image_closes_it(cx: &mut TestAppContext) {
    let cx = stage(false, cx);
    for images in [vec!["a", "c"], vec!["a", "b", "c"], vec![]] {
        cx.update(|_, cx| {
            cx.global_mut::<Log>().images = images;
            cx.refresh_windows();
        });
        frames(cx, 90);
        cx.simulate_keystrokes("right escape");
        assert!(changes(cx).is_empty());
    }
}
