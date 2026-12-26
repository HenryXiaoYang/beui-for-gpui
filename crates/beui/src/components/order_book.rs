//! Order Book.

mod model;
mod parts;
mod side;
#[cfg(test)]
mod tests;

pub use model::{DepthLevel, DepthSummary};
pub use parts::{OrderBookBalance, OrderBookDepthSummary, OrderBookHeader, OrderBookSpread};
pub use side::OrderBookSide;

use crate::{
    format::NumberFormat,
    prelude::*,
    shared::xy::{Format, context, provide},
};
use gpui::{Entity, Role};
use model::Book;
use std::rc::Rc;

/// Which orders of a book are meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BookSide {
    /// Orders to buy.
    Bid,
    /// Orders to sell.
    Ask,
}

/// Orders resting at one price. A pair of price and size converts into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrderBookLevel {
    /// In the quote asset, such as dollars. A level whose price isn't above zero is left out.
    pub price: f64,
    /// In the base asset, which is what is traded. A level whose size isn't above zero is left out.
    pub size: f64,
}

impl From<(f64, f64)> for OrderBookLevel {
    fn from((price, size): (f64, f64)) -> Self {
        Self { price, size }
    }
}

/// A level by its side and price, so that it stays the same one as the book changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveLevel {
    /// Whether it is one of the bids or of the asks.
    pub side: BookSide,
    /// The price of the level in the quote asset, exactly as in the book.
    pub price: f64,
}

impl ActiveLevel {
    /// `price` has to be exactly that of a level in the book, or it stands for none.
    pub const fn new(side: BookSide, price: f64) -> Self {
        Self { side, price }
    }
}

/// The book's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct OrderBookLabels {
    /// Names the book for screen readers unless it has an [`aria_label`](OrderBook::aria_label).
    /// "Order book" by default.
    pub label: SharedString,
    /// Heading of the prices, shown in capitals with the quote symbol after it. "Price" by default.
    pub price: SharedString,
    /// Heading of the sizes, shown in capitals with the base symbol after it. "Size" by default.
    pub size: SharedString,
    /// Heading of the sizes added up from the best price on, shown in capitals. "Total" by default.
    pub total: SharedString,
    /// Heading of the added up sizes in the tables that only screen readers get. "Cumulative total"
    /// by default.
    pub cumulative_total: SharedString,
    /// Name of the asks for screen readers. "Asks · sell orders" by default.
    pub asks_table: SharedString,
    /// Name of the bids for screen readers. "Bids · buy orders" by default.
    pub bids_table: SharedString,
    /// Shown in place of the asks when there are none. "No asks" by default.
    pub no_asks: SharedString,
    /// Shown in place of the bids when there are none. "No bids" by default.
    pub no_bids: SharedString,
    /// What screen readers say before the price between the sides. "Reference price:" by default.
    pub reference_price: SharedString,
    /// Shown in place of the spread while a side is empty. "Spread unavailable" by default.
    pub spread_unavailable: SharedString,
    /// Shown in place of the spread when the best bid is above the best ask. "Crossed book" by
    /// default.
    pub crossed_book: SharedString,
    /// The distance between the best prices, as a price and as a share of the price halfway.
    /// "Spread {spread} · {percent}%" by default.
    pub spread: SharedString,
    /// Stands before the bids' share in an [`OrderBookBalance`]. "Bids" by default.
    pub bids: SharedString,
    /// Stands before the asks' share in an [`OrderBookBalance`]. "Asks" by default.
    pub asks: SharedString,
    /// Stands between the shares in an [`OrderBookBalance`]. "Visible depth" by default.
    pub visible_depth: SharedString,
    /// The hint in an [`OrderBookDepthSummary`] while no level is inspected. "Hover a level to see
    /// the cost of filling up to it" by default.
    pub depth_placeholder: SharedString,
    /// Stands before the average price in an [`OrderBookDepthSummary`]. "Avg" by default.
    pub average: SharedString,
}

impl Default for OrderBookLabels {
    fn default() -> Self {
        Self {
            label: "Order book".into(),
            price: "Price".into(),
            size: "Size".into(),
            total: "Total".into(),
            cumulative_total: "Cumulative total".into(),
            asks_table: "Asks · sell orders".into(),
            bids_table: "Bids · buy orders".into(),
            no_asks: "No asks".into(),
            no_bids: "No bids".into(),
            reference_price: "Reference price:".into(),
            spread_unavailable: "Spread unavailable".into(),
            crossed_book: "Crossed book".into(),
            spread: "Spread {spread} · {percent}%".into(),
            bids: "Bids".into(),
            asks: "Asks".into(),
            visible_depth: "Visible depth".into(),
            depth_placeholder: "Hover a level to see the cost of filling up to it".into(),
            average: "Avg".into(),
        }
    }
}

type OnActiveChange = Rc<dyn Fn(Option<ActiveLevel>, &mut Window, &mut App)>;
type OnLevelSelect = Rc<dyn Fn(&DepthLevel, BookSide, &mut Window, &mut App)>;

/// The orders around the price of an asset. A bar behind each level shows the size up to it, and
/// levels whose size changes flash.
///
/// Without children it is an [`OrderBookHeader`], the asks, an [`OrderBookSpread`], the bids and an
/// [`OrderBookBalance`]. Give it these parts as children to arrange them otherwise, or to add an
/// [`OrderBookDepthSummary`].
///
/// ```
/// # use beui::{order_book::OrderBook, prelude::*};
/// OrderBook::new("sol", [(245.7, 194.), (245.55, 543.)], [(246., 284.), (246.15, 574.)])
///     .base_symbol("SOL");
/// ```
#[derive(IntoElement)]
pub struct OrderBook {
    id: ElementId,
    bids: Vec<OrderBookLevel>,
    asks: Vec<OrderBookLevel>,
    levels: usize,
    last_price: Option<f64>,
    label: Option<SharedString>,
    base_symbol: SharedString,
    quote_symbol: SharedString,
    format_price: Format,
    format_size: Format,
    active: Option<Option<ActiveLevel>>,
    default_active: Option<ActiveLevel>,
    on_active_change: Option<OnActiveChange>,
    on_level_select: Option<OnLevelSelect>,
    labels: OrderBookLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl OrderBook {
    /// The book as it is now, in any order. Sizes at equal prices are added up, and levels whose
    /// price or size isn't above zero are left out.
    pub fn new<B: Into<OrderBookLevel>, A: Into<OrderBookLevel>>(
        id: impl Into<ElementId>,
        bids: impl IntoIterator<Item = B>,
        asks: impl IntoIterator<Item = A>,
    ) -> Self {
        const PRICE: NumberFormat = NumberFormat::new().decimals(2);
        const SIZE: NumberFormat = NumberFormat::new().compact().max_decimals(1);
        Self {
            id: id.into(),
            bids: bids.into_iter().map(Into::into).collect(),
            asks: asks.into_iter().map(Into::into).collect(),
            levels: 9,
            last_price: None,
            label: None,
            base_symbol: "".into(),
            quote_symbol: "USD".into(),
            format_price: Rc::new(|value| PRICE.format(value).into()),
            format_size: Rc::new(|value| SIZE.format(value).into()),
            active: None,
            default_active: None,
            on_active_change: None,
            on_level_select: None,
            labels: OrderBookLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How many levels to show on each side, from the best price on. 9 by default.
    pub fn levels(mut self, levels: usize) -> Self {
        self.levels = levels;
        self
    }

    /// The price of the last trade. Without one the middle between the best bid and the best ask
    /// is shown.
    pub fn last_price(mut self, price: impl Into<Option<f64>>) -> Self {
        self.last_price = price.into();
        self
    }

    /// Names the book for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The traded asset, shown next to sizes.
    pub fn base_symbol(mut self, symbol: impl Into<SharedString>) -> Self {
        self.base_symbol = symbol.into();
        self
    }

    /// What prices are in, "USD" by default.
    pub fn quote_symbol(mut self, symbol: impl Into<SharedString>) -> Self {
        self.quote_symbol = symbol.into();
        self
    }

    /// Writes prices, the spread and averages, with two decimals by default.
    pub fn format_price<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_price = Rc::new(move |value| format(value).into());
        self
    }

    /// Writes sizes and totals, like 1.2K by default.
    pub fn format_size<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_size = Rc::new(move |value| format(value).into());
        self
    }

    /// Makes the inspected level controlled. It and every better one on its side are tinted, and
    /// an [`OrderBookDepthSummary`] adds them up. A level that isn't in the book counts as none.
    pub fn active(mut self, level: Option<ActiveLevel>) -> Self {
        self.active = Some(level);
        self
    }

    /// The level inspected at first.
    pub fn default_active(mut self, level: ActiveLevel) -> Self {
        self.default_active = Some(level);
        self
    }

    /// Called when the pointer or the focus reaches a level, and with `None` as it leaves.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<ActiveLevel>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// Called with a level and its side when its price is pressed, for example to fill in an order.
    /// Prices are buttons only with this, and the keyboard reaches no level without it.
    pub fn on_level_select(
        mut self,
        handler: impl Fn(&DepthLevel, BookSide, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_level_select = Some(Rc::new(handler));
        self
    }

    /// Replaces the English texts, on screen and for screen readers.
    pub fn labels(mut self, labels: OrderBookLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for OrderBook {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole book.
impl Styled for OrderBook {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    book: Book,
    last_price: Option<f64>,
    base_symbol: SharedString,
    quote_symbol: SharedString,
    format_price: Format,
    format_size: Format,
    labels: OrderBookLabels,
    /// Where the inspected level is, counted from the best price of its side.
    active: Option<(BookSide, usize)>,
    /// The inspected level, or the one last asked for since the app set it.
    requested: Entity<Option<ActiveLevel>>,
    on_active_change: Option<OnActiveChange>,
    on_level_select: Option<OnLevelSelect>,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of an order book go inside an OrderBook")
    }

    fn set_active(&self, level: Option<ActiveLevel>, window: &mut Window, cx: &mut App) {
        let changed = self.requested.update(cx, |requested, cx| {
            let changed = *requested != level;
            if changed {
                *requested = level;
                cx.notify();
            }
            changed
        });
        if changed && let Some(handler) = &self.on_active_change {
            handler(level, window, cx);
        }
    }

    /// Ends the inspection of a level on `side`. By then the pointer or the focus may already have
    /// reached the other side.
    fn leave(&self, side: BookSide, window: &mut Window, cx: &mut App) {
        if (self.requested.read(cx)).is_some_and(|level| level.side == side) {
            self.set_active(None, window, cx);
        }
    }

    fn summary(&self) -> Option<DepthSummary> {
        let (side, index) = self.active?;
        let levels = self.book.side(side).get(..=index)?;
        Some(model::summarize(levels, side))
    }
}

impl RenderOnce for OrderBook {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let book = Book::new(self.bids, self.asks, self.levels);
        let position = |level: ActiveLevel| {
            let mut levels = book.side(level.side).iter();
            let index = levels.position(|known| known.price == level.price)?;
            Some((level.side, index))
        };
        let default = self.default_active;
        let requested = window.with_id(self.id.clone(), |window| {
            window.use_keyed_state("active", cx, |_, _| default)
        });
        if let Some(level) = self.active {
            requested.update(cx, |requested, _| *requested = level);
        }
        let model = Model {
            active: requested.read(cx).and_then(position),
            last_price: (self.last_price).filter(|price| price.is_finite() && *price > 0.),
            book,
            base_symbol: self.base_symbol,
            quote_symbol: self.quote_symbol,
            format_price: self.format_price,
            format_size: self.format_size,
            requested,
            on_active_change: self.on_active_change,
            on_level_select: self.on_level_select,
            labels: self.labels,
        };
        let children = if self.children.is_empty() {
            vec![
                OrderBookHeader::new().into_any_element(),
                OrderBookSide::new(BookSide::Ask).into_any_element(),
                OrderBookSpread::new().into_any_element(),
                OrderBookSide::new(BookSide::Bid).into_any_element(),
                OrderBookBalance::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let mut root = div()
            .id(self.id)
            .role(Role::Region)
            .aria_label(self.label.unwrap_or_else(|| model.labels.label.clone()))
            .w_full()
            .max_w(px(560.))
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(16.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .mono()
            .type_xs()
            .children(children);
        root.style().refine(&self.style);
        provide(Rc::new(model), root)
    }
}
