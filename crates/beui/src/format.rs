//! Numbers as text, written the way JavaScript writes them.

/// JavaScript's `Math.round`: halves go up, also below zero.
pub fn round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.
    } else {
        floor
    }
}

/// An amount as typed, with a point where it has a decimal comma, and without the commas between thousands, so
/// that a pasted `1,5` isn't 15 as in beUI. A lone comma before three digits is taken for one
/// between thousands, as in `1,234`, unless nothing but a zero comes before it.
#[cfg_attr(not(feature = "all"), allow(dead_code))]
pub(crate) fn pointed(input: &str) -> String {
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

/// How to write a number in American English: `Intl.NumberFormat("en-US", ..)` and
/// `toLocaleString("en-US", ..)`.
///
/// ```
/// # use beui::format::NumberFormat;
/// assert_eq!(NumberFormat::new().format(1234.5678), "1,234.568");
/// assert_eq!(NumberFormat::new().compact().max_decimals(1).format(12_345.), "12.3K");
/// assert_eq!(NumberFormat::new().currency("$").format(-1234.5), "-$1,234.50");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NumberFormat {
    min_decimals: Option<usize>,
    max_decimals: Option<usize>,
    unit: Unit,
    compact: bool,
    truncate: bool,
    signed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Unit {
    #[default]
    None,
    Currency(&'static str),
    Percent,
}

impl NumberFormat {
    /// Commas between thousands, and up to three decimals.
    pub const fn new() -> Self {
        Self {
            min_decimals: None,
            max_decimals: None,
            unit: Unit::None,
            compact: false,
            truncate: false,
            signed: false,
        }
    }

    /// Always this many decimals.
    pub const fn decimals(self, decimals: usize) -> Self {
        self.min_decimals(decimals).max_decimals(decimals)
    }

    /// `minimumFractionDigits`: fills up with zeros.
    pub const fn min_decimals(mut self, decimals: usize) -> Self {
        self.min_decimals = Some(decimals);
        self
    }

    /// `maximumFractionDigits`: rounds halves away from zero.
    pub const fn max_decimals(mut self, decimals: usize) -> Self {
        self.max_decimals = Some(decimals);
        self
    }

    /// `notation: "compact"`: 1.2K, 3.4M, 5.6B and 7.8T. Keeps two digits unless told how many
    /// decimals to keep.
    pub const fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// `style: "currency"`, with the symbol to write before the number. Two decimals by default.
    pub const fn currency(mut self, symbol: &'static str) -> Self {
        self.unit = Unit::Currency(symbol);
        self
    }

    /// `style: "percent"`: 0.12 is 12%.
    pub const fn percent(mut self) -> Self {
        self.unit = Unit::Percent;
        self
    }

    /// `roundingMode: "trunc"`: drops the decimals that don't fit.
    pub const fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    /// `signDisplay: "exceptZero"`: a plus sign on numbers above zero, and no sign on zero.
    pub const fn signed(mut self) -> Self {
        self.signed = true;
        self
    }

    /// The number as text. `NaN` and infinity come out as `NaN` and `∞`.
    pub fn format(&self, value: f64) -> String {
        if value.is_nan() {
            return self.dress("", "NaN", "");
        }
        let (body, suffix, zero) = if value.is_infinite() {
            ("∞".to_string(), "", false)
        } else {
            self.body(value.abs())
        };
        // Like JavaScript, this keeps the sign of something that rounds to zero.
        let sign = match (value.is_sign_negative(), self.signed) {
            (_, true) if zero => "",
            (true, _) => "-",
            (false, true) => "+",
            (false, false) => "",
        };
        self.dress(sign, &body, suffix)
    }

    fn dress(&self, sign: &str, body: &str, suffix: &str) -> String {
        let (before, after) = match self.unit {
            Unit::None => ("", ""),
            Unit::Currency(symbol) => (symbol, ""),
            Unit::Percent => ("", "%"),
        };
        format!("{sign}{before}{body}{suffix}{after}")
    }

    /// The digits, the letter of a compact number, and whether it all came to zero.
    fn body(&self, value: f64) -> (String, &'static str, bool) {
        // JavaScript rounds the shortest decimal that means this number, which Rust prints.
        let mut number = Decimal::new(&value.to_string());
        if self.unit == Unit::Percent {
            number.scale(2);
        }
        let (min, max) = match self.unit {
            _ if self.compact => (0, 0),
            Unit::None => (0, 3),
            Unit::Currency(_) => (2, 2),
            Unit::Percent => (0, 0),
        };
        let (min, max) = match (self.min_decimals, self.max_decimals) {
            (Some(min), Some(max)) => (min, max.max(min)),
            (Some(min), None) => (min, max.max(min)),
            (None, Some(max)) => (min.min(max), max),
            (None, None) => (min, max),
        };
        let mut suffix = "";
        if self.compact {
            const SUFFIXES: [&str; 5] = ["", "K", "M", "B", "T"];
            let two_digits = self.min_decimals.is_none() && self.max_decimals.is_none();
            let mut group = (number.magnitude().saturating_sub(1).max(0) / 3).min(4);
            number.scale(-3 * group);
            let max = if two_digits {
                2i32.saturating_sub(number.magnitude()).max(0) as usize
            } else {
                max
            };
            number.round(max, self.truncate);
            // 999.96 thousand rounds to a million.
            if group < 4 && number.magnitude() > 3 {
                group += 1;
                number.scale(-3);
            }
            suffix = SUFFIXES[group as usize];
        } else {
            number.round(max, self.truncate);
        }
        // Compact numbers have no comma in 1000T.
        let grouped_from = if self.compact { 5 } else { 4 };
        (
            number.write(min, Some(grouped_from)),
            suffix,
            number.magnitude() == i32::MIN,
        )
    }
}

/// JavaScript's `value.toFixed(decimals)`.
pub fn to_fixed(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return match value {
            f64::INFINITY => "Infinity",
            f64::NEG_INFINITY => "-Infinity",
            _ => "NaN",
        }
        .to_string();
    }
    // Unlike `Intl` this rounds the exact value of the number, so it needs more of its digits.
    // Rust would round halves to even.
    let exact = format!("{:.*}", decimals + 40, value.abs());
    let mut number = Decimal::new(&exact);
    number.round(decimals, false);
    let sign = if value < 0. { "-" } else { "" };
    format!("{sign}{}", number.write(decimals, None))
}

/// A number as digits, `whole` of which are before the point.
struct Decimal {
    digits: Vec<u8>,
    whole: usize,
}

impl Decimal {
    /// From digits with or without a point.
    fn new(text: &str) -> Self {
        let whole = text.find('.').unwrap_or(text.len());
        Self {
            digits: text.bytes().filter(|byte| *byte != b'.').collect(),
            whole,
        }
    }

    /// How many digits there are before the point, or minus how many zeros follow it.
    /// `i32::MIN` for zero.
    fn magnitude(&self) -> i32 {
        match self.digits.iter().position(|digit| *digit != b'0') {
            Some(first) => self.whole as i32 - first as i32,
            None => i32::MIN,
        }
    }

    /// Multiplies by ten to the `power`.
    fn scale(&mut self, power: i32) {
        let shift = power.unsigned_abs() as usize;
        if power < 0 {
            self.digits.splice(0..0, std::iter::repeat_n(b'0', shift));
        } else {
            self.whole += shift;
            self.digits.resize(self.digits.len().max(self.whole), b'0');
        }
    }

    fn round(&mut self, decimals: usize, truncate: bool) {
        let kept = self.whole + decimals;
        let up = !truncate && self.digits.get(kept).is_some_and(|digit| *digit >= b'5');
        self.digits.truncate(kept);
        if !up {
            return;
        }
        for digit in self.digits.iter_mut().rev() {
            if *digit < b'9' {
                *digit += 1;
                return;
            }
            *digit = b'0';
        }
        self.digits.insert(0, b'1');
        self.whole += 1;
    }

    /// With at least `min` decimals, and commas if there are `grouped_from` digits before the
    /// point.
    fn write(&self, min: usize, grouped_from: Option<usize>) -> String {
        let (whole, fraction) = self.digits.split_at(self.whole);
        let skip = whole.iter().take_while(|digit| **digit == b'0').count();
        let whole = &whole[skip.min(whole.len().saturating_sub(1))..];
        let grouped = grouped_from.is_some_and(|from| whole.len() >= from);
        let mut out = String::new();
        for (nth, digit) in whole.iter().enumerate() {
            if grouped && nth > 0 && (whole.len() - nth).is_multiple_of(3) {
                out.push(',');
            }
            out.push(char::from(*digit));
        }
        let used = fraction.iter().rposition(|digit| *digit != b'0');
        let decimals = used.map_or(0, |last| last + 1).max(min);
        if decimals > 0 {
            out.push('.');
            out.extend((0..decimals).map(|i| char::from(*fraction.get(i).unwrap_or(&b'0'))));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every expected text here was printed by V8.
    fn check(format: NumberFormat, cases: &[(f64, &str)]) {
        for (value, expected) in cases {
            assert_eq!(format.format(*value), *expected, "{value} as {format:?}");
        }
    }

    #[test]
    fn plain_numbers() {
        check(
            NumberFormat::new(),
            &[
                (0., "0"),
                (-0., "-0"),
                (999., "999"),
                (1234.5678, "1,234.568"),
                (999999.9995, "1,000,000"),
                (-1234.5, "-1,234.5"),
                (0.0005, "0.001"),
                (0.0015, "0.002"),
                (1.0005, "1.001"),
                (-0.0001, "-0"),
                (1e21, "1,000,000,000,000,000,000,000"),
                (f64::NAN, "NaN"),
                (f64::NEG_INFINITY, "-∞"),
            ],
        );
    }

    #[test]
    fn decimals_round_away_from_zero() {
        check(
            NumberFormat::new().max_decimals(2),
            &[(1.005, "1.01"), (2.675, "2.68"), (8.345, "8.35")],
        );
        check(
            NumberFormat::new().max_decimals(0),
            &[(0.5, "1"), (2.5, "3"), (-2.5, "-3")],
        );
        check(
            NumberFormat::new().decimals(2),
            &[(0.1 + 0.2, "0.30"), (1e15, "1,000,000,000,000,000.00")],
        );
    }

    #[test]
    fn compact_numbers() {
        let one = NumberFormat::new().compact().max_decimals(1);
        check(
            one,
            &[
                (0., "0"),
                (0.05, "0.1"),
                (12.34, "12.3"),
                (999., "999"),
                (999.95, "1K"),
                (1234., "1.2K"),
                (-1234., "-1.2K"),
                (999_949., "999.9K"),
                (999_950., "1M"),
                (1.25e6, "1.3M"),
                (1e9, "1B"),
                (1.5e13, "15T"),
                (1e15, "1000T"),
                (1e16, "10,000T"),
            ],
        );
        check(
            one.truncate(),
            &[(1999., "1.9K"), (999_999., "999.9K"), (1.29e6, "1.2M")],
        );
        check(
            NumberFormat::new().compact(),
            &[
                (0.123, "0.12"),
                (1.25, "1.3"),
                (99.6, "100"),
                (12345., "12K"),
                (123_456., "123K"),
                (999_999., "1M"),
                (1.2e17, "120,000T"),
            ],
        );
    }

    #[test]
    fn units_and_signs() {
        let dollars = NumberFormat::new().currency("$");
        check(
            dollars,
            &[(1234.5, "$1,234.50"), (-0.5, "-$0.50"), (-0.001, "-$0.00")],
        );
        check(
            dollars.max_decimals(0),
            &[(-1234.5, "-$1,235"), (12.5, "$13")],
        );
        check(
            NumberFormat::new().percent().max_decimals(1),
            &[(0.1234, "12.3%"), (-1.5, "-150%")],
        );
        check(
            NumberFormat::new().signed().max_decimals(2),
            &[(1.234, "+1.23"), (-2., "-2"), (0.001, "0"), (-0.001, "0")],
        );
    }

    #[test]
    fn fixed_decimals_round_the_exact_value() {
        for (value, decimals, expected) in [
            (1.005, 2, "1.00"),
            (1.45, 1, "1.4"),
            (1.255, 2, "1.25"),
            (2.5, 0, "3"),
            (0.5, 0, "1"),
            (-0.5, 0, "-1"),
            (-0.001, 2, "-0.00"),
            (-0., 1, "0.0"),
            (1234.5, 2, "1234.50"),
            (f64::NAN, 2, "NaN"),
        ] {
            assert_eq!(to_fixed(value, decimals), expected, "{value}");
        }
    }

    #[test]
    fn rounding_like_math_round() {
        for (value, expected) in [
            (2.5, 3.),
            (-2.5, -2.),
            (-2.6, -3.),
            (0.499_999_999_999_999_94, 0.),
        ] {
            assert_eq!(round(value), expected);
        }
    }
}
