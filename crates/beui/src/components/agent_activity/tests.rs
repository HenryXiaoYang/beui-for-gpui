use super::*;
use crate::aria::testing;
use crate::shared::agent::stage::{Blank, change, click, frames, press, stage};
use std::{cell::RefCell, collections::HashSet};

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

#[derive(Clone)]
struct Run {
    status: AgentActivityStatus,
    steps: usize,
    /// The rows drawn since it was last cleared.
    drawn: Rc<RefCell<HashSet<usize>>>,
}

impl gpui::Global for Run {}

fn run(run: &Run, window: &mut Window, _: &mut App) -> AnyElement {
    window.request_animation_frame();
    let steps = (0..run.steps).map(|nth| {
        let drawn = run.drawn.clone();
        let step = AgentActivityTrace::new(format!("{nth}"), "run", "A step");
        step.icon(move |_, _| {
            drawn.borrow_mut().insert(nth);
            div()
        })
    });
    let activity = AgentActivity::new("activity")
        .status(run.status)
        .collapse_on_complete(false)
        .items(steps);
    div().w(px(300.)).child(activity).into_any_element()
}

#[gpui::test]
fn of_a_long_run_only_rows_near_the_view_are_drawn(cx: &mut gpui::TestAppContext) {
    let start = Run {
        status: Status::Working,
        steps: 500,
        drawn: Rc::default(),
    };
    let drawn = start.drawn.clone();
    let cx = stage(start, run, cx);
    let seen = |cx: &mut gpui::VisualTestContext| {
        drawn.borrow_mut().clear();
        frames(cx, 1);
        let drawn = drawn.borrow();
        (
            drawn.len(),
            drawn.iter().min().copied(),
            drawn.iter().max().copied(),
        )
    };
    // Also while they come in, once their sizes are known.
    frames(cx, 3);
    let (count, ..) = seen(cx);
    assert!(count < 40, "{count} rows");
    frames(cx, 200);
    let (count, _, last) = seen(cx);
    assert!(count < 30, "{count} rows");
    assert_eq!(last, Some(499));
    // The newest row still shows as it comes in.
    cx.update(|_, cx| change(cx, |run: &mut Run| run.steps = 501));
    assert_eq!(seen(cx).2, Some(500));
    // Afterwards it starts at the top, and the reader scrolls through all of it.
    cx.update(|_, cx| change(cx, |run: &mut Run| run.status = Status::Complete));
    frames(cx, 100);
    let (count, first, _) = seen(cx);
    assert!(count < 40, "{count} rows");
    assert_eq!(first, Some(0));
    for _ in 0..100 {
        cx.simulate_event(gpui::ScrollEvent {
            position: point(px(50.), px(100.)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-300.))),
            ..Default::default()
        });
        frames(cx, 1);
    }
    let (count, _, last) = seen(cx);
    assert!(count < 40, "{count} rows");
    assert_eq!(last, Some(500));
}

#[gpui::test]
fn a_screen_reader_finds_all_rows_of_a_long_run(cx: &mut gpui::TestAppContext) {
    let start = Run {
        status: Status::Working,
        steps: 100,
        drawn: Rc::default(),
    };
    let cx = stage(start, run, cx);
    frames(cx, 100);
    crate::aria::testing::tree(cx);
    frames(cx, 2);
    let tree = crate::aria::testing::tree(cx);
    assert_eq!(tree.matches("ListItem").count(), 100);
}

fn links(_: &Blank, _: &mut Window, _: &mut App) -> AnyElement {
    let result = |url: &'static str| AgentSearchResult::new("same", "A page").url(url);
    let search = AgentActivitySearch::new("search", "pages");
    let search = search.results([result("file:///etc/passwd"), result("https://beui.dev")]);
    let activity = AgentActivity::new("activity").item(search);
    div().w(px(300.)).child(activity).into_any_element()
}

#[gpui::test]
fn only_web_pages_open_and_ids_may_repeat(cx: &mut gpui::TestAppContext) {
    let cx = stage(Blank, links, cx);
    frames(cx, 60);
    // The header, padding, the query, and the first result.
    click(cx, 50., 28. + 8. + 30. + 14.);
    assert_eq!(cx.opened_url(), None);
    click(cx, 50., 28. + 8. + 30. + 30. + 14.);
    assert_eq!(cx.opened_url().as_deref(), Some("https://beui.dev"));
}

#[gpui::test]
fn a_screen_reader_finds_what_is_seen(cx: &mut gpui::TestAppContext) {
    let draw = |page: &Page, _: &mut Window, _: &mut App| {
        let result = AgentSearchResult::new("page", "A page").domain("beui.dev");
        let link = AgentSearchResult::new("link", "A link").url("https://beui.dev");
        let edit = AgentActivityTool::new("edit", "edit", "plan.ts");
        AgentActivity::new("activity")
            .status(page.status)
            .collapse_on_complete(false)
            .item(AgentActivityStep::new("step", "A step").meta("2s"))
            .item(AgentActivityText::new("text", "Some words"))
            .item(
                AgentActivitySearch::new("search", "pages")
                    .results([result, link])
                    .more_count(3),
            )
            .item(edit.additions(4).deletions(2))
            .item(AgentActivityTrace::new("trace", "run", "Ran").detail("a command"))
            .into_any_element()
    };
    let cx = stage(Page::default(), draw, cx);
    let expected = r#"
Region "Working through it…"
  List busy
    ListItem
      Label ="A step"
      Label ="2s"
    ListItem
      Label ="Some words"
    ListItem
      Label ="pages"
      ListItem
        Label ="A page"
        Label ="beui.dev"
      ListItem
        Link "A link"
      ListItem
        Label ="+3 more"
    ListItem
      Label ="Edit"
      Label ="plan.ts"
      Label ="+4"
      Label ="−2"
    ListItem
      Label ="Ran"
      Label ="a command"
"#;
    let tree = testing::tree(cx);
    assert!(
        tree.starts_with("Label =\"Working through it…\" polite"),
        "{tree}"
    );
    assert!(tree.ends_with(expected), "{tree}");
    set(cx, |page| page.status = Status::Complete);
    let tree = testing::tree(cx);
    let header = "Button \"Completed 5 steps\" expanded\nRegion \"Completed 5 steps\"\n";
    assert!(tree.starts_with(header), "{tree}");
}
