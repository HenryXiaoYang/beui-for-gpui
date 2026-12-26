use super::*;
use gpui::{Context, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

struct Stage(Vec<FunnelStage>, FunnelChartDirection);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chart = FunnelChart::new("chart", self.0.clone()).direction(self.1);
        let page = div().size_full().child(div().w(px(200.)).child(chart));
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

#[gpui::test]
fn draws_whatever_it_gets_while_a_tooltip_shows(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let stages = |values: &[f64]| -> Vec<_> {
        let stage = |(index, value): (usize, &f64)| {
            FunnelStage::new(index.to_string(), "A long name ".repeat(index * 5), *value)
        };
        values.iter().enumerate().map(stage).collect()
    };
    let first = stages(&[3., 2., 1.]);
    let (stage, cx) = cx.add_window_view(|_, _| Stage(first, FunnelChartDirection::Vertical));
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    cx.simulate_keystrokes("tab");
    frames(cx, 30);
    for values in [
        &[3., 9., 0.][..],
        &[0., 0., 0.],
        &[],
        &[f64::NAN, -1.],
        &[1.],
        &[1.; 60],
        &[f64::MAX, f64::MAX, 1.],
    ] {
        for direction in [
            FunnelChartDirection::Vertical,
            FunnelChartDirection::Horizontal,
        ] {
            stage.update(cx, |stage, cx| {
                *stage = Stage(stages(values), direction);
                cx.notify();
            });
            frames(cx, 4);
        }
    }
}
