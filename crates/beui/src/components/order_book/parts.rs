use super::{BookSide, DepthSummary, Model};
use crate::{
    aria::spoken,
    format::to_fixed,
    motion::SPRING_PANEL,
    palette,
    prelude::*,
    shared::xy::fill,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{Role, accesskit::Live, relative};

/// [`SPRING_PANEL`] as `motion` plays it for CSS strings such as `"scaleX(..)"`.
pub(super) const SPRING: Transition = SPRING_PANEL.from_rest();

/// The orders' colors, as text.
pub(super) fn ink(side: BookSide, cx: &App) -> Hsla {
    match (side, cx.theme().dark) {
        (BookSide::Ask, false) => palette::ROSE_600.into(),
        (BookSide::Ask, true) => palette::ROSE_400.into(),
        (BookSide::Bid, false) => palette::EMERALD_700.into(),
        (BookSide::Bid, true) => palette::EMERALD_400.into(),
    }
}

/// `text-[11px]` in the book, which has lines a third higher than its text. GPUI makes room for 15
/// pixels.
fn small<T: Styled>(element: T) -> T {
    element.type_px(11., 44. / 3.).mb(px(-1. / 3.))
}

macro_rules! part {
    ($(#[$doc:meta])* $name:ident $(, $field:ident: $type:ty)*) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            $($field: $type,)*
            style: StyleRefinement,
        }

        impl $name {
            /// Reads the book from the [`OrderBook`](super::OrderBook) around it, and panics
            /// without one.
            #[expect(
                clippy::new_without_default,
                reason = "every component starts with `new`"
            )]
            pub fn new() -> Self {
                Self {
                    $($field: None,)*
                    style: StyleRefinement::default(),
                }
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }
    };
}

part! {
    /// Names the columns. Goes inside an [`OrderBook`](super::OrderBook).
    OrderBookHeader
}

impl RenderOnce for OrderBookHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let labels = &model.labels;
        let named = |name: &SharedString, symbol: &SharedString| {
            if symbol.is_empty() {
                name.to_string()
            } else {
                format!("{name} ({symbol})")
            }
        };
        let columns = [
            named(&labels.price, &model.quote_symbol),
            named(&labels.size, &model.base_symbol),
            labels.total.to_string(),
        ];
        let mut root = small(div())
            .flex()
            .py_3()
            .text_color(cx.theme().muted_foreground)
            .children(columns.into_iter().enumerate().map(|(index, name)| {
                let title = text(name.to_uppercase()).tracking(0.05).tabular();
                div()
                    .w(relative(1. / 3.))
                    .px_4()
                    .when(index > 0, |this| this.text_right())
                    .child(spoken(div().id(index), name).child(title))
            }));
        root.style().refine(&self.style);
        root
    }
}

part! {
    /// The last price, or the middle of the book, and the distance between the best prices. Goes
    /// inside an [`OrderBook`](super::OrderBook).
    OrderBookSpread
}

impl RenderOnce for OrderBookSpread {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let labels = &model.labels;
        let midpoint = model.book.midpoint();
        let price = match model.last_price.or(midpoint) {
            Some(price) => (model.format_price)(price),
            None => "–".into(),
        };
        let spread = match model.book.spread().zip(midpoint) {
            None => labels.spread_unavailable.clone(),
            Some((spread, _)) if spread < 0. => labels.crossed_book.clone(),
            Some((spread, midpoint)) => fill(
                &labels.spread,
                &[
                    ("spread", &(model.format_price)(spread)),
                    ("percent", &to_fixed(spread / midpoint * 100., 3)),
                ],
            ),
        };
        let mut root = div()
            .my_1()
            .flex()
            .flex_wrap()
            .items_end()
            .justify_between()
            .gap_x_4()
            .gap_y_1()
            .border_y_1()
            .border_color(theme.border)
            .bg(theme.muted.opacity(0.4))
            .px_4()
            .py_3()
            .child(
                div()
                    .id("reference-price")
                    .role(Role::Label)
                    .aria_value(format!("{} {price}", labels.reference_price))
                    .type_base()
                    .medium()
                    .child(text(price).tracking(-0.025).tabular()),
            )
            .child(
                // On the baseline of the price.
                small(div())
                    .relative()
                    .top(px(-3.))
                    .text_color(theme.muted_foreground)
                    .child(text(spread).id("spread").tabular()),
            );
        root.style().refine(&self.style);
        root
    }
}

part! {
    /// How the shown sizes divide into bids and asks, which says nothing about the rest of the
    /// exchange's book. Goes inside an [`OrderBook`](super::OrderBook).
    OrderBookBalance
}

impl RenderOnce for OrderBookBalance {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let labels = &model.labels;
        let balance = model.book.balance();
        let share = |id: &'static str, name: &SharedString, share: Option<f64>| match share {
            Some(share) => {
                let share = format!("{name} {}%", to_fixed(share * 100., 1));
                text(share).id(id).tabular()
            }
            None => text(format!("{name} –")).id(id),
        };
        let spring = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING
        };
        let ratio = balance.unwrap_or(0.5) as f32;
        let ratio = animated("balance", ratio, spring, window, cx);
        let bar = drawing(move |bounds, window, _| {
            let at = Placement::at(bounds.origin, 1.);
            let width = f32::from(bounds.size.width);
            let whole = share_of_bar(width, width);
            whole.fill(at, alpha(palette::ROSE_500, 0.25), window);
            let bids = share_of_bar(width, width * ratio);
            bids.fill(at, alpha(palette::EMERALD_500, 0.6), window);
        });
        let mut root = div()
            .flex()
            .flex_col()
            .gap_2()
            .border_t_1()
            .border_color(theme.border)
            .px_4()
            .py_3()
            .child(
                small(div())
                    .flex()
                    .justify_between()
                    .child(div().text_color(ink(BookSide::Bid, cx)).child(share(
                        "bids",
                        &labels.bids,
                        balance,
                    )))
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child(text(labels.visible_depth.clone()).id("depth")),
                    )
                    .child(div().text_color(ink(BookSide::Ask, cx)).child(share(
                        "asks",
                        &labels.asks,
                        balance.map(|share| 1. - share),
                    ))),
            )
            .child(bar.w_full().h(px(BAR)));
        root.style().refine(&self.style);
        root
    }
}

const BAR: f32 = 4.;

/// The first `filled` pixels of a bar with round ends.
fn share_of_bar(width: f32, filled: f32) -> SvgPath {
    let round = BAR / 2.;
    let left = round.min(filled);
    let right = (round - (width - filled)).max(0.);
    SvgPath::builder()
        .move_to(left, 0.)
        .line_to(filled - right, 0.)
        .arc_to(right, right, false, true, [filled, right])
        .line_to(filled, BAR - right)
        .arc_to(right, right, false, true, [filled - right, BAR])
        .line_to(left, BAR)
        .arc_to(left, round, false, true, [0., round])
        .arc_to(left, round, false, true, [left, 0.])
        .close()
        .build()
}

type Readout = Box<dyn FnOnce(&DepthSummary) -> AnyElement>;

part! {
    /// What an order would cost that fills every level up to the one under the pointer or with the
    /// focus. Goes inside an [`OrderBook`](super::OrderBook).
    OrderBookDepthSummary,
    placeholder: Option<AnyElement>,
    readout: Option<Readout>
}

impl OrderBookDepthSummary {
    /// Shown while no level is inspected, instead of a hint.
    pub fn placeholder(mut self, placeholder: impl IntoElement) -> Self {
        self.placeholder = Some(placeholder.into_any_element());
        self
    }

    /// Shown for the inspected levels, instead of their average price, size and cost.
    pub fn readout<E: IntoElement>(
        mut self,
        readout: impl FnOnce(&DepthSummary) -> E + 'static,
    ) -> Self {
        self.readout = Some(Box::new(|summary| readout(summary).into_any_element()));
        self
    }
}

impl RenderOnce for OrderBookDepthSummary {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let mut root = div()
            .id("depth-summary")
            .flex()
            .min_h_10()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_x_4()
            .gap_y_1()
            .border_t_1()
            .border_color(theme.border)
            .px_4()
            .py_2()
            .text_color(theme.muted_foreground);
        root = match (model.summary(), self.placeholder, self.readout) {
            (None, placeholder, _) => {
                let hint = model.labels.depth_placeholder.clone();
                let hint = || text(hint).tabular().id("hint").into_any_element();
                root.child(
                    div()
                        .font_family(crate::font::SANS)
                        .child(placeholder.unwrap_or_else(hint)),
                )
            }
            (Some(summary), _, Some(readout)) => root
                .role(Role::Group)
                .aria(|node| node.set_live(Live::Polite))
                .child(readout(&summary)),
            (Some(summary), _, None) => {
                let with = |value: SharedString, symbol: &SharedString| {
                    if symbol.is_empty() {
                        value.to_string()
                    } else {
                        format!("{value} {symbol}")
                    }
                };
                let average = (model.format_price)(summary.average_price);
                let size = with((model.format_size)(summary.size), &model.base_symbol);
                let quote = with((model.format_price)(summary.quote), &model.quote_symbol);
                let name = &model.labels.average;
                let spoken = format!("{name} {average}, {size} · {quote}");
                let average = [
                    span(format!("{name} ")),
                    span(average).color(theme.foreground),
                ];
                let depth = [
                    span(size).color(theme.foreground),
                    span(format!(" · {quote}")),
                ];
                root.announce(spoken, Live::Polite)
                    .child(rich_text(average).tabular())
                    .child(rich_text(depth).tabular())
            }
        };
        root.style().refine(&self.style);
        root
    }
}
