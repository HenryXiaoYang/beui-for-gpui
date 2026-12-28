use super::*;
use crate::testing::{frames, stroke};
use gpui::{
    Context, Global, Modifiers, MouseButton, Point, Render, TestAppContext, VisualTestContext,
};

#[derive(Default)]
struct Setup {
    disabled: bool,
    empty: bool,
    expanded: Option<bool>,
    opened: Vec<bool>,
    expansions: Vec<bool>,
    clicks: usize,
}

impl Global for Setup {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let setup = cx.global::<Setup>();
        let names = ["a", "b", "c", "d", "e", "f"];
        let names = names.into_iter().filter(|_| !setup.empty);
        let mut folder = ProjectFolder::new("folder", "Folder")
            .previews(names.map(|name| ProjectFolderPreview::new(name, move |_, _| text(name))))
            .disabled(setup.disabled)
            .on_open_change(|open, _, cx| cx.global_mut::<Setup>().opened.push(open))
            .on_expanded_change(|expanded, _, cx| {
                cx.global_mut::<Setup>().expansions.push(expanded);
            })
            .on_click(|_, cx| cx.global_mut::<Setup>().clicks += 1);
        if let Some(expanded) = setup.expanded {
            folder = folder.expanded(expanded);
        }
        let page = div().size_full().flex().child(folder);
        crate::interaction::browser_focus(page, window, cx)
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

const FRONT: Point<Pixels> = point(px(140.), px(180.));
/// Beside the folder and the laid out cards.
const BESIDE: Point<Pixels> = point(px(8.), px(300.));

fn click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn opened(cx: &mut VisualTestContext) -> Vec<bool> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Setup>().opened))
}

fn expansions(cx: &mut VisualTestContext) -> Vec<bool> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Setup>().expansions))
}

#[gpui::test]
fn the_pointer_opens_it_and_a_click_lays_the_cards_out(cx: &mut TestAppContext) {
    let cx = stage(Setup::default(), cx);
    cx.simulate_mouse_move(FRONT, None, Modifiers::default());
    frames(cx, 1);
    assert_eq!(opened(cx), [true]);
    cx.simulate_mouse_move(BESIDE, None, Modifiers::default());
    frames(cx, 1);
    assert_eq!(opened(cx), [false]);
    click(cx, FRONT);
    assert_eq!(expansions(cx), [true]);
    frames(cx, 60);
    // The dialog fills the window but for a gutter, and what is beside its panel lets it through.
    let (width, height) = cx.update(|window, _| {
        let view = window.viewport_size();
        (view.width, view.height)
    });
    assert!(width > px(1100.), "the panel leaves room beside it");
    click(cx, point(px(60.), height / 2.));
    assert_eq!(expansions(cx), [false]);
    // On their way back the cards let the pointer through, and turn round.
    frames(cx, 5);
    click(cx, FRONT);
    assert_eq!(expansions(cx), [true]);
    frames(cx, 60);
    cx.simulate_keystrokes("escape");
    frames(cx, 60);
    assert_eq!(expansions(cx), [false]);
    assert_eq!(cx.update(|_, cx| cx.global::<Setup>().clicks), 2);
}

#[gpui::test]
fn it_works_with_the_keyboard_alone(cx: &mut TestAppContext) {
    let cx = stage(Setup::default(), cx);
    let enter = |cx: &mut VisualTestContext| {
        stroke(cx, "enter");
        frames(cx, 2);
    };
    cx.simulate_mouse_move(BESIDE, None, Modifiers::default());
    frames(cx, 1);
    opened(cx);
    cx.simulate_keystrokes("tab");
    frames(cx, 1);
    assert_eq!(opened(cx), [true]);
    enter(cx);
    assert_eq!(expansions(cx), [true]);
    // The close button has the focus, and keeps it.
    cx.simulate_keystrokes("tab");
    enter(cx);
    assert_eq!(expansions(cx), [false]);
    frames(cx, 60);
    // The folder has it again.
    enter(cx);
    assert_eq!(expansions(cx), [true]);
}

#[gpui::test]
fn a_caller_can_control_the_overlay(cx: &mut TestAppContext) {
    let setup = Setup {
        expanded: Some(true),
        ..Setup::default()
    };
    let cx = stage(setup, cx);
    frames(cx, 5);
    cx.simulate_keystrokes("escape");
    frames(cx, 60);
    // It has only been asked for, and can be asked for again.
    cx.simulate_keystrokes("escape");
    frames(cx, 1);
    assert_eq!(expansions(cx), [false, false]);
    cx.update(|_, cx| {
        cx.global_mut::<Setup>().expanded = Some(false);
        cx.refresh_windows();
    });
    frames(cx, 60);
    click(cx, FRONT);
    assert_eq!(expansions(cx), [true]);
}

#[gpui::test]
fn a_disabled_or_empty_folder_stays_shut(cx: &mut TestAppContext) {
    let setup = Setup {
        disabled: true,
        ..Setup::default()
    };
    let cx = stage(setup, cx);
    click(cx, FRONT);
    assert!(opened(cx).is_empty() && expansions(cx).is_empty());
    cx.update(|_, cx| {
        let setup = cx.global_mut::<Setup>();
        (setup.disabled, setup.empty) = (false, true);
        cx.refresh_windows();
    });
    frames(cx, 1);
    click(cx, FRONT);
    assert!(expansions(cx).is_empty(), "nothing to lay out");
    assert_eq!(cx.update(|_, cx| cx.global::<Setup>().clicks), 1);
}

#[gpui::test]
fn without_motion_everything_is_there_at_once(cx: &mut TestAppContext) {
    let cx = stage(Setup::default(), cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    click(cx, FRONT);
    assert_eq!(expansions(cx), [true]);
    click(cx, BESIDE);
    assert_eq!(expansions(cx), [false]);
    frames(cx, 1);
    click(cx, FRONT);
    assert_eq!(expansions(cx), [true]);
}

#[gpui::test]
fn a_press_on_a_card_is_not_outside_of_a_popover_around_it(cx: &mut TestAppContext) {
    use crate::{overlay::overlay, testing};
    let cx = testing::window(
        Some([1100., 700.]),
        |window, cx| {
            let bounds = bounds_tracker("popover", window, cx);
            let card = ProjectFolderPreview::new("a", |_, _| div().size_full());
            let folder = ProjectFolder::new("folder", "Folder").preview(card);
            let popover = div().relative().size(px(300.)).child(bounds.probe());
            overlay("layer", popover.child(folder.default_expanded(true)))
                .panel(&bounds)
                .on_dismiss(|_, _, cx| testing::log(cx, "closed"))
        },
        cx,
    );
    frames(cx, 60);
    testing::click(cx, 550., 350.);
    assert_eq!(testing::lines(cx), "");
    testing::click(cx, 10., 350.);
    assert_eq!(testing::lines(cx), "closed");
}
