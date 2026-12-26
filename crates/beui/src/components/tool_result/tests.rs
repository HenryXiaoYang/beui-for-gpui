use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};

#[derive(Clone)]
struct Page {
    status: ToolResultStatus,
    lines: usize,
    collapse: bool,
    opened: Rc<std::cell::RefCell<Vec<bool>>>,
}

impl gpui::Global for Page {}

fn page(page: &Page, _: &mut Window, _: &mut App) -> AnyElement {
    let opened = page.opened.clone();
    let output = "a line of output that is too long for one row\n".repeat(page.lines);
    let result = ToolResult::new("result", "terminal.run", "Running tests")
        .status(page.status)
        .collapse_on_complete(page.collapse)
        .max_height(100.)
        .on_open_change(move |open, _, _| opened.borrow_mut().push(open))
        .child(ToolResultOutput::new("output", output));
    div()
        .w(px(300.))
        .child(result)
        .child(div().h(px(10.)).debug_selector(|| "below".into()))
        .into_any_element()
}

#[gpui::test]
fn it_opens_for_a_run_and_folds_after_it(cx: &mut gpui::TestAppContext) {
    let opened = Rc::default();
    let start = Page {
        status: Status::Running,
        lines: 0,
        collapse: true,
        opened: Rc::clone(&opened),
    };
    let cx = stage(start, page, cx);
    let height = |cx: &mut gpui::VisualTestContext| {
        cx.debug_bounds("below")
            .map(|bounds| f32::from(bounds.top()))
    };
    // The row, a gap and padding.
    assert_eq!(height(cx), Some(36. + 6. + 24.));
    cx.update(|_, cx| change(cx, |page: &mut Page| page.lines = 1000));
    frames(cx, 100);
    assert_eq!(height(cx), Some(142.));
    cx.update(|_, cx| change(cx, |page: &mut Page| page.status = Status::Success));
    frames(cx, 20);
    assert_eq!(height(cx), Some(36.));
    click(cx, 20., 18.);
    press(cx, "enter");
    press(cx, "space");
    frames(cx, 20);
    assert_eq!(height(cx), Some(142.));
    let change_to = |cx: &mut gpui::VisualTestContext, status, collapse| {
        cx.update(|_, cx| {
            change(cx, |page: &mut Page| {
                (page.status, page.collapse) = (status, collapse);
            });
        });
        frames(cx, 20);
    };
    change_to(cx, Status::Running, false);
    change_to(cx, Status::Error, false);
    assert_eq!(height(cx), Some(142.));
    assert_eq!(*opened.borrow(), [false, true, false, true]);
}

#[gpui::test]
fn a_screen_reader_finds_what_is_seen(cx: &mut gpui::TestAppContext) {
    let start = Page {
        status: Status::Running,
        lines: 1,
        collapse: true,
        opened: Rc::default(),
    };
    let cx = stage(start, page, cx);
    let expected = r#"Button "Running tests terminal.run Running" expanded
  Label ="Running tests"
  Label ="terminal.run"
  Label ="Running"
Region "Running tests"
  Log busy polite
    Code ="a line of output that is too long for one row"
"#;
    assert_eq!(crate::aria::testing::tree(cx), expected);
}
