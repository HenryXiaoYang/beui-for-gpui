use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};
use gpui::{Global, TestAppContext, VisualTestContext};

#[derive(Clone, Default)]
struct Demo {
    status: Status,
    said: Vec<&'static str>,
}

impl Global for Demo {}

fn say(word: &'static str, cx: &mut App) {
    change(cx, |demo: &mut Demo| demo.said.push(word));
}

fn page(demo: &Demo, _: &mut Window, _: &mut App) -> AnyElement {
    ToolApproval::new("card", "a.tool.with.a.very.long.name.".repeat(20))
        .status(demo.status)
        .default_open(true)
        .parameter(ToolParameter::new("long", "Value").text("unbroken".repeat(200)))
        .parameter(ToolParameter::new("empty", "Empty").value(ToolApprovalCode::new("")))
        .on_open_change(|open, _, cx| say(if open { "open" } else { "folded" }, cx))
        .on_approve(|_, cx| {
            change(cx, |demo: &mut Demo| demo.status = Status::Running);
            say("approve", cx);
        })
        .on_deny(|_, cx| say("deny", cx))
        .into_any_element()
}

fn said(cx: &mut VisualTestContext) -> Vec<&'static str> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Demo>().said))
}

#[gpui::test]
fn answering_folds_the_details_once(cx: &mut TestAppContext) {
    let cx = stage(Demo::default(), page, cx);
    // Details, then "Allow once".
    press(cx, "tab tab enter");
    assert_eq!(said(cx), ["approve", "folded"]);
    // The buttons are on their way out, and take nothing more.
    press(cx, "enter");
    assert_eq!(said(cx), Vec::<&str>::new());
    frames(cx, 60);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.status = Status::Complete));
    frames(cx, 60);
    assert_eq!(said(cx), Vec::<&str>::new());
}

#[gpui::test]
fn the_details_toggle_however_fast(cx: &mut TestAppContext) {
    let cx = stage(Demo::default(), page, cx);
    // Under the name of the tool, next to the icon.
    let trigger = (90., 65.);
    click(cx, trigger.0, trigger.1);
    click(cx, trigger.0, trigger.1);
    click(cx, trigger.0, trigger.1);
    assert_eq!(said(cx), ["folded", "open", "folded"]);
    press(cx, "space");
    frames(cx, 60);
    assert_eq!(said(cx), ["open"]);
}
