//! Price Target Fan.

mod header;
mod model;
mod plot;
mod series;
mod tooltip;

pub use header::PriceTargetFanHeader;
pub use model::{PriceTarget, PriceTargetFanActive};
pub use plot::{PriceTargetFanAxes, PriceTargetFanPlot, PriceTargetFanSvg};
pub use series::{
    PriceTargetFanCursor, PriceTargetFanHistory, PriceTargetFanNow, PriceTargetFanTargets,
};
pub use tooltip::{PriceTargetFanMetric, PriceTargetFanTooltip, PriceTargetFanTooltipData};

use crate::{
    color::cap_lightness,
    format::to_fixed,
    interaction::BoundsTracker,
    prelude::*,
    shared::xy::{context, provide},
};
use gpui::{Entity, FocusHandle};
use jiff::civil::Date;
use model::{Geometry, clean, positive};
use std::rc::Rc;

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceTargetFanLabels {
    /// Names the chart unless it has an [`aria_label`](PriceTargetFan::aria_label). "Price target ·
    /// 12 months" by default.
    pub label: SharedString,
    /// Name of the drawing for screen readers, "{label}: mean {mean}, now {current}" by default.
    /// `{label}` is the name of the whole chart.
    pub chart: SharedString,
    /// A target's name in the header and in its tooltip, "{key} target" by default. `{key}` is
    /// [`PriceTarget::key`].
    pub target: SharedString,
    /// Name of a target for screen readers, "{key} target {price}, {analysts} analysts" by default.
    pub target_button: SharedString,
    /// Name of the price line for screen readers, "Price history" by default.
    pub history: SharedString,
    /// Beside the price in the tooltip of a day or a target, "Price" by default.
    pub price: SharedString,
    /// Beside the number of analysts in the tooltip of a target, "Analysts" by default.
    pub analysts: SharedString,
    /// Beside the percentage in the tooltip of a target, "vs now" by default.
    pub vs_now: SharedString,
    /// Below the chart where the history ends and the targets fan out, "Now" by default.
    pub now: SharedString,
    /// Below the targets, unless there is a [`horizon`](PriceTargetFan::horizon). "Target" by
    /// default.
    pub horizon: SharedString,
}

impl Default for PriceTargetFanLabels {
    fn default() -> Self {
        Self {
            label: "Price target · 12 months".into(),
            chart: "{label}: mean {mean}, now {current}".into(),
            target: "{key} target".into(),
            target_button: "{key} target {price}, {analysts} analysts".into(),
            history: "Price history".into(),
            price: "Price".into(),
            analysts: "Analysts".into(),
            vs_now: "vs now".into(),
            now: "Now".into(),
            horizon: "Target".into(),
        }
    }
}

type OnActiveChange = Rc<dyn Fn(Option<&PriceTargetFanActive>, &mut Window, &mut App)>;

/// The history of a price up to now, and the targets that analysts set, which fan out from there.
///
/// Pointing at the history tells the price of a day. Pointing at a target puts it in the header,
/// which shows the mean otherwise. Tab reaches the history, whose days the arrow keys walk
/// through, and then each target.
///
/// Without children it is a [`PriceTargetFanHeader`] and a [`PriceTargetFanPlot`]. Give it these
/// parts as children to arrange them otherwise, among anything else.
///
/// ```
/// # use beui::price_target_fan::{PriceTarget, PriceTargetFan};
/// # use jiff::civil::date;
/// PriceTargetFan::new(
///     "targets",
///     178.52,
///     [
///         PriceTarget::new("High", 232., 9),
///         PriceTarget::new("Mean", 205., 34),
///         PriceTarget::new("Low", 168., 6),
///     ],
/// )
/// .history([
///     (date(2026, 7, 14), 180.5),
///     (date(2026, 8, 14), 177.3),
///     (date(2026, 9, 14), 178.52),
/// ])
/// .horizon("Sep 2027");
/// ```
#[derive(IntoElement)]
pub struct PriceTargetFan {
    id: ElementId,
    label: Option<SharedString>,
    current: f64,
    targets: [PriceTarget; 3],
    history: Vec<(Date, f64)>,
    start: Option<SharedString>,
    middle: Option<SharedString>,
    horizon: Option<SharedString>,
    active: Option<Option<PriceTargetFanActive>>,
    default_active: Option<PriceTargetFanActive>,
    on_active_change: Option<OnActiveChange>,
    labels: PriceTargetFanLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl PriceTargetFan {
    /// `current` is the price of the last trade. `targets` are the high, the mean and the low one,
    /// in that order. One without a positive price is drawn at the current one.
    pub fn new(id: impl Into<ElementId>, current: f64, targets: [PriceTarget; 3]) -> Self {
        Self {
            id: id.into(),
            label: None,
            current,
            targets,
            history: Vec::new(),
            start: None,
            middle: None,
            horizon: None,
            active: None,
            default_active: None,
            on_active_change: None,
            labels: PriceTargetFanLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Names the chart for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Prices by day, oldest first. A day that doesn't follow the one before it is left out, and
    /// so is one without a positive price.
    pub fn history(mut self, history: impl IntoIterator<Item = (Date, f64)>) -> Self {
        self.history = history.into_iter().collect();
        self
    }

    /// Names the first day below the chart, in place of its month.
    pub fn start(mut self, name: impl Into<SharedString>) -> Self {
        self.start = Some(name.into());
        self
    }

    /// Names the day in the middle of the history, in place of its month.
    pub fn middle(mut self, name: impl Into<SharedString>) -> Self {
        self.middle = Some(name.into());
        self
    }

    /// When the targets are to be reached, such as "Sep 2027": below them and in their tooltips.
    /// Without it, "Target" is below them.
    pub fn horizon(mut self, name: impl Into<SharedString>) -> Self {
        self.horizon = Some(name.into());
        self
    }

    /// The inspected day or target, for controlled use. `None` inspects nothing.
    pub fn active(mut self, active: Option<PriceTargetFanActive>) -> Self {
        self.active = Some(active);
        self
    }

    /// The day or target that is inspected at first.
    pub fn default_active(mut self, active: PriceTargetFanActive) -> Self {
        self.default_active = Some(active);
        self
    }

    /// Called with the day or target that is now inspected, or `None` when the pointer or the focus
    /// leaves.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&PriceTargetFanActive>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// The chart's texts in another language. English by default.
    pub fn labels(mut self, labels: PriceTargetFanLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for PriceTargetFan {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart, which is 520px wide if it has room.
impl Styled for PriceTargetFan {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the keyboard can reach.
#[derive(Clone, Copy, PartialEq)]
enum Stop {
    History,
    Target(usize),
}

struct State {
    active: Option<PriceTargetFanActive>,
    /// The day or target whose tooltip a press outside put away.
    dismissed: Option<PriceTargetFanActive>,
    /// For the history and each target.
    handles: [FocusHandle; 4],
    focused: Option<Stop>,
}

/// What is inspected, by index.
#[derive(Clone, Copy, PartialEq)]
enum Hot {
    Day(usize),
    Target(usize),
}

/// What the parts read.
struct Model {
    label: SharedString,
    current: f64,
    targets: [PriceTarget; 3],
    colors: [Hsla; 3],
    history: Vec<(Date, f64)>,
    start: Option<SharedString>,
    middle: Option<SharedString>,
    horizon: Option<SharedString>,
    geometry: Geometry,
    hot: Option<Hot>,
    /// What `hot` is called outside.
    active: Option<PriceTargetFanActive>,
    state: Entity<State>,
    controlled: bool,
    on_active_change: Option<OnActiveChange>,
    labels: PriceTargetFanLabels,
    /// Where the drawing is, for the tooltip.
    plot: BoundsTracker,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a price target fan go inside a PriceTargetFan")
    }

    fn hot_target(&self) -> Option<usize> {
        match self.hot? {
            Hot::Target(index) => Some(index),
            Hot::Day(_) => None,
        }
    }

    fn hot_day(&self) -> Option<usize> {
        match self.hot? {
            Hot::Day(index) => Some(index),
            Hot::Target(_) => None,
        }
    }

    /// How far a price is from the current one, in percent.
    fn change(&self, price: f64) -> f64 {
        (price - self.current) / self.current * 100.
    }

    fn inspect(&self, hot: Option<Hot>, window: &mut Window, cx: &mut App) {
        let next = hot.and_then(|hot| match hot {
            Hot::Day(index) => {
                let (date, _) = self.history.get(index)?;
                Some(PriceTargetFanActive::History(*date))
            }
            Hot::Target(index) => Some(PriceTargetFanActive::Target(
                self.targets[index].key.clone(),
            )),
        });
        let changed = self.state.update(cx, |state, cx| {
            let before = if self.controlled {
                &self.active
            } else {
                &state.active
            };
            if *before == next {
                return false;
            }
            state.dismissed = None;
            if !self.controlled {
                state.active = next.clone();
            }
            cx.notify();
            true
        });
        if changed && let Some(on_active_change) = &self.on_active_change {
            on_active_change(next.as_ref(), window, cx);
        }
    }
}

/// Cents, and three digits of what costs less than one, for which beUI writes $0.00.
fn decimals(price: f64) -> usize {
    if price >= 0.01 {
        2
    } else {
        (2. - price.log10().floor()).min(18.) as usize
    }
}

fn dollars(price: f64) -> String {
    format!("${}", to_fixed(price, decimals(price)))
}

/// A color for text, dark enough to read on a light page.
fn ink(color: Hsla, cx: &App) -> Hsla {
    if cx.theme().dark {
        color
    } else {
        cap_lightness(color, 0.5)
    }
}

impl RenderOnce for PriceTargetFan {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let history = clean(self.history);
        let mut targets = self.targets;
        let known = [self.current, targets[1].price, 1.];
        let current = known
            .into_iter()
            .find(|price| positive(*price))
            .unwrap_or(1.);
        for target in &mut targets {
            if !positive(target.price) {
                target.price = current;
            }
        }
        let id = self.id.clone();
        let (state, plot) = window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                active: self.default_active,
                dismissed: None,
                handles: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
                focused: None,
            });
            (state, bounds_tracker("plot-bounds", window, cx))
        });
        let find = |active: &PriceTargetFanActive| match active {
            PriceTargetFanActive::History(date) => history
                .iter()
                .position(|(day, _)| day == date)
                .map(Hot::Day),
            PriceTargetFanActive::Target(key) => {
                let target = targets.iter().position(|target| target.key == *key);
                target.map(Hot::Target)
            }
        };
        let active = state.update(cx, |state, _| {
            // What left the data doesn't come back with it.
            state.active = state.active.take().filter(|active| find(active).is_some());
            self.active.clone().unwrap_or_else(|| state.active.clone())
        });
        let model = Rc::new(Model {
            label: self.label.unwrap_or_else(|| self.labels.label.clone()),
            current,
            colors: [
                targets[0].color.unwrap_or(theme.success),
                targets[1].color.unwrap_or(theme.accent),
                targets[2].color.unwrap_or(theme.warning),
            ],
            geometry: Geometry::new(
                &history,
                current,
                targets.each_ref().map(|target| target.price),
            ),
            hot: active.as_ref().and_then(find),
            active,
            targets,
            history,
            start: self.start,
            middle: self.middle,
            horizon: self.horizon,
            state,
            controlled: self.active.is_some(),
            on_active_change: self.on_active_change,
            labels: self.labels,
            plot,
        });
        follow_focus(&model, window, cx);
        let children = if self.children.is_empty() {
            vec![
                PriceTargetFanHeader::new().into_any_element(),
                PriceTargetFanPlot::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let mut root = div().id(id).w(px(520.)).max_w_full().children(children);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

/// Inspects what the keyboard has reached: the last day of the history, or a target.
fn follow_focus(model: &Rc<Model>, window: &mut Window, cx: &mut App) {
    let (moved, now) = model.state.update(cx, |state, _| {
        let handles = state.handles.iter();
        let mut stops = handles
            .enumerate()
            .filter(|(_, handle)| handle.is_focused(window));
        let now = stops.next().map(|(index, _)| match index {
            0 => Stop::History,
            index => Stop::Target(index - 1),
        });
        (std::mem::replace(&mut state.focused, now) != now, now)
    });
    if moved {
        let model = model.clone();
        window.defer(cx, move |window, cx| {
            let hot = now.map(|stop| match stop {
                Stop::History => Hot::Day(model.history.len().saturating_sub(1)),
                Stop::Target(index) => Hot::Target(index),
            });
            model.inspect(hot, window, cx);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};
    use std::cell::RefCell;

    struct Stage(usize, Rc<RefCell<Vec<Option<PriceTargetFanActive>>>>);

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let day = |day| jiff::civil::date(2026, 5, day);
            let (current, history) = match self.0 {
                0 => (f64::NAN, vec![]),
                1 => (5., vec![(day(1), 4.), (day(2), 5.), (day(3), 6.)]),
                _ => (5., vec![(day(3), 6.)]),
            };
            let target = |key: &'static str, price| PriceTarget::new(key, price, 1);
            let targets = [target("High", 9.), target("Mean", 0.), target("Low", -1.)];
            let reported = self.1.clone();
            let chart = PriceTargetFan::new("chart", current, targets)
                .history(history)
                .on_active_change(move |active, _, _| {
                    reported.borrow_mut().push(active.cloned());
                });
            crate::interaction::browser_focus(div().size_full().child(chart), window, cx)
        }
    }

    #[gpui::test]
    fn keys_walk_the_history_and_then_the_targets(cx: &mut TestAppContext) {
        let reported = Rc::new(RefCell::new(Vec::new()));
        let log = reported.clone();
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage(0, log));
        cx.update(|window, _| window.activate_window());
        let mut show = |data: usize, keys: &str| {
            stage.update(cx, |stage, cx| {
                stage.0 = data;
                cx.notify();
            });
            cx.run_until_parked();
            for key in keys.split(' ') {
                cx.simulate_keystrokes(key);
                cx.run_until_parked();
            }
            std::mem::take(&mut *reported.borrow_mut())
        };
        let day = |day| {
            Some(PriceTargetFanActive::History(jiff::civil::date(
                2026, 5, day,
            )))
        };
        let target = |key: &'static str| Some(PriceTargetFanActive::Target(key.into()));
        assert_eq!(show(0, "tab shift-tab"), [target("High"), target("Low")]);
        assert_eq!(
            show(1, "tab left home left escape tab enter enter"),
            [
                day(3),
                day(2),
                day(1),
                None,
                target("High"),
                None,
                target("High")
            ]
        );
        assert_eq!(show(2, "shift-tab"), [day(3)]);
    }

    #[test]
    fn cheap_things_get_the_decimals_they_need() {
        let written = [1_000_000., 178.52, 0.5, 0.01, 0.00000123].map(dollars);
        let expected = ["$1000000.00", "$178.52", "$0.50", "$0.01", "$0.00000123"];
        assert_eq!(written, expected);
    }
}
