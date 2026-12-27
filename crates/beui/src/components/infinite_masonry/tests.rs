use super::*;
use gpui::{Context, Render, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext};
use std::{cell::RefCell, time::Duration};

#[derive(Default)]
struct Log {
    asked: usize,
    /// Items drawn since it was last cleared.
    drawn: Vec<u32>,
}

/// One column of items 50px high, in a view of 300px.
struct Stage {
    items: Vec<u32>,
    estimate: f32,
    has_more: bool,
    loading: bool,
    height: f32,
    log: Rc<RefCell<Log>>,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (items, keys) = (self.items.clone(), self.items.clone());
        let (drawing, asking) = (self.log.clone(), self.log.clone());
        let estimate = self.estimate;
        InfiniteMasonry::new("feed", items.len(), move |index, _, _| {
            drawing.borrow_mut().drawn.push(items[index]);
            div().h(px(50.)).into_any_element()
        })
        .item_key(move |index| ("item", keys[index]))
        .estimate_size(move |_| estimate)
        .on_load_more(move |_, _| asking.borrow_mut().asked += 1)
        .has_more(self.has_more)
        .loading(self.loading)
        .max_columns(1)
        .gap(0.)
        .overscan(0)
        .p_0()
        .border_0()
        .h(px(self.height))
        .w(px(200.))
    }
}

fn stage(
    items: impl IntoIterator<Item = u32>,
    estimate: f32,
    cx: &mut TestAppContext,
) -> (
    gpui::Entity<Stage>,
    Rc<RefCell<Log>>,
    &mut VisualTestContext,
) {
    cx.update(crate::init);
    let log = Rc::new(RefCell::new(Log::default()));
    let (items, given) = (items.into_iter().collect(), log.clone());
    let (view, cx) = cx.add_window_view(|_, _| Stage {
        items,
        estimate,
        has_more: true,
        loading: false,
        height: 300.,
        log: given,
    });
    frames(cx);
    (view, log, cx)
}

fn frames(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn scroll(cx: &mut VisualTestContext, by: f32) {
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(100.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-by))),
        ..Default::default()
    });
    frames(cx);
}

/// The items that a new frame draws.
fn drawn(cx: &mut VisualTestContext, log: &Rc<RefCell<Log>>) -> Vec<u32> {
    log.borrow_mut().drawn.clear();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let mut drawn = log.borrow().drawn.clone();
    drawn.sort_unstable();
    drawn.dedup();
    drawn
}

#[gpui::test]
fn draws_only_what_shows(cx: &mut TestAppContext) {
    let (_, log, cx) = stage(0..10_000, 50., cx);
    let first = drawn(cx, &log);
    assert!(
        first.starts_with(&[0, 1, 2, 3, 4, 5]) && first.len() < 10,
        "{first:?}"
    );
    scroll(cx, 100_000.);
    let middle = drawn(cx, &log);
    assert!(
        middle.contains(&2000) && middle.contains(&2005),
        "{middle:?}"
    );
    assert!(middle.len() < 10, "{middle:?}");
    assert_eq!(log.borrow().asked, 0);
}

#[gpui::test]
fn asks_once_for_each_page(cx: &mut TestAppContext) {
    let (view, log, cx) = stage(0..20, 50., cx);
    assert_eq!(log.borrow().asked, 0);
    scroll(cx, 5000.);
    assert_eq!(log.borrow().asked, 1);
    let load = |cx: &mut VisualTestContext, loading, count: u32| {
        view.update(cx, |stage, cx| {
            stage.loading = loading;
            stage.items = (0..count).collect();
            cx.notify();
        });
        frames(cx);
    };
    load(cx, true, 20);
    scroll(cx, 5000.);
    assert_eq!(log.borrow().asked, 1);
    load(cx, false, 40);
    assert_eq!(log.borrow().asked, 1);
    scroll(cx, 5000.);
    assert_eq!(log.borrow().asked, 2);
    // A page that brings nothing is asked for again, and nothing is once there is no more.
    load(cx, true, 40);
    load(cx, false, 40);
    assert_eq!(log.borrow().asked, 3);
    view.update(cx, |stage, cx| {
        stage.has_more = false;
        cx.notify();
    });
    frames(cx);
    scroll(cx, -200.);
    scroll(cx, 5000.);
    assert_eq!(log.borrow().asked, 3);
}

#[gpui::test]
fn wrong_estimates_settle(cx: &mut TestAppContext) {
    for estimate in [5., 400.] {
        let (_, log, cx) = stage(0..100, estimate, cx);
        let first = drawn(cx, &log);
        assert!(first.starts_with(&[0, 1, 2, 3, 4, 5]), "{first:?}");
        for _ in 0..200 {
            scroll(cx, 500.);
        }
        let last = drawn(cx, &log);
        assert!(last.ends_with(&[95, 96, 97, 98, 99]), "{last:?}");
        for _ in 0..200 {
            scroll(cx, -500.);
        }
        assert_eq!(drawn(cx, &log).first(), Some(&0));
    }
}

#[gpui::test]
fn copes_with_no_room_and_no_items(cx: &mut TestAppContext) {
    let (view, log, cx) = stage(0..20, 50., cx);
    scroll(cx, 5000.);
    for (height, count) in [(0., 20), (300., 0), (300., 3), (300., 20)] {
        view.update(cx, |stage, cx| {
            stage.height = height;
            stage.items = (0..count).collect();
            stage.has_more = false;
            cx.notify();
        });
        frames(cx);
        let drawn = drawn(cx, &log);
        assert_eq!(
            drawn.is_empty(),
            height == 0. || count == 0,
            "{height} {count}"
        );
    }
}

#[gpui::test]
fn keys_scroll_it_once_it_has_focus(cx: &mut TestAppContext) {
    let (_, log, cx) = stage(0..1000, 50., cx);
    cx.simulate_keystrokes("end");
    for _ in 0..5 {
        frames(cx);
    }
    assert_eq!(drawn(cx, &log).first(), Some(&0));
    cx.update(|window, cx| window.focus_next(cx));
    let mut after = |keys: &str| {
        cx.simulate_keystrokes(keys);
        for _ in 0..5 {
            frames(cx);
        }
        drawn(cx, &log)
    };
    // Three pages, which are longer on macOS, and twice 40px. It draws one item above.
    let first = if cfg!(target_os = "macos") { 17 } else { 16 };
    assert_eq!(
        after("pagedown space pagedown down down").first(),
        Some(&first)
    );
    assert_eq!(after("up up pageup shift-space pageup").first(), Some(&0));
    assert_eq!(after("end").last(), Some(&999));
    assert_eq!(after("home").first(), Some(&0));
    assert_eq!(after("ctrl-end").first(), Some(&0));
}

#[gpui::test]
fn the_wheel_takes_over_from_a_key(cx: &mut TestAppContext) {
    let (_, log, cx) = stage(0..1000, 50., cx);
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("end");
    cx.executor().advance_clock(Duration::from_millis(64));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    scroll(cx, -100_000.);
    for _ in 0..5 {
        frames(cx);
    }
    assert_eq!(drawn(cx, &log).first(), Some(&0));
}
