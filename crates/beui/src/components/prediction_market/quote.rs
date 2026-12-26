//! What an order comes to, and how its numbers are written.

use super::{PredictionMarketLabels, PredictionMarketMode, PredictionMarketOrder};
use crate::{
    format::{NumberFormat, to_fixed},
    prelude::*,
};

const DOLLARS: NumberFormat = NumberFormat::new().currency("$");

/// What a [`PredictionMarketOrder`] comes to.
#[derive(Clone, Debug, PartialEq)]
pub struct PredictionMarketQuote {
    /// Dollars when buying, shares when selling.
    pub amount: f64,
    /// Dollars per share, between 0.01 and 0.99.
    pub price: f64,
    /// Shares bought or sold.
    pub shares: f64,
    /// Dollars won if the outcome comes true, or received for the shares.
    pub payout: f64,
    /// Why the order can't be placed.
    pub error: Option<SharedString>,
}

/// What an order is up against.
pub(super) struct Limits {
    pub price: f64,
    pub balance: f64,
    pub position: f64,
    pub min_trade: f64,
}

impl PredictionMarketQuote {
    pub(super) fn new(
        order: &PredictionMarketOrder,
        limits: &Limits,
        labels: &PredictionMarketLabels,
    ) -> Self {
        let amount = parse(&order.amount);
        let price = limits.price.clamp(0.01, 0.99);
        let buying = order.mode == PredictionMarketMode::Buy;
        let shares = if buying { amount / price } else { amount };
        let payout = if buying { shares } else { amount * price };
        let error = if amount <= 0. || !payout.is_finite() {
            Some(labels.enter_amount.clone())
        } else if buying && amount < limits.min_trade {
            let least = compact_currency(limits.min_trade);
            Some(labels.minimum.replace("{amount}", &least).into())
        } else if buying && amount > limits.balance {
            Some(labels.insufficient_balance.clone())
        } else if !buying && amount > limits.position {
            Some(labels.not_enough_shares.clone())
        } else {
            None
        };
        Self {
            amount,
            price,
            shares,
            payout,
            error,
        }
    }
}

/// `input` with a point where it has a decimal comma, and without the commas between thousands, so
/// that a pasted `1,5` isn't 15 as in beUI. A lone comma before three digits is taken for one
/// between thousands, as in `1,234`, unless nothing but a zero comes before it.
fn pointed(input: &str) -> String {
    let Some((whole, decimals)) = input.rsplit_once(',') else {
        return input.into();
    };
    let digits = |text: &str| text.chars().filter(char::is_ascii_digit).count();
    let decimal = if decimals.contains('.') || whole.contains(',') {
        false
    } else if let Some((_, thousands)) = whole.split_once('.') {
        // As in 1.234,5. A comma typed after a point is a slip.
        digits(decimals) > 0 && thousands.split('.').all(|group| digits(group) == 3)
    } else {
        let whole = whole.trim_start_matches(|c: char| !c.is_ascii_digit());
        digits(decimals) != 3 || matches!(whole, "" | "0")
    };
    if decimal {
        format!("{}.{decimals}", whole.replace('.', ""))
    } else {
        input.replace(',', "")
    }
}

/// Digits and one point, with at most two decimals.
pub(super) fn sanitize(input: &str) -> String {
    let kept = |c: &char| c.is_ascii_digit() || *c == '.';
    let input: String = pointed(input).chars().filter(kept).collect();
    let Some((whole, decimals)) = input.split_once('.') else {
        return input;
    };
    let decimals = decimals.chars().filter(|c| *c != '.').take(2);
    format!("{whole}.{}", decimals.collect::<String>())
}

/// Zero for what isn't a number.
pub(super) fn parse(amount: &str) -> f64 {
    let amount = amount.trim();
    // Rust also reads words such as "nan".
    let number = amount.parse().unwrap_or(0.);
    if amount.contains(|c: char| c.is_alphabetic() && c != 'e' && c != 'E') {
        return 0.;
    }
    number
}

/// `amount` and `more`. Unlike in beUI, where 1.13 and 10 make 11.129999999999999, whole cents stay
/// whole.
pub(super) fn add(amount: &str, more: f64) -> String {
    let sum = parse(amount) + more;
    written((sum * 100.).round() / 100.).unwrap_or(amount.into())
}

/// `None` for what no field can hold.
fn written(amount: f64) -> Option<String> {
    amount.is_finite().then(|| amount.max(0.).to_string())
}

/// The most that can be bought for or sold. beUI rounds shares to the nearest cent, which may be
/// more than there are.
pub(super) fn most(mode: PredictionMarketMode, balance: f64, position: f64) -> String {
    if mode == PredictionMarketMode::Buy {
        return written(balance.floor()).unwrap_or_default();
    }
    if !position.is_finite() || position < 0. {
        return String::new();
    }
    if position % 1. == 0. {
        return to_fixed(position, 0);
    }
    let rounded = to_fixed(position, 2);
    if parse(&rounded) <= position {
        rounded
    } else {
        to_fixed((position - 0.01).max(0.), 2)
    }
}

pub(super) fn currency(value: f64) -> String {
    DOLLARS.format(value)
}

/// Without cents from a hundred dollars up, and where there are none.
pub(super) fn compact_currency(value: f64) -> String {
    let decimals = if value >= 100. || value % 1. == 0. {
        0
    } else {
        2
    };
    DOLLARS.decimals(decimals).format(value)
}

pub(super) fn cents(price: f64) -> String {
    let cents = price * 100.;
    let decimals = if cents.fract() == 0. { 0 } else { 1 };
    format!("{}¢", to_fixed(cents, decimals))
}

#[cfg(test)]
mod tests {
    use super::*;
    use PredictionMarketMode::{Buy, Sell};

    #[test]
    fn sanitizes_like_beui() {
        for (input, kept) in [
            ("", ""),
            (".", "."),
            ("..5", ".5"),
            ("$1,234.567", "1234.56"),
            ("1.2.3.4", "1.23"),
            ("-007", "007"),
            ("1e5", "15"),
            ("\u{0663}4", "4"),
        ] {
            assert_eq!(sanitize(input), kept, "{input}");
        }
    }

    #[test]
    fn takes_a_comma_for_what_it_is() {
        for (input, kept) in [
            ("1,", "1."),
            ("1,5", "1.5"),
            ("0,125", "0.12"),
            ("€ 0,125", "0.12"),
            ("1,234", "1234"),
            ("1,234,567", "1234567"),
            ("1,234.5", "1234.5"),
            ("1.234,5", "1234.5"),
            ("1.234.567,89 €", "1234567.89"),
            ("12 345,6", "12345.6"),
            ("1.5,", "1.5"),
            ("1.2,3", "1.23"),
            (",5", ".5"),
            (",", "."),
        ] {
            assert_eq!(sanitize(input), kept, "{input}");
        }
    }

    #[test]
    fn parses_like_javascript() {
        for (input, value) in [
            ("", 0.),
            (".", 0.),
            ("5.", 5.),
            (".5", 0.5),
            (" 12 ", 12.),
            ("1e3", 1000.),
            ("1,000", 0.),
            ("nan", 0.),
            ("inf", 0.),
        ] {
            assert_eq!(parse(input), value, "{input}");
        }
    }

    #[test]
    fn adds_without_noise() {
        assert_eq!(add("", 10.), "10");
        assert_eq!(add("115", 100.), "215");
        assert_eq!(add("1.13", 10.), "11.13");
        assert_eq!(add("0.1", 0.2), "0.3");
        assert_eq!(add("4.50", 1.), "5.5");
        assert_eq!(add("5", f64::INFINITY), "5");
        assert_eq!(add("5", f64::NAN), "5");
        assert_eq!(add(&"9".repeat(400), 1.), "9".repeat(400));
    }

    #[test]
    fn the_most_is_never_too_much() {
        assert_eq!(most(Buy, 500.99, 0.), "500");
        assert_eq!(most(Sell, 0., 125.), "125");
        assert_eq!(most(Sell, 0., 12.5), "12.50");
        assert_eq!(most(Sell, 0., 2.678), "2.67");
        assert_eq!(most(Sell, 0., 0.004), "0.00");
        assert_eq!(most(Sell, 0., 0.006), "0.00");
        assert_eq!(most(Sell, 0., 0.), "0");
        for nothing in [f64::INFINITY, f64::NAN] {
            assert_eq!([most(Buy, nothing, 0.), most(Sell, 0., nothing)], ["", ""]);
        }
        assert_eq!([most(Buy, -3., 0.), most(Sell, 0., -3.)], ["0", ""]);
    }

    #[test]
    fn writes_money_like_beui() {
        assert_eq!(currency(688.622_754), "$688.62");
        assert_eq!(currency(1_234_567.005), "$1,234,567.01");
        assert_eq!(compact_currency(1.), "$1");
        assert_eq!(compact_currency(2.5), "$2.50");
        assert_eq!(compact_currency(1234.5), "$1,235");
        assert_eq!(cents(0.09), "9¢");
        assert_eq!(cents(0.167), "16.7¢");
        assert_eq!(cents(0.834), "83.4¢");
        // 28.999999999999996 in floating point, there as here.
        assert_eq!(cents(0.29), "29.0¢");
    }

    #[test]
    fn quotes_orders() {
        let labels = PredictionMarketLabels::default();
        let limits = Limits {
            price: 0.25,
            balance: 500.,
            position: 24.,
            min_trade: 1.,
        };
        let quote = |mode, amount: &'static str| {
            let order = PredictionMarketOrder {
                mode,
                outcome: "up".into(),
                amount: amount.into(),
            };
            PredictionMarketQuote::new(&order, &limits, &labels)
        };
        let error = |mode, amount| {
            let error = quote(mode, amount).error;
            error.map(|error| error.to_string()).unwrap_or_default()
        };
        assert_eq!(quote(Buy, "100").payout, 400.);
        assert_eq!(quote(Sell, "24").payout, 6.);
        assert_eq!(error(Buy, "500"), "");
        assert_eq!(error(Buy, "500.01"), "Insufficient balance");
        assert_eq!(error(Buy, "0.99"), "Minimum $1");
        assert_eq!(error(Buy, "0"), "Enter an amount");
        assert_eq!(error(Sell, "."), "Enter an amount");
        assert_eq!(error(Sell, "24"), "");
        assert_eq!(error(Sell, "24.01"), "Not enough shares");
        let odd = Limits {
            price: f64::NAN,
            ..limits
        };
        let order = |amount: &'static str| PredictionMarketOrder {
            amount: amount.into(),
            ..Default::default()
        };
        assert!(
            PredictionMarketQuote::new(&order("1"), &odd, &labels)
                .error
                .is_some()
        );
        let free = Limits {
            price: 0.,
            ..limits
        };
        let order = PredictionMarketOrder {
            amount: "1".into(),
            ..Default::default()
        };
        assert_eq!(
            PredictionMarketQuote::new(&order, &free, &labels).shares,
            100.
        );
    }
}
