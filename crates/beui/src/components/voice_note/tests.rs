use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};
use gpui::{Global, TestAppContext, VisualTestContext};
use std::cell::RefCell;

#[derive(Clone, Default)]
struct Page {
    limit: Option<Duration>,
    disabled: bool,
    gone: bool,
    log: Rc<RefCell<Vec<String>>>,
}

impl Global for Page {}

fn page(page: &Page, window: &mut Window, cx: &mut App) -> AnyElement {
    let say = |what: &'static str| {
        let log = page.log.clone();
        move || log.borrow_mut().push(what.into())
    };
    let (started, discarded) = (say("start"), say("discard"));
    let log = page.log.clone();
    let mut note = VoiceNote::new("note")
        .disabled(page.disabled)
        .on_record_start(move |_, _| started())
        .on_discard(move |_, _| discarded())
        .on_send(move |length, _, _| {
            log.borrow_mut()
                .push(format!("send {}", length.as_millis()));
        });
    if let Some(limit) = page.limit {
        note = note.max_duration(limit);
    }
    let other = window.use_keyed_state("other", cx, |_, cx| cx.focus_handle());
    div()
        .w(px(400.))
        .children((!page.gone).then_some(note))
        .child(
            div()
                .id("other")
                .track_focus(other.read(cx))
                .role(Role::Button)
                .h(px(40.)),
        )
        .into_any_element()
}

fn tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap()
}

#[gpui::test]
fn it_records_until_it_is_sent_or_thrown_away(cx: &mut TestAppContext) {
    let start = Page::default();
    let log = start.log.clone();
    let cx = stage(start, page, cx);
    click(cx, 200., 20.);
    // The mic is gone, so a second click has nothing to press there.
    click(cx, 200., 20.);
    frames(cx, 60);
    press(cx, "escape");
    frames(cx, 60);
    assert_eq!(*log.borrow(), ["start", "discard"]);
    // Focus is on the mic again, and then on the button that sends.
    press(cx, "enter");
    frames(cx, 60);
    press(cx, "enter");
    let log = log.borrow();
    assert!(log.len() == 4 && log[3].starts_with("send "), "{log:?}");
}

#[gpui::test]
fn the_limit_does_not_take_the_focus_from_elsewhere(cx: &mut TestAppContext) {
    let start = Page {
        limit: Some(Duration::from_millis(900)),
        ..Page::default()
    };
    let log = start.log.clone();
    let cx = stage(start, page, cx);
    click(cx, 200., 20.);
    frames(cx, 10);
    click(cx, 200., 60.);
    frames(cx, 120);
    assert_eq!(log.borrow().len(), 2);
    // It would start again if the mic had it.
    press(cx, "enter");
    assert_eq!(log.borrow().len(), 2);
}

#[gpui::test]
fn it_can_be_disabled_or_removed(cx: &mut TestAppContext) {
    let start = Page::default();
    let log = start.log.clone();
    let cx = stage(start, page, cx);
    click(cx, 200., 20.);
    frames(cx, 5);
    cx.update(|_, cx| change(cx, |page: &mut Page| page.gone = true));
    frames(cx, 30);
    cx.update(|_, cx| {
        change(cx, |page: &mut Page| {
            (page.gone, page.disabled) = (false, true)
        })
    });
    frames(cx, 2);
    click(cx, 200., 20.);
    assert_eq!(*log.borrow(), ["start"]);
    assert!(tree(cx).contains("Record voice note"));
}
