use super::{testing::*, *};
use gpui::TestAppContext;

/// Six rows, whose slots say where they are.
fn board() -> Plinko {
    Plinko::new("plinko")
        .slots(["a", "b", "c", "d", "e", "f", "g"])
        .on_land(|slot, value, _, cx| log(cx, format!("{slot} {value}")))
}

#[gpui::test]
fn the_app_decides_the_slots(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            board()
                .get_slot(|_, cx| {
                    thread_local!(static NEXT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
                    let slot = NEXT.replace(NEXT.get() + 1);
                    // The first answer comes last, and the fourth is no slot.
                    later([1., 0., 0.1, 0.2][slot], Ok([0, 6, 3, 99][slot]), cx)
                })
                .into_any_element()
        },
        cx,
    );
    keys(cx, "tab enter enter enter enter");
    seconds(cx, 1.6);
    assert_eq!(lines(cx), "");
    seconds(cx, 0.6);
    assert_eq!(lines(cx), "6 g, 3 d, 6 g");
    seconds(cx, 1.);
    assert_eq!(lines(cx), "0 a");
    let tree = tree(cx);
    assert!(
        tree.contains("=\"Ball 4 landed in slot 1: a\" polite"),
        "{tree}"
    );
    assert!(tree.contains("Button \"Drop ball\" focused"), "{tree}");
}

#[gpui::test]
fn no_more_balls_than_allowed(cx: &mut TestAppContext) {
    let cx = stage(|| board().max_balls(2).into_any_element(), cx);
    keys(cx, "tab enter enter enter enter");
    assert!(tree(cx).contains("Button \"Drop ball\" disabled focused"));
    seconds(cx, 2.);
    assert_eq!(lines(cx).split(", ").count(), 2);
    // Those on their way count too, until their request fails.
    let cx = stage(
        || {
            board()
                .max_balls(1)
                .get_slot(|_, cx| {
                    log(cx, "asked");
                    later(1., failure(), cx)
                })
                .into_any_element()
        },
        cx,
    );
    keys(cx, "tab enter enter");
    assert!(tree(cx).contains("Button \"Drop ball\" disabled focused"));
    seconds(cx, 1.);
    assert!(tree(cx).contains("=\"The ball couldn't drop. Try again.\" polite"));
    keys(cx, "enter");
    assert_eq!(lines(cx), "asked, asked");
}

#[gpui::test]
fn balls_go_with_their_board(cx: &mut TestAppContext) {
    let cx = stage(
        || board().get_slot(|_, cx| never(cx)).into_any_element(),
        cx,
    );
    keys(cx, "tab enter enter");
    seconds(cx, 3.);
    assert_eq!(lines(cx), "");
    change(cx, |log| log.gone = true);
    assert_eq!(lines(cx), "let go, let go");

    thread_local!(static ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(8) });
    let cx = stage(
        || {
            Plinko::new("plinko")
                .rows(ROWS.get())
                .on_land(|slot, _, _, cx| log(cx, slot.to_string()))
                .into_any_element()
        },
        cx,
    );
    keys(cx, "tab enter");
    seconds(cx, 1.);
    ROWS.set(0);
    change(cx, |_| {});
    seconds(cx, 3.);
    assert_eq!(lines(cx), "");
    keys(cx, "enter");
    seconds(cx, 1.);
    assert_eq!(lines(cx).len(), 1);
    let cx = stage(|| Plinko::new("none").slots([1.]).into_any_element(), cx);
    keys(cx, "tab enter");
}

#[test]
fn slots_are_readable_numbers() {
    assert_eq!(
        plinko_slots(12, 1., 100.),
        [100., 50., 20., 10., 5., 2., 1., 2., 5., 10., 20., 50., 100.]
    );
    assert_eq!(plinko_slots(0, 0., 0.), [0.01, 0.01]);
    assert_eq!(PlinkoValue::from(0.5).to_string(), "0.5");
    assert_eq!(PlinkoValue::from(100).to_string(), "100");
}
