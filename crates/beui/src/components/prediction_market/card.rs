use super::plain_button;
use crate::{
    action_swap::ActionSwapText,
    format::to_fixed,
    palette,
    prelude::*,
    text::tracking,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPathBuilder, drawing},
};
use beui_enhance::Transform;
use gpui::{FontWeight, Role, linear_color_stop, linear_gradient};
use std::rc::Rc;

/// The card's texts, for translation. The parts in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct PredictionMarketCardLabels {
    /// The tooltip that explains the multiple beside an outcome.
    pub payout_hint: SharedString,
    /// Names the multiple beside an outcome for assistive technology. "Potential payout for
    /// {outcome}" by default.
    pub payout_for: SharedString,
    /// The line under the outcomes with what has been traded. "{volume} vol." by default.
    pub volume: SharedString,
    /// Names the bookmark button for assistive technology. "Bookmark {title}" by default.
    pub bookmark: SharedString,
    /// Names the button of an outcome for assistive technology. "Trade {outcome} at {percent}%" by
    /// default.
    pub trade: SharedString,
    /// On the button of an outcome at rest. "{percent}%" by default.
    pub percent: SharedString,
    /// On a [`MarketSide::Yes`] button in place of the percentage, under the pointer or with
    /// keyboard focus. "Yes" by default.
    pub yes: SharedString,
    /// On a [`MarketSide::No`] button in place of the percentage, under the pointer or with
    /// keyboard focus. "No" by default.
    pub no: SharedString,
}

impl Default for PredictionMarketCardLabels {
    fn default() -> Self {
        Self {
            payout_hint: "Potential payout per $1 if this outcome wins, including your stake. \
                Before fees; based on the displayed price."
                .into(),
            payout_for: "Potential payout for {outcome}".into(),
            volume: "{volume} vol.".into(),
            bookmark: "Bookmark {title}".into(),
            trade: "Trade {outcome} at {percent}%".into(),
            percent: "{percent}%".into(),
            yes: "Yes".into(),
            no: "No".into(),
        }
    }
}

/// An outcome on a [`PredictionMarketCard`].
pub struct MarketOutcome {
    id: SharedString,
    label: SharedString,
    probability: f64,
    icon: Option<AnyElement>,
    color: Option<Hsla>,
}

impl MarketOutcome {
    /// `probability` is from 0 to 1. The card shows it and the payout that follows from it.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        probability: f64,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            probability: if probability.is_finite() {
                probability.clamp(0., 1.)
            } else {
                0.
            },
            icon: None,
            color: None,
        }
    }

    /// A picture or icon that goes into a round frame of 32 pixels before the label. A picture
    /// from the web, such as `gpui::img(url)`, needs an HTTP client in the app.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// The color of the line that shows the probability, such as a team's. Green by default.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// What the button of an outcome says, which only depends on its place in the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarketSide {
    /// The first outcome, the third and so on, with a green button.
    Yes,
    /// The second outcome, the fourth and so on, with a red button.
    No,
}

/// The outcome that was picked on a [`PredictionMarketCard`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PredictionMarketSelection {
    /// The id of the [`MarketOutcome`] whose button was pressed.
    pub outcome: SharedString,
    /// What that button says. It follows from the outcome's place in the card, not from its label.
    pub side: MarketSide,
}

type OnOutcome = Rc<dyn Fn(&PredictionMarketSelection, &mut Window, &mut App)>;
type OnBookmark = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A market in a list: its question, its outcomes with a button each, and a bookmark. It fills the
/// height of its container.
///
/// ```
/// # use beui::{prelude::*, prediction_market::{MarketOutcome, PredictionMarketCard}};
/// PredictionMarketCard::new("game", "Boston Celtics vs. Los Angeles Lakers")
///     .category("Basketball")
///     .status("Sunday · 7:30 PM")
///     .volume("$2.4M")
///     .volume_history([12., 18., 15., 26., 20., 32., 29., 38.])
///     .outcome(MarketOutcome::new("celtics", "Celtics", 0.51).color(rgb(0x34d399)))
///     .outcome(MarketOutcome::new("lakers", "Lakers", 0.49).color(rgb(0xfbbf24)))
///     .on_outcome_click(|picked, _, _| println!("{picked:?}"));
/// ```
#[derive(IntoElement)]
pub struct PredictionMarketCard {
    id: ElementId,
    title: SharedString,
    icon: Option<AnyElement>,
    category: Option<SharedString>,
    volume: SharedString,
    volume_history: Vec<f64>,
    status: Option<SharedString>,
    live: bool,
    outcomes: Vec<MarketOutcome>,
    on_outcome_click: Option<OnOutcome>,
    bookmarked: Option<bool>,
    default_bookmarked: bool,
    on_bookmark_change: Option<OnBookmark>,
    labels: PredictionMarketCardLabels,
    style: StyleRefinement,
}

impl PredictionMarketCard {
    /// `title` is the market's question.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
            category: None,
            volume: SharedString::default(),
            volume_history: Vec::new(),
            status: None,
            live: false,
            outcomes: Vec::new(),
            on_outcome_click: None,
            bookmarked: None,
            default_bookmarked: false,
            on_bookmark_change: None,
            labels: PredictionMarketCardLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// A picture or icon that goes into a round frame of 48 pixels beside the title. A picture
    /// from the web, such as `gpui::img(url)`, needs an HTTP client in the app.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Goes under the title, after the status.
    pub fn category(mut self, category: impl Into<SharedString>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// What has been traded, already formatted, such as "$2.4M".
    pub fn volume(mut self, volume: impl Into<SharedString>) -> Self {
        self.volume = volume.into();
        self
    }

    /// The volume over time, oldest first, for a small chart. It takes two samples or more.
    pub fn volume_history(mut self, samples: impl IntoIterator<Item = f64>) -> Self {
        self.volume_history = samples.into_iter().collect();
        self
    }

    /// When it takes place, or how far it is.
    pub fn status(mut self, status: impl Into<SharedString>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Shows the status in red with a dot, for a game being played.
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// Adds an outcome below the others. Its button says yes or no in turn: see [`MarketSide`].
    pub fn outcome(mut self, outcome: MarketOutcome) -> Self {
        self.outcomes.push(outcome);
        self
    }

    /// Adds many outcomes, each as [`outcome`](Self::outcome) does.
    pub fn outcomes(mut self, outcomes: impl IntoIterator<Item = MarketOutcome>) -> Self {
        self.outcomes.extend(outcomes);
        self
    }

    /// Called when the button of an outcome is pressed. The card doesn't remember which.
    pub fn on_outcome_click(
        mut self,
        handler: impl Fn(&PredictionMarketSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_outcome_click = Some(Rc::new(handler));
        self
    }

    /// Whether it is bookmarked, for keeping that yourself. Pair it with
    /// [`on_bookmark_change`](Self::on_bookmark_change).
    pub fn bookmarked(mut self, bookmarked: bool) -> Self {
        self.bookmarked = Some(bookmarked);
        self
    }

    /// Whether it is bookmarked at first.
    pub fn default_bookmarked(mut self, bookmarked: bool) -> Self {
        self.default_bookmarked = bookmarked;
        self
    }

    /// Called with the new state when the bookmark is pressed.
    pub fn on_bookmark_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_bookmark_change = Some(Rc::new(handler));
        self
    }

    /// Replaces the English texts, on screen and for assistive technology.
    pub fn labels(mut self, labels: PredictionMarketCardLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the card.
impl Styled for PredictionMarketCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// CSS `focus-visible:outline-2 outline-ring`.
fn outline(radius: f32, offset: f32, cx: &App) -> impl IntoElement + use<> {
    div()
        .absolute()
        .inset(px(-offset - 2.))
        .rounded(px(radius + offset + 2.))
        .border_2()
        .border_color(cx.theme().ring)
}

/// `icon` in a circle, inside a `border`.
fn framed(icon: AnyElement, size: f32, border: f32) -> gpui::Div {
    let circle = div().size_full().flex().items_center().justify_center();
    let radius = size / 2. - border;
    div()
        .flex_none()
        .size(px(size))
        .rounded_full()
        .border(px(border))
        .child(effect(circle.child(icon)).rounded(px(radius)).clip())
}

/// The chart's line in its 48 by 22 box.
fn chart(samples: &[f64]) -> Option<Vec<[f32; 2]>> {
    let samples: Vec<f64> = samples.iter().copied().filter(|s| s.is_finite()).collect();
    if samples.len() < 2 {
        return None;
    }
    let low = samples.iter().copied().fold(f64::INFINITY, f64::min);
    let range = samples.iter().copied().fold(f64::NEG_INFINITY, f64::max) - low;
    let last = (samples.len() - 1) as f64;
    let points = samples.iter().enumerate().map(|(at, sample)| {
        let high = if range == 0. {
            0.5
        } else {
            (sample - low) / range
        };
        [
            (2. + at as f64 / last * 44.) as f32,
            (18. - high * 14.) as f32,
        ]
    });
    Some(points.collect())
}

fn sparkline(points: Vec<[f32; 2]>, cx: &App) -> gpui::Div {
    let color = if cx.theme().dark {
        palette::EMERALD_400
    } else {
        palette::EMERALD_500
    };
    let draw = drawing(move |bounds, window, _| {
        let at = Placement::fit(bounds, 48., 22.);
        let along = |path: SvgPathBuilder| {
            let line = |path: SvgPathBuilder, [x, y]: &[f32; 2]| path.line_to(*x, *y);
            points[1..].iter().fold(path, line)
        };
        let [x, y] = points[0];
        let area = along(SvgPathBuilder::default().move_to(2., 22.).line_to(x, y));
        let fade = linear_gradient(
            180.,
            linear_color_stop(alpha(color, 0.22), 0.),
            linear_color_stop(alpha(color, 0.), 1.),
        );
        area.line_to(46., 22.)
            .close()
            .build()
            .fill(at, fade, window);
        let line = along(SvgPathBuilder::default().move_to(x, y)).build();
        line.stroke(Stroke::round(1.75), at, color, window);
    });
    div().flex_none().h_5().w_12().child(draw.size_full())
}

impl RenderOnce for PredictionMarketCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let labels = self.labels;
        let status_color = if self.live {
            palette::ROSE_500.into()
        } else {
            theme.muted_foreground
        };
        let dot = |color: Hsla| div().size_1p5().rounded_full().bg(color);
        let separated = self.status.is_some() && self.category.is_some();
        let facts = div()
            .mt_1()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1p5()
            .type_xs()
            .text_color(theme.muted_foreground)
            .children(self.status.map(|status| {
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_color(status_color)
                    .when(self.live, |this| this.child(dot(status_color)))
                    .child(text(status).id("status"))
            }))
            .when(separated, |this| this.child(text("·")))
            .children(self.category.map(|category| text(category).id("category")));
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .px_4()
            .py_3()
            .children(self.icon.map(|icon| {
                framed(icon, 48., 1.)
                    .border_color(theme.border)
                    .bg(theme.background)
                    .text_color(theme.foreground)
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .font_family(crate::font::DISPLAY)
                            .type_px(16., 22.)
                            .medium()
                            .child(
                                text(self.title.clone())
                                    .tracking(tracking::TIGHT)
                                    .break_words(),
                            ),
                    )
                    .child(facts),
            );

        let mut root = div()
            .id(self.id.clone())
            .role(Role::Article)
            .aria_label(self.title.clone())
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .rounded(px(24.))
            .bg(theme.card)
            .text_color(theme.foreground);
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let outcomes = self.outcomes.into_iter().enumerate().map(|(at, outcome)| {
                let side = if at % 2 == 0 {
                    MarketSide::Yes
                } else {
                    MarketSide::No
                };
                let on_click = self.on_outcome_click.clone();
                window.with_id(outcome.id.clone(), |window| {
                    row(outcome, side, on_click, &labels, window, cx)
                })
            });
            let outcomes: Vec<_> = outcomes.collect();

            let own = window.use_keyed_state("bookmarked", cx, |_, _| self.default_bookmarked);
            let saved = self.bookmarked.unwrap_or(*own.read(cx));
            let own = self.bookmarked.is_none().then_some(own);
            let on_change = self.on_bookmark_change;
            let label = labels.bookmark.replace("{title}", &self.title);
            let bookmark =
                bookmark(saved, label.into(), window, cx).on_click(move |_, window, cx| {
                    if let Some(own) = &own {
                        own.update(cx, |own, cx| {
                            *own = !saved;
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(!saved, window, cx);
                    }
                });
            let footer = div()
                .mt_2()
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .type_xs()
                .text_color(theme.muted_foreground)
                .children(chart(&self.volume_history).map(|points| sparkline(points, cx)))
                .child(
                    div()
                        .flex_none()
                        .child(text(labels.volume.replace("{volume}", &self.volume)).id("volume")),
                )
                .child(div().ml_auto().flex_none().child(bookmark));
            root.child(header).child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .mx_2()
                    .mb_2()
                    .rounded(px(16.))
                    .bg(theme.background)
                    .px_4()
                    .py_3()
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .justify_center()
                            .gap_3()
                            .children(outcomes),
                    )
                    .child(footer),
            )
        })
    }
}

fn row(
    outcome: MarketOutcome,
    side: MarketSide,
    on_click: Option<OnOutcome>,
    labels: &PredictionMarketCardLabels,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let MarketOutcome {
        id,
        label,
        probability,
        icon,
        color,
    } = outcome;
    let line = color.unwrap_or(if theme.dark {
        alpha(palette::EMERALD_400, 0.4)
    } else {
        alpha(palette::EMERALD_300, 0.7)
    });
    let grow = if reduce {
        Transition::NONE
    } else {
        Transition::tween(0.25, Ease::OUT)
    };
    let filled = animated("probability", probability as f32, grow, window, cx);

    let multiple = if probability > 0. {
        format!("{}×", to_fixed(1. / probability, 1))
    } else {
        "–".into()
    };
    let payout_for = labels.payout_for.replace("{outcome}", &label);
    let (payout, ringed) = plain_button("payout", payout_for, false, window, cx);
    let payout = payout
        .px_2()
        .py_2()
        .type_sm()
        .text_color(theme.muted_foreground)
        .child(text(multiple).tabular().nowrap())
        .when(ringed, |this| this.child(outline(18., 0., cx)));
    let hint = Tooltip::new("payout-hint").w(px(176.)).content(
        div()
            .line_height(gpui::relative(1.625))
            .text_center()
            .child(text(labels.payout_hint.clone())),
    );

    let percent = (probability * 100.).round().to_string();
    let trade = labels
        .trade
        .replace("{outcome}", &label)
        .replace("{percent}", &percent);
    let picked = PredictionMarketSelection {
        outcome: id.clone(),
        side,
    };
    let odds = odds_button(side, percent, trade.into(), labels, window, cx).on_click(
        move |_, window, cx| {
            if let Some(on_click) = &on_click {
                on_click(&picked, window, cx);
            }
        },
    );
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .min_h_10()
                .items_center()
                .gap_2()
                .children(icon.map(|icon| framed(icon, 32., 0.).bg(theme.muted)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .type_sm()
                        .medium()
                        .child(text(label).id("label").break_words()),
                )
                .child(div().flex_none().mx(px(-8.)).child(hint.child(payout)))
                .child(odds),
        )
        .child(
            div().h_0p5().w_24().child(
                div()
                    .h_full()
                    .w(gpui::relative(filled))
                    .rounded(px(1.))
                    .bg(line),
            ),
        )
}

fn odds_button(
    side: MarketSide,
    percent: String,
    label: SharedString,
    labels: &PredictionMarketCardLabels,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let dark = cx.theme().dark;
    let (button, ringed) = plain_button("odds", label, false, window, cx);
    let pointer = pointer("odds-pointer", window, cx);
    let (hue, shade) = match side {
        MarketSide::Yes if dark => (palette::EMERALD_500, palette::EMERALD_400),
        MarketSide::Yes => (palette::EMERALD_500, palette::EMERALD_700),
        MarketSide::No if dark => (palette::ROSE_500, palette::ROSE_400),
        MarketSide::No => (palette::ROSE_500, palette::ROSE_700),
    };
    let tint = alpha(hue, if pointer.hovered { 0.15 } else { 0.1 });
    let tint = animated("odds-tint", tint, Transition::CSS, window, cx);
    let pressed = pointer.pressed && !motion::reduced_motion(cx);
    let scale = if pressed { 0.96 } else { 1. };
    let scale = animated("odds-press", scale, motion::SPRING_PRESS, window, cx);
    let (key, content) = if pointer.hovered || ringed {
        let answer = match side {
            MarketSide::Yes => &labels.yes,
            MarketSide::No => &labels.no,
        };
        ("action".into(), answer.clone())
    } else {
        let content = labels.percent.replace("{percent}", &percent);
        (SharedString::from(percent), content.into())
    };
    let face = div()
        .relative()
        .flex()
        .flex_none()
        .min_h_10()
        .min_w_16()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(alpha(hue, 0.25))
        .bg(tint)
        .px_3()
        .type_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(shade)
        .child(box_shadow(px(20.), [shadow(0., 3., 0., 0., alpha(hue, 0.2))]).border(1.))
        .child(ActionSwapText::new("odds-text", key, content).roll())
        .when(ringed, |this| this.child(outline(19., 3., cx)));
    pointer
        .track(button)
        .child(effect(face).transform(Transform::new().scale(scale)))
}

fn bookmark(
    saved: bool,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let (button, ringed) = plain_button("bookmark", label, false, window, cx);
    let pointer = pointer("bookmark-pointer", window, cx);
    let background = if pointer.hovered {
        theme.muted
    } else {
        alpha(theme.muted, 0.)
    };
    let background = animated(
        "bookmark-background",
        background,
        Transition::CSS,
        window,
        cx,
    );
    let color = if saved {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let color = animated("bookmark-color", color, Transition::CSS, window, cx);
    let scale = if pointer.pressed && !reduce { 0.85 } else { 1. };
    let scale = animated("bookmark-press", scale, motion::SPRING_PRESS, window, cx);
    let pops = saved && !reduce;
    let run_for = if pops { 0.22 } else { 0. };
    let passed = motion::elapsed("bookmark-pop", saved, Some(run_for), window, cx);
    let pop = if pops {
        motion::keyframes(&[1., 1.2, 1.], &[], Ease::OUT, (passed / 0.22).min(1.))
    } else {
        1.
    };
    let icon = lucide::BOOKMARK
        .size_4()
        .when(saved, |this| this.filled(color));
    let face = div()
        .relative()
        .flex()
        .size_9()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(background)
        .text_color(color)
        .child(effect(icon).transform(Transform::new().scale(pop)))
        .when(ringed, |this| this.child(outline(18., 0., cx)));
    pointer
        .track(button)
        .aria_toggled(if saved {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .child(effect(face).transform(Transform::new().scale(scale)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charts_fill_their_box() {
        assert_eq!(
            chart(&[10., 30., 20.]),
            Some(vec![[2., 18.], [24., 4.], [46., 11.]])
        );
        // A flat one lies in the middle.
        assert_eq!(chart(&[5., 5.]), Some(vec![[2., 11.], [46., 11.]]));
        assert_eq!(chart(&[5., f64::NAN, f64::INFINITY]), None);
        assert_eq!(chart(&[]), None);
    }

    #[test]
    fn probabilities_stay_in_range() {
        let of = |probability| MarketOutcome::new("a", "A", probability).probability;
        assert_eq!([of(-1.), of(0.3), of(7.), of(f64::NAN)], [0., 0.3, 1., 0.]);
    }
}
