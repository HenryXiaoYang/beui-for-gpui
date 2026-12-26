//! Prediction markets: [a ticket](PredictionMarket) to trade on one, and
//! [a card](PredictionMarketCard) to list it with.

mod amount;
mod card;
mod quote;
#[cfg(test)]
mod tests;

use crate::{
    button::{ButtonState, StatefulButton},
    field::{Field, FieldEvent},
    interaction::focus_visible,
    number::NumberTicker,
    palette,
    prelude::*,
    shadow::browser_ring,
    tabs::{Tab, Tabs, TabsVariant},
    text::tracking,
};
use beui_enhance::Transform;
use gpui::{Context, Entity, Role, Stateful, Subscription, Task};
use quote::Limits;
use std::{rc::Rc, time::Duration};

pub use card::{
    MarketOutcome, MarketSide, PredictionMarketCard, PredictionMarketCardLabels,
    PredictionMarketSelection,
};
pub use quote::PredictionMarketQuote;

/// How long a trade seems to take.
const PLACING: Duration = Duration::from_millis(650);

/// Whether an order buys or sells shares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PredictionMarketMode {
    /// Buys shares for a number of dollars, up to the balance.
    #[default]
    Buy,
    /// Sells a number of shares, up to those that are held.
    Sell,
}

/// What can happen, with the price of a share in it.
#[derive(Clone, Debug, PartialEq)]
pub struct PredictionMarketOutcome {
    id: SharedString,
    label: SharedString,
    price: f64,
    negative: bool,
}

impl PredictionMarketOutcome {
    /// `price` is from 0 to 1 dollar. One labelled "No" or "Down" is red.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, price: f64) -> Self {
        let label = label.into();
        Self {
            id: id.into(),
            negative: ["no", "down"].contains(&&*label.to_lowercase()),
            label,
            price,
        }
    }

    /// Whether it is red, for labels in other languages.
    pub fn negative(mut self, negative: bool) -> Self {
        self.negative = negative;
        self
    }
}

/// What is filled in on the ticket.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PredictionMarketOrder {
    /// Whether to buy or to sell, which decides what `amount` counts.
    pub mode: PredictionMarketMode,
    /// The id of an outcome. One that doesn't exist, such as the empty one, stands for the first.
    pub outcome: SharedString,
    /// As typed: dollars when buying, shares when selling.
    pub amount: SharedString,
}

impl PredictionMarketOrder {
    /// The id of the outcome to buy, and for how much.
    pub fn new(outcome: impl Into<SharedString>, amount: impl Into<SharedString>) -> Self {
        Self {
            mode: PredictionMarketMode::default(),
            outcome: outcome.into(),
            amount: amount.into(),
        }
    }

    /// Whether to buy, as it does by default, or to sell, when the amount counts shares.
    pub fn mode(mut self, mode: PredictionMarketMode) -> Self {
        self.mode = mode;
        self
    }
}

/// The ticket's texts, for translation. The parts in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct PredictionMarketLabels {
    /// On the tab for buying. "Buy" by default.
    pub buy: SharedString,
    /// On the tab for selling. "Sell" by default.
    pub sell: SharedString,
    /// Stands beside the tabs unless there is an
    /// [`order_type_label`](PredictionMarket::order_type_label). "Market" by default.
    pub order_type: SharedString,
    /// Stands over the field when buying, and names it for assistive technology. "Amount" by
    /// default.
    pub amount: SharedString,
    /// Stands over the field when selling, and names it for assistive technology. "Shares" by
    /// default.
    pub shares: SharedString,
    /// On the button that fills in the whole balance or all shares held. "Max" by default.
    pub max: SharedString,
    /// Beside the payout when buying. "To win" by default.
    pub to_win: SharedString,
    /// Beside the payout when selling. "To receive" by default.
    pub to_receive: SharedString,
    /// The price of a share, under the title of the payout. "Avg. Price {price}" by default.
    pub avg_price: SharedString,
    /// On the main button when the order can be placed. "Trade" by default.
    pub trade: SharedString,
    /// On the main button while the order is being placed. "Trading" by default.
    pub trading: SharedString,
    /// On the main button once the order is placed, until it is changed. "Trade filled" by default.
    pub trade_filled: SharedString,
    /// On the button for users who aren't [`authenticated`](PredictionMarket::authenticated).
    /// "Connect" by default.
    pub connect: SharedString,
    /// On the main button while there is no amount. "Enter an amount" by default.
    pub enter_amount: SharedString,
    /// On the main button when buying for less than [`min_trade`](PredictionMarket::min_trade),
    /// which is `{amount}`. "Minimum {amount}" by default.
    pub minimum: SharedString,
    /// On the main button when the amount is more than the balance. "Insufficient balance" by
    /// default.
    pub insufficient_balance: SharedString,
    /// On the main button when more shares would be sold than are held. "Not enough shares" by
    /// default.
    pub not_enough_shares: SharedString,
}

impl Default for PredictionMarketLabels {
    fn default() -> Self {
        Self {
            buy: "Buy".into(),
            sell: "Sell".into(),
            order_type: "Market".into(),
            amount: "Amount".into(),
            shares: "Shares".into(),
            max: "Max".into(),
            to_win: "To win".into(),
            to_receive: "To receive".into(),
            avg_price: "Avg. Price {price}".into(),
            trade: "Trade".into(),
            trading: "Trading".into(),
            trade_filled: "Trade filled".into(),
            connect: "Connect".into(),
            enter_amount: "Enter an amount".into(),
            minimum: "Minimum {amount}".into(),
            insufficient_balance: "Insufficient balance".into(),
            not_enough_shares: "Not enough shares".into(),
        }
    }
}

type OnChange = Rc<dyn Fn(&PredictionMarketOrder, &mut Window, &mut App)>;
type OnTrade = Rc<dyn Fn(&PredictionMarketOrder, &PredictionMarketQuote, &mut Window, &mut App)>;
type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// A ticket for buying and selling shares in an outcome. It works out the payout, and says why an
/// order can't be placed.
///
/// [`on_trade`](Self::on_trade) comes 650ms after the press, once the ticket shows the trade as
/// filled, whatever the app does with it. Amounts are `f64`s, as beUI's are numbers, so send the
/// order's own text to an exchange rather than the numbers in the quote.
///
/// ```
/// # use beui::{prelude::*, prediction_market::{PredictionMarket, PredictionMarketOutcome}};
/// PredictionMarket::new("ticket")
///     .outcomes([
///         PredictionMarketOutcome::new("yes", "Yes", 0.167),
///         PredictionMarketOutcome::new("no", "No", 0.834),
///     ])
///     .balance(500.)
///     .positions([("yes", 125.), ("no", 48.)])
///     .on_trade(|order, quote, _, _| println!("{order:?} for {}", quote.payout));
/// ```
#[derive(IntoElement)]
pub struct PredictionMarket {
    id: ElementId,
    outcomes: Option<Vec<PredictionMarketOutcome>>,
    value: Option<PredictionMarketOrder>,
    default_value: PredictionMarketOrder,
    on_change: Option<OnChange>,
    on_trade: Option<OnTrade>,
    on_sign_in: Option<OnPress>,
    authenticated: bool,
    order_type: Option<SharedString>,
    on_order_type: Option<OnPress>,
    balance: f64,
    positions: Vec<(SharedString, f64)>,
    quick_amounts: Vec<f64>,
    min_trade: f64,
    labels: PredictionMarketLabels,
    style: StyleRefinement,
}

impl PredictionMarket {
    /// Starts with demo data: Up and Down, 500 dollars, and 24 and 16 shares. Set outcomes, balance
    /// and positions for a real market. `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            outcomes: None,
            value: None,
            default_value: PredictionMarketOrder::default(),
            on_change: None,
            on_trade: None,
            on_sign_in: None,
            authenticated: true,
            order_type: None,
            on_order_type: None,
            balance: 500.,
            positions: vec![("up".into(), 24.), ("down".into(), 16.)],
            quick_amounts: vec![10., 50., 100., 500.],
            min_trade: 1.,
            labels: PredictionMarketLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one outcome after those that are there, as [`outcomes`](Self::outcomes) does.
    pub fn outcome(self, outcome: PredictionMarketOutcome) -> Self {
        self.outcomes([outcome])
    }

    /// Adds what can happen, a button each. Up and Down with demo prices by default. With an empty
    /// list the ticket is empty.
    pub fn outcomes(mut self, outcomes: impl IntoIterator<Item = PredictionMarketOutcome>) -> Self {
        self.outcomes.get_or_insert_default().extend(outcomes);
        self
    }

    /// The order, for keeping it yourself. Pair it with [`on_change`](Self::on_change).
    pub fn value(mut self, order: PredictionMarketOrder) -> Self {
        self.value = Some(order);
        self
    }

    /// The order at first: to buy the first outcome, without an amount, by default.
    pub fn default_value(mut self, order: PredictionMarketOrder) -> Self {
        self.default_value = order;
        self
    }

    /// Called with the whole order when any of it changes.
    pub fn on_change(
        mut self,
        handler: impl Fn(&PredictionMarketOrder, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with a valid order and what it comes to, once it shows as filled.
    pub fn on_trade(
        mut self,
        handler: impl Fn(&PredictionMarketOrder, &PredictionMarketQuote, &mut Window, &mut App)
        + 'static,
    ) -> Self {
        self.on_trade = Some(Rc::new(handler));
        self
    }

    /// Called when the button for connecting is pressed, which is there while not
    /// [`authenticated`](Self::authenticated).
    pub fn on_sign_in(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_sign_in = Some(Rc::new(handler));
        self
    }

    /// Whether the user can trade, which is so by default. Otherwise there is a button to connect
    /// in place of the payout.
    pub fn authenticated(mut self, authenticated: bool) -> Self {
        self.authenticated = authenticated;
        self
    }

    /// The text beside the tabs. "Market" by default.
    pub fn order_type_label(mut self, label: impl Into<SharedString>) -> Self {
        self.order_type = Some(label.into());
        self
    }

    /// Called when the text beside the tabs is pressed, such as to offer other types of orders.
    pub fn on_order_type(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_order_type = Some(Rc::new(handler));
        self
    }

    /// Dollars to buy with, which are the most an order may cost. 500 by default.
    pub fn balance(mut self, balance: f64) -> Self {
        self.balance = balance;
        self
    }

    /// The shares held in each outcome, by its id, which are the most that can be sold. An outcome
    /// that isn't in it has none. By default 24 of `up` and 16 of `down`.
    pub fn positions<S: Into<SharedString>>(
        mut self,
        positions: impl IntoIterator<Item = (S, f64)>,
    ) -> Self {
        let positions = positions.into_iter();
        self.positions = positions.map(|(id, held)| (id.into(), held)).collect();
        self
    }

    /// What the buttons under the amount add to it. 10, 50, 100 and 500 by default.
    pub fn quick_amounts(mut self, amounts: impl IntoIterator<Item = f64>) -> Self {
        self.quick_amounts = amounts.into_iter().collect();
        self
    }

    /// The fewest dollars to buy for. 1 by default.
    pub fn min_trade(mut self, dollars: f64) -> Self {
        self.min_trade = dollars;
        self
    }

    /// Replaces the English texts, on screen and for assistive technology.
    pub fn labels(mut self, labels: PredictionMarketLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the card.
impl Styled for PredictionMarket {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Idle,
    Placing,
    Filled,
}

struct State {
    order: PredictionMarketOrder,
    controlled: bool,
    on_change: Option<OnChange>,
    field: Entity<Field>,
    status: Status,
    placing: Option<Task<()>>,
    /// How often an invalid order was refused.
    refused: usize,
    _typing: Subscription,
}

impl State {
    fn new(order: PredictionMarketOrder, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(window, cx).with_text(order.amount.to_string()));
        let typing = cx.subscribe_in(&field, window, |_, field, event, window, cx| {
            if *event == FieldEvent::Change {
                let amount = quote::sanitize(field.read(cx).text());
                field.update(cx, |field, cx| {
                    if field.text() != amount {
                        // A comma that became a point leaves the caret where it is.
                        let caret =
                            (amount.len() == field.text().len()).then(|| field.selection().end);
                        field.set_text(amount.clone(), cx);
                        if let Some(caret) = caret {
                            field.move_to(caret, cx);
                        }
                    }
                });
                // The handler may do anything, also with this ticket.
                let state = cx.entity();
                window.defer(cx, move |window, cx| {
                    change(&state, |order| order.amount = amount.into(), window, cx);
                });
            }
            cx.notify();
        });
        Self {
            order,
            controlled: false,
            on_change: None,
            field,
            status: Status::Idle,
            placing: None,
            refused: 0,
            _typing: typing,
        }
    }

    fn place(
        &mut self,
        quote: PredictionMarketQuote,
        on_trade: Option<OnTrade>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.status = Status::Placing;
        let order = self.order.clone();
        self.placing = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PLACING).await;
            this.update_in(cx, |this, window, cx| {
                this.status = Status::Filled;
                cx.notify();
                if let Some(on_trade) = on_trade {
                    window.defer(cx, move |window, cx| on_trade(&order, &quote, window, cx));
                }
            })
            .ok();
        }));
        cx.notify();
    }
}

/// Changes the order, which also takes back a trade that is still being placed.
fn change(
    state: &Entity<State>,
    with: impl FnOnce(&mut PredictionMarketOrder),
    window: &mut Window,
    cx: &mut App,
) {
    let (order, on_change) = state.update(cx, |state, cx| {
        let mut order = state.order.clone();
        with(&mut order);
        state.placing = None;
        state.status = Status::Idle;
        if !state.controlled {
            state.order = order.clone();
        }
        cx.notify();
        (order, state.on_change.clone())
    });
    if let Some(on_change) = on_change {
        on_change(&order, window, cx);
    }
}

impl RenderOnce for PredictionMarket {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let labels = self.labels;
        let outcomes = self.outcomes.unwrap_or_else(|| {
            vec![
                PredictionMarketOutcome::new("up", "Up", 0.09),
                PredictionMarketOutcome::new("down", "Down", 0.91),
            ]
        });
        let mut root = div()
            .id(self.id.clone())
            .w_full()
            .max_w(px(400.))
            .rounded(px(24.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background);
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                let order = self.value.clone().unwrap_or(self.default_value);
                State::new(order, window, cx)
            });
            let (order, status, refused, input) = state.update(cx, |state, cx| {
                state.controlled = self.value.is_some();
                state.on_change = self.on_change;
                if let Some(order) = self.value {
                    state.order = order;
                }
                let (amount, placing) = (&state.order.amount, state.status == Status::Placing);
                state.field.update(cx, |field, cx| {
                    if field.text() != &**amount {
                        field.set_text(amount.to_string(), cx);
                    }
                    field.set_disabled(placing, cx);
                });
                let order = state.order.clone();
                (order, state.status, state.refused, state.field.clone())
            });
            let chosen = outcomes.iter().find(|outcome| outcome.id == order.outcome);
            let Some(outcome) = chosen.or(outcomes.first()) else {
                return root;
            };
            let held = self.positions.iter().find(|(id, _)| *id == outcome.id);
            let limits = Limits {
                price: outcome.price,
                balance: self.balance,
                position: held.map_or(0., |(_, held)| *held),
                min_trade: self.min_trade,
            };
            let quote = PredictionMarketQuote::new(&order, &limits, &labels);
            let placing = status == Status::Placing;
            let buying = order.mode == PredictionMarketMode::Buy;

            let order_type = self.order_type.unwrap_or(labels.order_type.clone());
            let header = header(
                order.mode,
                (order_type, self.on_order_type),
                placing,
                &state,
                &labels,
                window,
                cx,
            );
            let pills = outcome_tabs(&outcomes, &outcome.id, &state, cx);

            let label = if buying {
                &labels.amount
            } else {
                &labels.shares
            };
            let focus = gpui::Focusable::focus_handle(input.read(cx), cx);
            let entry = amount::amount_input(&input, &order.amount, buying, label, window, cx);
            let mut chip = |id: ElementId, label: String, amount: String| {
                let state = state.clone();
                chip(id, label.into(), placing, window, cx).on_click(move |_, window, cx| {
                    let amount = amount.clone();
                    change(&state, |order| order.amount = amount.into(), window, cx);
                })
            };
            let mut chips: Vec<_> = Vec::new();
            for (at, amount) in self.quick_amounts.iter().enumerate() {
                let label = if buying {
                    quote::compact_currency(*amount)
                } else {
                    amount.to_string()
                };
                let next = quote::add(&order.amount, *amount);
                chips.push(chip(("quick", at).into(), format!("+{label}"), next));
            }
            let most = quote::most(order.mode, limits.balance, limits.position);
            chips.push(chip("max".into(), labels.max.to_string(), most));
            let panel = div()
                .rounded(px(16.))
                .bg(theme.card)
                .p_4()
                .child(
                    div()
                        .flex()
                        .min_h_24()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_5()
                        .child(
                            div()
                                .id("label")
                                .mr_6()
                                .type_xl()
                                .medium()
                                .text_color(theme.foreground)
                                .child(text(label.clone()))
                                .when(!placing, |this| {
                                    this.on_click(move |_, window, cx| focus.focus(window, cx))
                                }),
                        )
                        .child(div().w_full().min_w_0().child(entry)),
                )
                .child(
                    div()
                        .mt_8()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap_2()
                        .children(chips),
                );
            let panel = shaken(panel, refused, window, cx);

            let action = |id: &'static str| {
                StatefulButton::new(id)
                    .size(crate::button::ButtonSize::Lg)
                    .press_scale(0.98)
                    .w_full()
                    .rounded_full()
                    .type_base()
                    .medium()
            };
            let footer = if self.authenticated {
                let button_state = match status {
                    Status::Placing => ButtonState::Loading,
                    Status::Filled => ButtonState::Success,
                    Status::Idle if quote.error.is_none() => ButtonState::Idle,
                    Status::Idle => ButtonState::Error,
                };
                let error = quote.error.clone().unwrap_or(labels.enter_amount.clone());
                let payout = payout(&quote, buying, &labels, window, cx);
                let (state, on_trade) = (state.clone(), self.on_trade);
                let trade = action("trade")
                    .h_12()
                    .state(button_state)
                    .label(labels.trade.clone())
                    .loading_text(labels.trading.clone())
                    .success_text(labels.trade_filled.clone())
                    .error_text(error)
                    .on_click(move |_, window, cx| {
                        let (quote, on_trade) = (quote.clone(), on_trade.clone());
                        state.update(cx, |state, cx| {
                            if quote.error.is_some() {
                                state.refused += 1;
                                cx.notify();
                            } else {
                                state.place(quote, on_trade, window, cx);
                            }
                        });
                    });
                div()
                    .border_t_1()
                    .border_color(alpha(theme.border, 0.8))
                    .p_4()
                    .child(payout)
                    .child(trade)
            } else {
                let on_sign_in = self.on_sign_in;
                div().px_4().pb_5().child(
                    action("connect")
                        .h(px(56.))
                        .label(labels.connect.clone())
                        .on_click(move |_, window, cx| {
                            if let Some(on_sign_in) = &on_sign_in {
                                on_sign_in(window, cx);
                            }
                        }),
                )
            };
            root.child(header)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_3()
                        .child(pills)
                        .child(panel),
                )
                .child(footer)
        })
    }
}

fn header(
    mode: PredictionMarketMode,
    (order_type, on_order_type): (SharedString, Option<OnPress>),
    placing: bool,
    state: &Entity<State>,
    labels: &PredictionMarketLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let tab = |value: &'static str, label: &SharedString| {
        Tab::new(value, label.clone())
            .px_0()
            .pt_0()
            .pb_3()
            .type_2xl()
            .medium()
    };
    let state = state.clone();
    let modes = Tabs::new("modes")
        .variant(TabsVariant::Underline)
        .indicator_height(2.)
        .flex_none()
        .list_style(|style| style.gap_5().border_b_0())
        .value(match mode {
            PredictionMarketMode::Buy => "buy",
            PredictionMarketMode::Sell => "sell",
        })
        .tab(tab("buy", &labels.buy))
        .tab(tab("sell", &labels.sell))
        .on_change(move |value, window, cx| {
            let mode = if value == "sell" {
                PredictionMarketMode::Sell
            } else {
                PredictionMarketMode::Buy
            };
            let to = |order: &mut PredictionMarketOrder| {
                order.mode = mode;
                order.amount = SharedString::default();
            };
            change(&state, to, window, cx);
        });
    let opacity = if placing { 0.5 } else { 1. };
    let opacity = animated("order-type-opacity", opacity, Transition::CSS, window, cx);
    let (order_type_button, ring) =
        plain_button("order-type", order_type.clone(), placing, window, cx);
    let order_type = order_type_button
        .mb_3()
        .gap_2()
        .type_xl()
        .medium()
        .text_color(theme.foreground)
        .child(text(order_type).nowrap())
        .child(lucide::CHEVRON_DOWN.size_5())
        .when(ring, |this| this.child(browser_ring(px(0.), 0.)))
        .when_some(on_order_type.filter(|_| !placing), |this, on_press| {
            this.on_click(move |_, window, cx| on_press(window, cx))
        });
    div()
        .border_b_1()
        .border_color(alpha(theme.border, 0.8))
        .px_4()
        .pt_4()
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap_4()
                .child(modes)
                .child(effect(order_type).opacity(opacity)),
        )
}

/// A button that has no look, and whether to put a focus ring around it.
fn plain_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Stateful<gpui::Div>, bool) {
    let id = id.into();
    let (focus, ring) = window.with_id(id.clone(), |window| {
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let ring = focus_visible("ring", &focus, window, cx);
        (focus, ring && !disabled)
    });
    let button = div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .role(Role::Button)
        .aria_label(label)
        .map(|this| {
            if disabled {
                this.aria(|node| node.set_disabled())
            } else {
                this.track_focus(&focus.tab_stop(true)).cursor_pointer()
            }
        });
    (button, ring)
}

fn outcome_tabs(
    outcomes: &[PredictionMarketOutcome],
    selected: &SharedString,
    state: &Entity<State>,
    cx: &App,
) -> Tabs {
    let theme = *cx.theme();
    let state = state.clone();
    let tabs = outcomes.iter().map(|outcome| {
        let chosen = outcome.id == *selected;
        let (color, pill) = match (outcome.negative, chosen) {
            (true, true) => (palette::RED_300.into(), palette::RED_500),
            (true, false) => {
                let faded = if theme.dark { 0.5 } else { 0.55 };
                (alpha(palette::RED_300, faded), palette::RED_500)
            }
            (false, true) if theme.dark => (palette::EMERALD_300.into(), palette::EMERALD_500),
            (false, true) => (palette::EMERALD_400.into(), palette::EMERALD_500),
            (false, false) => (theme.muted_foreground, palette::EMERALD_500),
        };
        let tint = match (outcome.negative, theme.dark) {
            (true, true) => 0.15,
            (true, false) => 0.1,
            (false, _) => 0.2,
        };
        let label = format!("{} {}", outcome.label, quote::cents(outcome.price));
        Tab::new(outcome.id.clone(), label)
            .indicator_color(alpha(pill, tint))
            .text_color(color)
            // beUI wants this color too, but its tabs cover the label with the color for solid
            // pills, which can't be read here.
            .selected_color(color)
            .press_scale(0.99)
            .h(px(56.))
            .w_full()
            .p_0()
            .type_base()
            .medium()
    });
    let bar = Tabs::new("outcomes")
        .value(selected.clone())
        .list_style(|style| style.grid().w_full().grid_cols(2).gap_2().p_1p5())
        .on_change(move |id, window, cx| {
            let id = id.clone();
            change(&state, |order| order.outcome = id, window, cx);
        });
    tabs.fold(bar, Tabs::tab)
}

fn chip(
    id: ElementId,
    label: SharedString,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui::Div> {
    let theme = *cx.theme();
    let (button, ring) = plain_button(id.clone(), label.clone(), disabled, window, cx);
    let scale = window.with_id(id.clone(), |window| {
        let pointer = pointer("pointer", window, cx);
        let pressed = pointer.pressed && pointer.hovered && !disabled;
        let scale = if pressed { 0.95 } else { 1. };
        let scale = animated("press", scale, Transition::CSS, window, cx);
        (scale, pointer)
    });
    let (scale, pointer) = scale;
    let face = div()
        .h_9()
        .flex()
        .items_center()
        .rounded_full()
        .bg(theme.background)
        .px_3p5()
        .type_sm()
        .medium()
        .text_color(theme.foreground)
        .child(text(label).nowrap());
    pointer
        .track(button)
        .child(
            effect(face)
                .transform(Transform::new().scale(scale))
                .opacity(if disabled { 0.5 } else { 1. }),
        )
        .when(ring, |this| this.child(browser_ring(px(18.), 0.)))
}

/// Shakes `panel` when `refused` has gone up.
fn shaken(
    panel: gpui::Div,
    refused: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let shakes = refused > 0 && !motion::reduced_motion(cx);
    let run_for = if shakes { 0.38 } else { 0. };
    let passed = motion::elapsed("shake", refused, Some(run_for), window, cx);
    let x = if shakes {
        let sway = [0., -5., 5., -3., 3., -1., 0.];
        motion::keyframes(&sway, &[], Ease::OUT, (passed / 0.38).min(1.))
    } else {
        0.
    };
    effect(panel).transform(Transform::new().translate(x, 0.))
}

fn payout(
    quote: &PredictionMarketQuote,
    buying: bool,
    labels: &PredictionMarketLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let wide = window.viewport_size().width >= px(640.);
    let (size, line) = match quote::currency(quote.payout).chars().count() {
        16.. if wide => (24., 32.),
        16.. => (20., 28.),
        13.. => (24., 32.),
        10.. => (30., 36.),
        _ => (36., 40.),
    };
    let grow = Transition::css(0.2, Ease::TAILWIND);
    let shown = animated("payout-size", size, grow, window, cx);
    let title = if buying {
        &labels.to_win
    } else {
        &labels.to_receive
    };
    let price = labels
        .avg_price
        .replace("{price}", &quote::cents(quote.price));
    div()
        .mb_4()
        .flex()
        .items_end()
        .justify_between()
        .gap_3()
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .type_xl()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(title.clone()).id("payout-label"))
                        .child(lucide::BANKNOTE.size_5().text_color(palette::EMERALD_500)),
                )
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .text_color(theme.muted_foreground)
                        .child(text(price).id("price")),
                ),
        )
        .child(
            NumberTicker::new("payout", quote.payout * 100.)
                .start_on_view(false)
                .duration(Duration::from_millis(450))
                .stagger(Duration::ZERO)
                .blur(true)
                .format(|cents| quote::currency(cents / 100.))
                .tracking(tracking::TIGHT)
                .flex_none()
                .ml_auto()
                .type_px(shown, shown * line / size)
                .semibold()
                .text_color(palette::EMERALD_500),
        )
}
