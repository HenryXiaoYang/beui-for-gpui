use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

type Build = Box<dyn Fn() -> AnimatedSidebarProvider>;

struct Stage(Build);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::interaction::browser_focus(div().size_full().child((self.0)()), window, cx)
    }
}

#[derive(Default)]
struct Log(Vec<String>);

impl Global for Log {}

fn log(cx: &mut App, line: impl ToString) {
    cx.global_mut::<Log>().0.push(line.to_string());
}

/// What happened since the last call.
fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().0).join(" "))
}

fn stage(
    cx: &mut TestAppContext,
    width: f32,
    build: impl Fn() -> AnimatedSidebarProvider + 'static,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(Box::new(build)));
    cx.simulate_resize(size(px(width), px(600.)));
    cx.update(|window, _| window.activate_window());
    settle(cx);
    cx
}

/// Lets every animation end.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..80 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    settle(cx);
}

/// One group with two pages, and a trigger at the page's corner.
fn app(open: bool) -> AnimatedSidebarProvider {
    let button = |id: &'static str| {
        AnimatedSidebarMenuButton::new(id, id).on_select(move |_, cx| log(cx, id))
    };
    let page = |id: &'static str| {
        AnimatedSidebarMenuSubButton::new(id, id).on_select(move |_, cx| log(cx, id))
    };
    let sub = AnimatedSidebarMenuSub::new()
        .open(open)
        .children([page("all"), page("new")]);
    let menu = AnimatedSidebarMenu::new("menu")
        .child(
            AnimatedSidebarMenuItem::new("people")
                .child(button("people").expanded(open).active(true))
                .child(sub),
        )
        .child(AnimatedSidebarMenuItem::new("tasks").child(button("tasks")));
    AnimatedSidebarProvider::new("app")
        .on_open_change(|open, _, cx| log(cx, format!("open:{open}")))
        .on_open_mobile_change(|open, _, cx| log(cx, format!("sheet:{open}")))
        .child(AnimatedSidebar::new().child(AnimatedSidebarContent::new().child(menu)))
        .child(AnimatedSidebarInset::new().child(AnimatedSidebarTrigger::new("trigger")))
}

#[gpui::test]
fn folds_and_unfolds(cx: &mut TestAppContext) {
    let cx = stage(cx, 900., || app(false));
    // The items are 36px high from 8px down, and the trigger is right of the sidebar.
    click(cx, 40., 64.);
    click(cx, 276., 20.);
    assert_eq!(lines(cx), "tasks open:false");
    // The page has moved up to the rail. A button with a submenu unfolds it.
    click(cx, 88., 20.);
    click(cx, 276., 20.);
    click(cx, 30., 26.);
    assert_eq!(lines(cx), "open:true open:false people open:true");
    key(cx, "ctrl-b");
    key(cx, "cmd-b");
    key(cx, "b");
    assert_eq!(lines(cx), "open:false open:true");
}

#[gpui::test]
fn a_submenu_is_out_of_reach_in_the_rail(cx: &mut TestAppContext) {
    let cx = stage(cx, 900., || app(true));
    click(cx, 100., 64.);
    assert_eq!(lines(cx), "all");
    key(cx, "ctrl-b");
    // The next item is there instead.
    click(cx, 40., 64.);
    assert_eq!(lines(cx), "open:false tasks");
}

#[gpui::test]
fn the_caller_decides_when_controlled(cx: &mut TestAppContext) {
    let cx = stage(cx, 900., || app(false).open(true));
    key(cx, "ctrl-b");
    click(cx, 276., 20.);
    assert_eq!(lines(cx), "open:false open:false");
}

#[gpui::test]
fn a_narrow_window_has_a_sheet(cx: &mut TestAppContext) {
    let cx = stage(cx, 400., || app(true));
    let trigger = crate::aria::testing::tree(cx);
    assert!(
        trigger.contains(r#"Button "Toggle sidebar" collapsed"#),
        "{trigger}"
    );
    click(cx, 20., 20.);
    let sheet = crate::aria::testing::tree(cx);
    for line in [
        r#"Dialog "Sidebar" modal"#,
        r#"Button "people" current page expanded"#,
    ] {
        assert!(sheet.contains(line), "{sheet}");
    }
    assert_eq!(lines(cx), "sheet:true");
    // A button that toggles a submenu leaves the sheet open, a page closes it.
    click(cx, 40., 26.);
    click(cx, 100., 64.);
    assert_eq!(lines(cx), "people all sheet:false");
    // The focus moves into the sheet, and back to the trigger behind it.
    click(cx, 20., 20.);
    key(cx, "enter");
    key(cx, "escape");
    key(cx, "enter");
    assert_eq!(lines(cx), "sheet:true people sheet:false sheet:true");
    click(cx, 390., 300.);
    assert_eq!(lines(cx), "sheet:false");
}

#[gpui::test]
fn every_shape_is_drawn(cx: &mut TestAppContext) {
    use SidebarCollapsible as Folds;
    for variant in [
        SidebarVariant::Sidebar,
        SidebarVariant::Floating,
        SidebarVariant::Inset,
    ] {
        for folds in [Folds::Icon, Folds::Offcanvas, Folds::None] {
            let cx = stage(cx, 900., move || {
                let sidebar = AnimatedSidebar::new()
                    .side(SidebarSide::Right)
                    .variant(variant)
                    .collapsible(folds)
                    .child(AnimatedSidebarRail::new());
                AnimatedSidebarProvider::new("app")
                    .child(AnimatedSidebarInset::new())
                    .child(sidebar)
            });
            key(cx, "ctrl-b");
            key(cx, "ctrl-b");
        }
    }
}

#[gpui::test]
fn the_page_is_a_card_on_either_side(cx: &mut TestAppContext) {
    for right in [false, true] {
        let cx = stage(cx, 900., move || {
            let side = [SidebarSide::Left, SidebarSide::Right][usize::from(right)];
            let sidebar = AnimatedSidebar::new()
                .side(side)
                .variant(SidebarVariant::Inset)
                .into_any_element();
            let page = AnimatedSidebarInset::new()
                .child(div().debug_selector(|| "page".into()).size_full())
                .into_any_element();
            let mut parts = [sidebar, page];
            if right {
                parts.reverse();
            }
            AnimatedSidebarProvider::new("app").children(parts)
        });
        let page = cx.debug_bounds("page").expect("the page is drawn");
        assert_eq!(page.top(), px(8.));
    }
}

#[gpui::test]
fn groups_can_have_the_same_label(cx: &mut TestAppContext) {
    let read = crate::aria::testing::read(cx, || {
        let group = || AnimatedSidebarGroup::new().child(AnimatedSidebarGroupLabel::new("More"));
        let content = AnimatedSidebarContent::new().child(group()).child(group());
        AnimatedSidebarProvider::new("app").child(AnimatedSidebar::new().child(content))
    });
    assert_eq!(read.matches("More").count(), 2, "{read}");
}
