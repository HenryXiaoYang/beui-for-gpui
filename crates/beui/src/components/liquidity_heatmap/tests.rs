use super::{
    grid::{Grid, Layout, heat, step},
    *,
};
use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

fn snapshot(id: usize, levels: &[(f64, f64)], price: Option<f64>) -> LiquiditySnapshot {
    LiquiditySnapshot::new(id.to_string(), format!("#{id}"), levels.iter().copied()).price(price)
}

#[test]
fn snapshots_become_a_grid() {
    let data = Data::new(&[
        snapshot(1, &[(10., 1.), (12., 5.), (10., 2.)], Some(11.)),
        snapshot(1, &[(99., 9.)], None),
        snapshot(2, &[(11., 0.), (0., 4.), (12., -1.), (f64::NAN, 1.)], None),
        snapshot(3, &[(10., f64::MAX), (10., f64::MAX)], Some(9.)),
        snapshot(4, &[], Some(10.)),
    ]);
    assert_eq!(data.prices, [12., 11., 10.]);
    assert_eq!(data.columns.len(), 4);
    assert_eq!(
        data.sizes,
        [
            [Some(5.), None, None, None],
            [None, Some(0.), None, None],
            [Some(3.), None, Some(f64::MAX), None],
        ]
        .concat()
    );
    let traces: Vec<_> = data.columns.iter().map(|column| column.trace).collect();
    assert_eq!(traces, [Some(1.5), None, None, Some(2.5)]);
    assert_eq!(data.find(&data.key([2, 1])), Some([2, 1]));
    assert_eq!(data.find(&("1".into(), 9f64.to_bits())), None);

    let between = Data::new(&[snapshot(1, &[(10., 1.), (12., 1.)], Some(11.5))]);
    assert_eq!(between.columns[0].trace, Some(0.75));
    assert!(Data::new(&[snapshot(1, &[], Some(1.))]).is_empty());

    assert_eq!(step([0, 0], "right", &data), Some([0, 1]));
    assert_eq!(step([1, 2], "end", &data), Some([1, 3]));
    for (cell, key) in [
        ([0, 0], "up"),
        ([0, 0], "left"),
        ([2, 3], "down"),
        ([2, 3], "right"),
    ] {
        assert_eq!(step(cell, key, &data), None);
    }
    assert_eq!(
        [0., 399., 400., 9e9].map(|size| heat(size, 2400.)),
        [0, 0, 1, 5]
    );
    assert_eq!(heat(0., 0.), 0);
}

#[test]
fn points_find_their_cells() {
    let layout = Layout {
        rows: 3,
        columns: 4,
        width: 90.,
    };
    for cell in [[0, 0], [1, 2], [2, 3]] {
        let [x, y] = layout.origin(cell);
        assert_eq!(layout.hit([x + 1., y + 1.]), Some(cell));
        assert_eq!(layout.hit([x - 1., y + 1.]), None);
        assert_eq!(layout.hit([x + 1., y - 1.]), None);
    }
    assert_eq!(layout.hit([500., 10.]), None);
    assert_eq!(layout.within([0., 0., 90., 82.]), [0..3, 0..4]);
    assert_eq!(layout.within([30., 40., 31., 41.]), [1..2, 1..2]);
}

#[test]
fn cells_fade_on_from_where_they_are() {
    let at = |id: usize, size: Option<f64>, price: f64| {
        let mut levels: Vec<_> = size.map(|size| (10., size)).into_iter().collect();
        levels.push((12., 0.));
        snapshot(id, &levels, Some(price))
    };
    let mut grid = Grid::default();
    let take = |grid: &mut Grid, snapshots: &[LiquiditySnapshot], now: f64| {
        grid.update(&Rc::new(Data::new(snapshots)), 6., false, now);
    };
    take(&mut grid, &[at(1, Some(0.), 10.), at(2, Some(5.), 12.)], 1.);
    assert!(!grid.moving(1.));
    let [dark, bright] = [[1, 0], [1, 1]].map(|cell| grid.color(cell, 1.).unwrap());

    // The first snapshot leaves: the second keeps its color in another column.
    take(&mut grid, &[at(2, Some(5.), 12.), at(3, None, 10.)], 2.);
    assert_eq!(grid.color([1, 0], 2.), Some(bright));
    assert_eq!(grid.color([1, 1], 2.), None);
    assert!(!grid.moving(2.));

    take(&mut grid, &[at(2, Some(0.), 10.), at(3, None, 10.)], 3.);
    assert!(grid.moving(3.));
    let halfway = grid.color([1, 0], 3.05).unwrap();
    assert!(halfway != bright && halfway != dark);
    let line = grid.trace_at(3.05)[0].unwrap();
    assert!((0.5..1.5).contains(&line) && line > 0.5);
    // Turned back, it goes on from there.
    take(&mut grid, &[at(2, Some(5.), 12.), at(3, None, 10.)], 3.05);
    let color = grid.color([1, 0], 3.05).unwrap();
    assert!((color.l - halfway.l).abs() < 1e-3);
    assert!((grid.trace_at(3.05)[0].unwrap() - line).abs() < 1e-3);
    assert_eq!(grid.color([1, 0], 4.), Some(bright));
    assert!(!grid.moving(4.));
}

struct Stage(Rc<[LiquiditySnapshot]>);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chart =
            LiquidityHeatmap::new("chart", self.0.clone()).child(LiquidityHeatmapPlot::new());
        let page = div().size_full().child(div().w(px(600.)).child(chart));
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

/// Ten snapshots from `first` on, with five prices.
fn history(first: usize) -> Rc<[LiquiditySnapshot]> {
    let levels = |id: usize| (0..5).map(move |row| (10. + row as f64, (id * row) as f64));
    (first..first + 10)
        .map(|id| snapshot(id, &levels(id).collect::<Vec<_>>(), Some(12.)))
        .collect()
}

fn set(stage: &Entity<Stage>, snapshots: Rc<[LiquiditySnapshot]>, cx: &mut VisualTestContext) {
    stage.update(cx, |stage, cx| {
        stage.0 = snapshots;
        cx.notify();
    });
    frames(cx, 2);
}

/// The snapshot and the price that the tooltip is about.
fn active(cx: &mut VisualTestContext) -> Option<&'static str> {
    let cells = (1..=13).flat_map(|id| (5..15).map(move |price| format!("{id} at {price}")));
    cells
        .map(|cell| &*cell.leak())
        .find(|cell| cx.debug_bounds(cell).is_some())
}

#[gpui::test]
fn keys_and_data_move_the_tooltip(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (stage, cx) = cx.add_window_view(|_, _| Stage(history(1)));
    cx.simulate_resize(size(px(640.), px(400.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);

    assert_eq!(active(cx), None);
    for (key, expected) in [
        ("tab", Some("1 at 14")),
        ("left", Some("1 at 14")),
        ("right", Some("2 at 14")),
        ("down", Some("2 at 13")),
        ("end", Some("10 at 13")),
        ("escape", None),
        ("home", Some("1 at 13")),
    ] {
        cx.simulate_keystrokes(key);
        frames(cx, 2);
        assert_eq!(active(cx), expected, "after {key}");
    }

    // The snapshot with the cursor scrolls out.
    set(&stage, history(2), cx);
    assert_eq!(active(cx), None);
    cx.simulate_keystrokes("right");
    frames(cx, 2);
    assert_eq!(active(cx), Some("3 at 14"));

    // Columns are 52.8px wide here. New data slides another snapshot under the pointer.
    let hover = |x: f32, y: f32, cx: &mut VisualTestContext| {
        cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
        frames(cx, 2);
    };
    hover(60., 10., cx);
    assert_eq!(active(cx), Some("3 at 14"));
    set(&stage, history(3), cx);
    assert_eq!(active(cx), Some("4 at 14"));
    hover(60., 390., cx);
    assert_eq!(active(cx), None);

    cx.simulate_click(point(px(20.), px(40.)), Modifiers::default());
    frames(cx, 2);
    assert_eq!(active(cx), Some("3 at 13"));
    for snapshots in [Rc::from([]), Rc::from([snapshot(1, &[(5., 1.)], None)])] {
        set(&stage, snapshots, cx);
        assert_eq!(active(cx), None);
    }
}

#[gpui::test]
fn the_keyboard_scrolls_to_hidden_cells(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let all: Vec<_> = (1..=100)
        .map(|id| snapshot(id, &[(10., 1.)], None))
        .collect();
    let (_, cx) = cx.add_window_view(|_, _| Stage(all.into()));
    cx.simulate_resize(size(px(640.), px(400.)));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    // The tooltip is over its cell, and not at the edge of the window.
    for (keys, cell, at) in [("tab end", "100 at 10", 514.), ("home", "1 at 10", 40.)] {
        cx.simulate_keystrokes(keys);
        frames(cx, 4);
        let x = f32::from(cx.debug_bounds(cell).expect(cell).center().x);
        assert!((x - at).abs() < 30., "{cell}: {x}");
    }
}
