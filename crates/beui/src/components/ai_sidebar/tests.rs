use super::*;
use crate::testing::{frames, stroke};
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[test]
fn labels_take_names_as_they_are() {
    let label = "Moved {item} before {target}.".into();
    let filled = fill(&label, &[("item", "{target}"), ("target", "b")]);
    assert_eq!(filled, "Moved {target} before b.");
    assert_eq!(fill(&"Rename".into(), &[("item", "a")]), "Rename");
}

/// `a(b c) d e(f)`, where `d` is a file.
fn items() -> Vec<SidebarResource> {
    let folder = |id: &'static str| SidebarResource::folder(id, id);
    let file = |id: &'static str| SidebarResource::file(id, id);
    vec![
        folder("a").children([file("b"), file("c")]),
        file("d"),
        folder("e").children([file("f")]),
    ]
}

fn written(items: &[SidebarResource]) -> String {
    let item = |item: &SidebarResource| match item.children.as_slice() {
        [] => item.label.to_string(),
        children => format!("{}({})", item.label, written(children)),
    };
    items.iter().map(item).collect::<Vec<_>>().join(" ")
}

#[derive(Default)]
struct Log {
    items: Vec<String>,
    active: Vec<SharedString>,
    errors: Vec<String>,
    /// How many icons.
    drawn: usize,
}

impl Global for Log {}

type Change = fn(AiSidebar) -> AiSidebar;

struct Stage(Change);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = AiSidebar::new("tree")
            .default_items(items())
            .default_expanded(["a"])
            .on_items_change(|items, _, cx| cx.global_mut::<Log>().items.push(written(items)))
            .on_active_change(|id, _, cx| cx.global_mut::<Log>().active.push(id.clone()))
            .on_move_error(|error, _, _, cx| {
                cx.global_mut::<Log>().errors.push(error.to_string());
            });
        let page = div().size_full().w(px(240.)).child((self.0)(sidebar));
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(change: Change, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage(change));
    cx.simulate_resize(size(px(640.), px(480.)));
    // Fields don't hear that they lose the focus in a window that isn't active.
    cx.update(|window, _| window.activate_window());
    frames(cx, 60);
    cx
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        stroke(cx, key);
        frames(cx, 2);
    }
}

fn click(cx: &mut VisualTestContext, y: f32) {
    let at = point(px(60.), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    // Rows can be pressed where they are while they glide.
    frames(cx, 60);
}

/// Moves the pointer with the button held, as a person would, and lets go.
fn drag(cx: &mut VisualTestContext, from: f32, to: f32) {
    let at = |y: f32| point(px(60.), px(y));
    cx.simulate_mouse_move(at(from), None, Modifiers::default());
    cx.simulate_mouse_down(at(from), MouseButton::Left, Modifiers::default());
    for step in 1..=8 {
        let y = from + (to - from) * step as f32 / 8.;
        cx.simulate_mouse_move(at(y), MouseButton::Left, Modifiers::default());
        frames(cx, 1);
    }
    cx.simulate_mouse_move(at(to), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at(to), MouseButton::Left, Modifiers::default());
    frames(cx, 60);
}

fn log<T>(cx: &mut VisualTestContext, read: impl FnOnce(&Log) -> T) -> T {
    cx.update(|_, cx| read(cx.global::<Log>()))
}

fn last(cx: &mut VisualTestContext) -> String {
    log(cx, |log| log.items.last().cloned().unwrap_or_default())
}

// Rows are 36px high with 2px between them: a 0, b 38, c 76, d 114, e 152.

#[gpui::test]
fn folders_open_and_files_are_selected(cx: &mut TestAppContext) {
    let cx = stage(|sidebar| sidebar, cx);
    click(cx, 56.);
    click(cx, 18.);
    // Now `d` is the second row.
    click(cx, 56.);
    assert_eq!(log(cx, |log| log.active.clone()), ["b", "d"]);
}

#[gpui::test]
fn the_keyboard_reaches_everything(cx: &mut TestAppContext) {
    let cx = stage(|sidebar| sidebar, cx);
    keys(cx, "tab down down enter");
    assert_eq!(log(cx, |log| log.active.clone()), ["c"]);
    // To the folder, shut, past its end, and into the last folder.
    keys(cx, "left left end right right enter");
    assert_eq!(log(cx, |log| log.active.clone()), ["c", "f"]);
    keys(cx, "home down space");
    assert_eq!(log(cx, |log| log.active.clone()), ["c", "f", "d"]);
}

#[gpui::test]
fn alt_and_shift_move_rows(cx: &mut TestAppContext) {
    let cx = stage(|sidebar| sidebar, cx);
    keys(cx, "tab down alt-shift-down");
    assert_eq!(last(cx), "a(c b) d e(f)");
    keys(cx, "alt-shift-left");
    assert_eq!(last(cx), "a(c) b d e(f)");
    keys(cx, "alt-shift-down alt-shift-down");
    assert_eq!(last(cx), "a(c) d e(f) b");
    keys(cx, "alt-shift-right");
    assert_eq!(last(cx), "a(c) d e(f b)");
}

#[gpui::test]
fn rows_go_where_they_are_dropped(cx: &mut TestAppContext) {
    let cx = stage(|sidebar| sidebar, cx);
    drag(cx, 132., 170.);
    assert_eq!(last(cx), "a(b c) e(f d)");
    // Above the first row, and below the last one.
    drag(cx, 56., 3.);
    assert_eq!(last(cx), "b a(c) e(f d)");
    drag(cx, 18., 168.);
    assert_eq!(last(cx), "a(c) e(f d) b");
    // A folder doesn't go into itself.
    let count = log(cx, |log| log.items.len());
    drag(cx, 18., 56.);
    assert_eq!(log(cx, |log| log.items.len()), count);
}

#[gpui::test]
fn a_row_that_comes_back_stays(cx: &mut TestAppContext) {
    let cx = stage(|sidebar| sidebar, cx);
    let at = |y: f32| point(px(60.), px(y));
    cx.simulate_mouse_move(at(132.), None, Modifiers::default());
    cx.simulate_mouse_down(at(132.), MouseButton::Left, Modifiers::default());
    for y in [120., 94., 56., 94., 130.] {
        cx.simulate_mouse_move(at(y), MouseButton::Left, Modifiers::default());
        frames(cx, 1);
    }
    cx.simulate_mouse_up(at(130.), MouseButton::Left, Modifiers::default());
    frames(cx, 4);
    assert_eq!(last(cx), "");
}

#[gpui::test]
fn names_can_change(cx: &mut TestAppContext) {
    let cx = stage(|sidebar| sidebar, cx);
    keys(cx, "tab end up f2 x y enter");
    assert_eq!(last(cx), "a(b c) xy e(f)");
    // Not with Escape, and not to nothing.
    keys(cx, "f2 z escape f2 space enter");
    assert_eq!(log(cx, |log| log.items.len()), 1);
    // Leaving the field is enough.
    keys(cx, "f2 q");
    click(cx, 18.);
    assert_eq!(last(cx), "a(b c) q e(f)");
}

#[gpui::test]
fn the_menu_moves_and_renames(cx: &mut TestAppContext) {
    let cx = stage(|sidebar| sidebar, cx);
    keys(cx, "tab down shift-f10");
    frames(cx, 60);
    // Rename, Move up, Move down, Move out.
    keys(cx, "tab tab enter");
    frames(cx, 60);
    assert_eq!(last(cx), "a(c b) d e(f)");
    keys(cx, "shift-f10");
    frames(cx, 60);
    keys(cx, "enter n enter");
    assert_eq!(last(cx), "a(c n) d e(f)");
}

fn refuse(sidebar: AiSidebar) -> AiSidebar {
    sidebar
        .on_move(|_, _, cx| {
            cx.spawn(async move |cx| {
                let wait = Duration::from_millis(200);
                cx.background_executor().timer(wait).await;
                Err(std::io::Error::other("offline").into())
            })
        })
        .on_rename(|_, _, _, _| Task::ready(Err(std::io::Error::other("offline").into())))
}

#[gpui::test]
fn what_the_app_refuses_is_undone(cx: &mut TestAppContext) {
    let cx = stage(refuse, cx);
    keys(cx, "tab down alt-shift-down");
    // The second one has to wait.
    keys(cx, "alt-shift-down");
    assert_eq!(log(cx, |log| log.items.clone()), ["a(c b) d e(f)"]);
    frames(cx, 20);
    assert_eq!(last(cx), "a(b c) d e(f)");
    assert_eq!(log(cx, |log| log.errors.clone()), ["offline"]);
    keys(cx, "f2 n enter");
    let last = log(cx, |log| log.items[2..].to_vec());
    assert_eq!(last, ["a(n c) d e(f)", "a(b c) d e(f)"]);
}

struct Kept(Vec<SidebarResource>);

impl Global for Kept {}

/// An app that keeps the tree, takes over what it is told, and refuses moves after a while.
fn kept(sidebar: AiSidebar, cx: &App) -> AiSidebar {
    sidebar
        .items(cx.global::<Kept>().0.clone())
        .icon(|_, _, cx| {
            cx.global_mut::<Log>().drawn += 1;
            div()
        })
        .on_items_change(|items, _, cx| {
            cx.global_mut::<Log>().items.push(written(items));
            cx.global_mut::<Kept>().0 = items.to_vec();
            cx.refresh_windows();
        })
        .on_move(|_, _, cx| {
            cx.spawn(async move |cx| {
                let wait = Duration::from_secs(3);
                cx.background_executor().timer(wait).await;
                Err(std::io::Error::other("offline").into())
            })
        })
}

/// In a box of 300px that scrolls.
struct Scrolled(ScrollHandle);

impl Render for Scrolled {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = AiSidebar::new("tree").track_scroll(&self.0);
        let page = div().size_full().child(
            div()
                .id("scroll")
                .w(px(240.))
                .h(px(300.))
                .overflow_y_scroll()
                .track_scroll(&self.0)
                .child(kept(sidebar, cx)),
        );
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn scrolled(
    items: Vec<SidebarResource>,
    cx: &mut TestAppContext,
) -> (ScrollHandle, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
        cx.set_global(Kept(items));
    });
    let scroll = ScrollHandle::new();
    let handle = scroll.clone();
    let (_, cx) = cx.add_window_view(|_, _| Scrolled(handle));
    cx.simulate_resize(size(px(640.), px(480.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 3);
    (scroll, cx)
}

#[gpui::test]
fn what_the_app_changed_since_a_refused_move_stays(cx: &mut TestAppContext) {
    let (_, cx) = scrolled(items(), cx);
    keys(cx, "tab down alt-shift-up");
    assert_eq!(last(cx), "d a(b c) e(f)");
    // A resource comes in from elsewhere, and one is given a name.
    cx.update(|window, cx| {
        let tree = &mut cx.global_mut::<Kept>().0;
        tree.push(SidebarResource::file("new", "new"));
        window.refresh();
    });
    frames(cx, 1);
    keys(cx, "end f2 n enter");
    frames(cx, 200);
    assert_eq!(last(cx), "a(b c) d e(f) n");
}

#[gpui::test]
fn of_five_thousand_resources_only_those_in_view_are_drawn(cx: &mut TestAppContext) {
    let file = |at: usize| SidebarResource::file(at.to_string(), at.to_string());
    let (scroll, cx) = scrolled((0..5000).map(file).collect(), cx);
    let drawn = cx.update(|window, cx| {
        cx.global_mut::<Log>().drawn = 0;
        window.refresh();
        window.draw(cx).clear(cx);
        cx.global::<Log>().drawn
    });
    assert!((8..=30).contains(&drawn), "{drawn} rows were built");
    keys(cx, "tab end");
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    keys(cx, "up f2 x enter");
    assert!(last(cx).ends_with(" 4997 x 4999"));
    keys(cx, "home");
    assert_eq!(scroll.offset().y, px(0.));
}

#[gpui::test]
fn of_a_hundred_resources_only_those_in_view_are_drawn(cx: &mut TestAppContext) {
    let file = |at: usize| SidebarResource::file(at.to_string(), at.to_string());
    let (_, cx) = scrolled((0..100).map(file).collect(), cx);
    let drawn = cx.update(|window, cx| {
        cx.global_mut::<Log>().drawn = 0;
        window.refresh();
        window.draw(cx).clear(cx);
        cx.global::<Log>().drawn
    });
    assert!((8..=30).contains(&drawn), "{drawn} rows were built");
    let tree = crate::aria::testing::tree(cx);
    assert_eq!(tree.matches("TreeItem").count(), 100);
}

#[gpui::test]
fn a_drag_at_the_edge_scrolls(cx: &mut TestAppContext) {
    let file = |at: usize| SidebarResource::file(at.to_string(), at.to_string());
    let (scroll, cx) = scrolled((0..30).map(file).collect(), cx);
    let at = |y: f32| point(px(60.), px(y));
    cx.simulate_mouse_move(at(18.), None, Modifiers::default());
    cx.simulate_mouse_down(at(18.), MouseButton::Left, Modifiers::default());
    for y in [30., 100., 200., 295.] {
        cx.simulate_mouse_move(at(y), MouseButton::Left, Modifiers::default());
        frames(cx, 1);
    }
    frames(cx, 6);
    assert_eq!(scroll.offset().y, px(0.), "it waits a while");
    frames(cx, 400);
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    // Without another move of the pointer it drops where the list has come to.
    cx.simulate_mouse_up(at(295.), MouseButton::Left, Modifiers::default());
    frames(cx, 4);
    assert!(last(cx).ends_with(" 29 0"), "{}", last(cx));
}

#[cfg(feature = "animated-sidebar")]
fn folds_and_remembers(
    folds: crate::animated_sidebar::SidebarCollapsible,
    cx: &mut TestAppContext,
) {
    use crate::animated_sidebar::*;
    struct Page(SidebarCollapsible);
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let tree = AiSidebar::new("tree").default_items(items());
            let tree = tree.on_active_change(|id, _, cx| {
                cx.global_mut::<Log>().active.push(id.clone());
            });
            let content = AnimatedSidebarContent::new().child(tree);
            let sidebar = AnimatedSidebar::new().collapsible(self.0);
            AnimatedSidebarProvider::new("app").child(sidebar.child(content))
        }
    }
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(|_, _| Page(folds));
    cx.simulate_resize(size(px(900.), px(480.)));
    frames(cx, 60);
    // Opens `a`. Its first file is the second row.
    click(cx, 26.);
    click(cx, 64.);
    assert_eq!(log(cx, |log| log.active.clone()), ["b"]);
    cx.simulate_keystrokes("cmd-b");
    frames(cx, 60);
    click(cx, 64.);
    assert_eq!(log(cx, |log| log.active.len()), 1);
    cx.simulate_keystrokes("cmd-b");
    frames(cx, 60);
    click(cx, 64.);
    assert_eq!(log(cx, |log| log.active.clone()), ["b", "b"]);
}

#[cfg(feature = "animated-sidebar")]
#[gpui::test]
fn it_hides_in_a_sidebar_that_is_folded_and_remembers(cx: &mut TestAppContext) {
    use crate::animated_sidebar::SidebarCollapsible;
    folds_and_remembers(SidebarCollapsible::Icon, cx);
    folds_and_remembers(SidebarCollapsible::Offcanvas, cx);
}

#[gpui::test]
fn an_app_that_keeps_the_tree_sees_moves_on_top_of_it(cx: &mut TestAppContext) {
    // This one never takes them over.
    let cx = stage(
        |sidebar| sidebar.items(items()).active(None::<SharedString>),
        cx,
    );
    keys(cx, "tab down alt-shift-down alt-shift-down");
    assert_eq!(
        log(cx, |log| log.items.clone()),
        ["a(c b) d e(f)", "a(c) d b e(f)"]
    );
}

#[gpui::test]
fn an_empty_tree_and_a_disabled_row_take_keys_and_clicks(cx: &mut TestAppContext) {
    let empty = stage(|sidebar| sidebar.items([]), cx);
    keys(empty, "tab down enter f2 shift-f10");
    click(empty, 10.);
    let cx = stage(
        |sidebar| {
            let locked = SidebarResource::file("x", "x").disabled(true);
            sidebar.items([locked, SidebarResource::file("y", "y")])
        },
        cx,
    );
    click(cx, 18.);
    keys(cx, "tab enter f2 shift-f10 alt-shift-down");
    assert!(log(cx, |log| log.items.is_empty() && log.active.is_empty()));
    keys(cx, "down enter");
    assert_eq!(log(cx, |log| log.active.clone()), ["y"]);
}
