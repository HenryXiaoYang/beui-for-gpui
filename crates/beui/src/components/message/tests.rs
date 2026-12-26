use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};
use gpui::{Global, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext};
use std::{cell::RefCell, rc::Rc};

#[test]
fn typing_dots_bob_one_after_the_other() {
    assert_eq!(dot(0, 0.), (0.28, 0.));
    // Highest halfway, but brightest long before, because the opacity is eased as a whole.
    let (opacity, y) = dot(0, TYPING_SECONDS / 2.);
    assert!(opacity < 0.5 && (y + 2.).abs() < 1e-2);
    let brightest = (0..100).map(|i| dot(0, TYPING_SECONDS * i as f32 / 200.).0);
    assert!((brightest.fold(0., f32::max) - 0.85).abs() < 1e-2);
    // The last one waits for its turn.
    assert_eq!(dot(2, 0.2), (0.28, 0.));
    let (late, first) = (dot(1, 0.14 + 0.3), dot(0, 0.3));
    assert!((late.0 - first.0).abs() < 1e-4 && (late.1 - first.1).abs() < 1e-4);
}

#[test]
fn a_run_of_one_speaker_is_continued() {
    let message = |from| Message::new("m", from);
    let group = MessageGroup::new()
        .message(message(MessageFrom::User))
        .message(message(MessageFrom::Assistant));
    assert_eq!(group.last, Some(MessageFrom::Assistant));
    let group = group.child(MessageMarker::new());
    assert_eq!(group.last, None);
}

/// What a conversation in the tests has seen.
#[derive(Default)]
struct Log {
    /// The messages drawn since this was last cleared.
    drawn: Vec<usize>,
    following: Vec<bool>,
    /// Those drawn that would still make their entrance.
    entering: Vec<usize>,
}

#[derive(Clone)]
struct Chat {
    ids: Vec<usize>,
    /// How many lines the last message has.
    lines: usize,
    log: Rc<RefCell<Log>>,
}

impl Global for Chat {}

fn conversation(
    count: usize,
    cx: &mut TestAppContext,
) -> (Rc<RefCell<Log>>, &mut VisualTestContext) {
    let log = Rc::<RefCell<Log>>::default();
    let chat = Chat {
        ids: (0..count).collect(),
        lines: 1,
        log: log.clone(),
    };
    let cx = stage(chat, draw, cx);
    frames(cx, 4);
    log.borrow_mut().drawn.clear();
    (log, cx)
}

fn draw(chat: &Chat, _: &mut Window, _: &mut App) -> AnyElement {
    let (rows, log, seen) = (chat.clone(), chat.log.clone(), chat.log.clone());
    let list = MessageScroller::new("chat")
        .messages(chat.ids.clone(), move |index, _, _| {
            let id = rows.ids[index];
            let mut log = log.borrow_mut();
            log.drawn.push(id);
            if !agent::settled() {
                log.entering.push(id);
            }
            let last = index + 1 == rows.ids.len();
            // Heights differ from row to row.
            let lines = if last { rows.lines } else { 1 + id % 5 };
            Message::new("message", MessageFrom::Assistant)
                .animate_in(true)
                .child(div().w_full().h(px(20. * lines as f32)))
        })
        .rail(|index| TranscriptEntry::new(MessageFrom::User, format!("Message {index}")))
        .gap(px(10.))
        .on_follow_change(move |following, _, _| seen.borrow_mut().following.push(following));
    div().w(px(400.)).h(px(300.)).child(list).into_any_element()
}

fn wheel(cx: &mut VisualTestContext, y: f32) {
    cx.simulate_mouse_move(point(px(100.), px(100.)), None, Modifiers::default());
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(100.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(y))),
        ..Default::default()
    });
    frames(cx, 1);
}

fn drawn(log: &RefCell<Log>) -> Vec<usize> {
    let mut drawn = std::mem::take(&mut log.borrow_mut().drawn);
    drawn.sort_unstable();
    drawn.dedup();
    drawn
}

#[gpui::test]
fn only_messages_near_the_view_are_drawn(cx: &mut TestAppContext) {
    let (log, cx) = conversation(20_000, cx);
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
    let seen = drawn(&log);
    assert!(seen.contains(&19_999) && seen.len() < 25, "{seen:?}");
}

#[gpui::test]
fn it_follows_until_the_reader_scrolls_up(cx: &mut TestAppContext) {
    let (log, cx) = conversation(500, cx);
    cx.update(|_, cx| change::<Chat>(cx, |chat| chat.lines = 40));
    frames(cx, 60);
    log.borrow_mut().drawn.clear();
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
    // The last message is higher than the view, so what is over it is out of reach by now.
    assert_eq!(drawn(&log), [499]);
    assert!(log.borrow().following.is_empty());

    wheel(cx, 900.);
    assert_eq!(log.borrow().following, [false]);
    frames(cx, 1);
    log.borrow_mut().drawn.clear();
    cx.update(|_, cx| change::<Chat>(cx, |chat| chat.lines = 80));
    frames(cx, 60);
    // It stays where the reader is while the message grows.
    assert!(drawn(&log).contains(&497));

    wheel(cx, -9_000.);
    assert_eq!(log.borrow().following, [false, true]);
}

#[gpui::test]
fn the_jump_button_returns_to_the_latest_message(cx: &mut TestAppContext) {
    let (log, cx) = conversation(2_000, cx);
    wheel(cx, 20_000.);
    frames(cx, 30);
    log.borrow_mut().drawn.clear();
    // The button is centred, 12px over the bottom edge.
    click(cx, 200., 272.);
    frames(cx, 90);
    assert_eq!(log.borrow().following, [false, true]);
    log.borrow_mut().drawn.clear();
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
    assert!(drawn(&log).contains(&1_999));
}

#[gpui::test]
fn an_entrance_does_not_play_again(cx: &mut TestAppContext) {
    let (log, cx) = conversation(300, cx);
    frames(cx, 90);
    log.borrow_mut().entering.clear();
    wheel(cx, 5_000.);
    frames(cx, 4);
    wheel(cx, -5_000.);
    frames(cx, 4);
    assert!(log.borrow().entering.is_empty());
    cx.update(|_, cx| change::<Chat>(cx, |chat| chat.ids.push(300)));
    frames(cx, 1);
    assert!(log.borrow().entering.iter().all(|id| *id == 300));
    assert!(!log.borrow().entering.is_empty());
}

#[gpui::test]
fn messages_can_go_away_and_come_back(cx: &mut TestAppContext) {
    let (log, cx) = conversation(300, cx);
    wheel(cx, 2_000.);
    cx.update(|_, cx| change::<Chat>(cx, |chat| chat.ids.clear()));
    frames(cx, 3);
    log.borrow_mut().drawn.clear();
    cx.update(|_, cx| change::<Chat>(cx, |chat| chat.ids = vec![7]));
    frames(cx, 3);
    assert_eq!(drawn(&log), [7]);
}

#[gpui::test]
fn keys_scroll_the_conversation(cx: &mut TestAppContext) {
    let (log, cx) = conversation(300, cx);
    // The rail comes before the conversation.
    press(cx, "shift-tab home");
    frames(cx, 90);
    log.borrow_mut().drawn.clear();
    cx.update(|window, _| window.refresh());
    frames(cx, 1);
    assert!(drawn(&log).contains(&0));
    assert_eq!(log.borrow().following, [false]);
    press(cx, "end");
    frames(cx, 90);
    assert_eq!(log.borrow().following, [false, true]);
}

/// The rows drawn, and whether each is read out.
type Spoken = Rc<RefCell<Vec<(usize, bool)>>>;

/// A conversation as an app has it: long, with an answer that streams in at its end.
#[derive(Clone)]
struct Talk {
    count: usize,
    busy: bool,
    answer: &'static str,
    log: Spoken,
}

impl Global for Talk {}

fn app(app: &Talk, _: &mut Window, _: &mut App) -> AnyElement {
    let state = app.clone();
    let list = MessageScroller::new("chat")
        .busy(app.busy)
        .smooth(false)
        .messages(0..app.count, move |index, _, _| {
            let read_out = crate::text::live() == Some(gpui::accesskit::Live::Polite);
            state.log.borrow_mut().push((index, read_out));
            let row = Message::new("message", MessageFrom::Assistant);
            if index + 1 < state.count || state.answer.is_empty() {
                let folded = MessageBubbleCollapsible::new("fold")
                    .collapsed_lines(1)
                    .child(div().id("tall").h(px(300.)));
                return row.child(folded).into_any_element();
            }
            row.child(text(state.answer).id("answer"))
                .into_any_element()
        });
    div()
        .w(px(400.))
        .h(px(300.))
        .type_px(14., 24.)
        .child(list)
        .into_any_element()
}

fn show(cx: &mut TestAppContext) -> (Spoken, &mut VisualTestContext) {
    let log = Spoken::default();
    let start = Talk {
        count: 50,
        busy: false,
        answer: "",
        log: log.clone(),
    };
    let cx = stage(start, app, cx);
    frames(cx, 4);
    (log, cx)
}

#[gpui::test]
fn an_answer_is_read_out_once_it_is_complete_and_history_never(cx: &mut TestAppContext) {
    let (log, cx) = show(cx);
    let spoken = |cx: &mut VisualTestContext, change_app: fn(&mut Talk)| {
        log.borrow_mut().clear();
        cx.update(|_, cx| change::<Talk>(cx, change_app));
        frames(cx, 2);
        let mut spoken: Vec<_> = log
            .borrow()
            .iter()
            .filter(|row| row.1)
            .map(|row| row.0)
            .collect();
        spoken.dedup();
        spoken
    };
    assert!(spoken(cx, |_| {}).is_empty());
    assert!(
        spoken(cx, |app| (app.count, app.busy, app.answer) =
            (51, true, "One"))
        .is_empty()
    );
    assert!(spoken(cx, |app| app.answer = "One two").is_empty());
    assert_eq!(spoken(cx, |app| app.busy = false), [50]);
    wheel(cx, 2_000.);
    frames(cx, 2);
    wheel(cx, -4_000.);
    assert!(spoken(cx, |_| {}).is_empty());
}

#[gpui::test]
fn what_was_unfolded_stays_so_out_of_view(cx: &mut TestAppContext) {
    let (_, cx) = show(cx);
    let places = |cx: &mut VisualTestContext| {
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let tree = cx.update(|window, _| window.debug_a11y_tree_json());
        tree.unwrap().matches("Show less").count()
    };
    assert_eq!(places(cx), 0);
    // The button of the last message.
    click(cx, 30., 285.);
    frames(cx, 60);
    assert_eq!(places(cx), 1);
    // A message with focus stays there.
    cx.update(|window, cx| window.blur(cx));
    wheel(cx, 2_000.);
    frames(cx, 30);
    assert_eq!(places(cx), 0);
    wheel(cx, -9_000.);
    frames(cx, 30);
    assert_eq!(places(cx), 1);
}
