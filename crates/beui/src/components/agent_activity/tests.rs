use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};
use std::cell::RefCell;

#[derive(Clone)]
struct Page {
    status: AgentActivityStatus,
    steps: Vec<&'static str>,
    text: usize,
    max_height: f32,
    collapse: bool,
    opened: Rc<RefCell<Vec<bool>>>,
}

impl gpui::Global for Page {}

impl Default for Page {
    fn default() -> Self {
        Self {
            status: Status::Working,
            steps: vec!["a"],
            text: 0,
            max_height: 100.,
            collapse: true,
            opened: Rc::default(),
        }
    }
}

fn page(page: &Page, _: &mut Window, _: &mut App) -> AnyElement {
    let opened = page.opened.clone();
    let steps = page.steps.iter();
    let steps =
        steps.map(|&id| AgentActivityStep::new(id, "A step").status(AgentStepStatus::Active));
    let mut activity = AgentActivity::new("activity")
        .status(page.status)
        .max_height(page.max_height)
        .collapse_on_complete(page.collapse)
        .on_open_change(move |open, _, _| opened.borrow_mut().push(open))
        .items(steps);
    if page.text > 0 {
        let text = "Reasoning in many words. ".repeat(page.text);
        activity = activity.item(AgentActivityText::new("text", text));
    }
    div()
        .w(px(300.))
        .child(activity)
        .child(div().h(px(10.)).debug_selector(|| "below".into()))
        .into_any_element()
}

fn height(cx: &mut gpui::VisualTestContext) -> f32 {
    let below = cx.debug_bounds("below");
    below.map_or(-1., |bounds| f32::from(bounds.top()))
}

fn set(cx: &mut gpui::VisualTestContext, edit: impl FnOnce(&mut Page)) {
    cx.update(|_, cx| change(cx, edit));
    frames(cx, 1);
}

#[gpui::test]
fn it_keeps_its_height_while_working_and_folds_after(cx: &mut gpui::TestAppContext) {
    let start = Page::default();
    let opened = start.opened.clone();
    let cx = stage(start, page, cx);
    assert_eq!(height(cx), 128.);
    // 50,000 characters more.
    set(cx, |page| page.text = 2000);
    frames(cx, 60);
    assert_eq!(height(cx), 128.);
    set(cx, |page| page.status = Status::Complete);
    frames(cx, 20);
    assert_eq!(height(cx), 28.);
    click(cx, 20., 14.);
    frames(cx, 20);
    assert_eq!(height(cx), 128.);
    press(cx, "enter");
    frames(cx, 20);
    assert_eq!(height(cx), 28.);
    // Few rows take only the room they need.
    set(cx, |page| page.text = 0);
    press(cx, "space");
    frames(cx, 20);
    assert_eq!(height(cx), 28. + 16. + 28.);
    assert_eq!(*opened.borrow(), [true, false, true]);
}

#[gpui::test]
fn rows_come_and_go_at_any_time(cx: &mut gpui::TestAppContext) {
    let page_of = |status| Page {
        status,
        max_height: 500.,
        collapse: false,
        ..Page::default()
    };
    let cx = stage(page_of(Status::Working), page, cx);
    set(cx, |page| page.status = Status::Complete);
    let rows = |count: usize| 28. + 16. + 28. * count as f32 + 2. * count.saturating_sub(1) as f32;
    assert_eq!(height(cx), rows(1));
    // A row that leaves gives up its room at once, also when it is back before it has gone.
    for steps in [
        vec!["a", "b", "c"],
        vec!["c", "a"],
        vec!["b", "c"],
        vec![],
        vec!["a", "c"],
    ] {
        let count = steps.len();
        set(cx, |page| page.steps = steps);
        assert_eq!(height(cx), rows(count));
        frames(cx, 3);
    }
    frames(cx, 60);
    assert_eq!(height(cx), rows(2));
}
