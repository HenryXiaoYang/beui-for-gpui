//! Amounts and addresses, read and written as beUI does.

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

/// What an amount field keeps of `input`: its digits and the first dot.
pub(super) fn sanitize(input: &str) -> String {
    let mut dotted = false;
    pointed(input)
        .chars()
        .filter(|c| c.is_ascii_digit() || (*c == '.' && !std::mem::replace(&mut dotted, true)))
        .collect()
}

/// The number a field holds. A field without one, such as a lone dot, holds nothing.
pub(super) fn parse(input: &str) -> f64 {
    input.parse().unwrap_or(0.)
}

/// `value` with thousands separators and at most `decimals` decimals, or 2 from 1000 up. Halves
/// are rounded away from zero on the shortest decimal that reads back as `value`, not on its
/// binary expansion, so 1.005 becomes 1.01. That is `toLocaleString` in English.
pub(super) fn format(value: f64, decimals: usize) -> String {
    if !value.is_finite() || value == 0. {
        return "0".into();
    }
    let decimals = if value >= 1000. { 2 } else { decimals };
    let shortest = value.abs().to_string();
    let (whole, fraction) = shortest.split_once('.').unwrap_or((&shortest, ""));
    let kept = &fraction[..fraction.len().min(decimals)];
    let mut digits: Vec<u8> = whole.bytes().chain(kept.bytes()).collect();
    if fraction
        .as_bytes()
        .get(decimals)
        .is_some_and(|d| *d >= b'5')
    {
        let nines = digits.iter().rev().take_while(|d| **d == b'9').count();
        let carry = digits.len() - nines;
        digits[carry..].fill(b'0');
        match carry.checked_sub(1) {
            Some(at) => digits[at] += 1,
            None => digits.insert(0, b'1'),
        }
    }
    let whole = digits.len() - kept.len();
    let mut text = String::from(if value < 0. { "-" } else { "" });
    for (at, digit) in digits[..whole].iter().enumerate() {
        if at > 0 && (whole - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(*digit as char);
    }
    let fraction = String::from_utf8_lossy(&digits[whole..]);
    let fraction = fraction.trim_end_matches('0');
    if !fraction.is_empty() {
        text.push('.');
        text.push_str(fraction);
    }
    text
}

pub(super) fn is_address(input: &str) -> bool {
    let hex = input.strip_prefix("0x").is_some_and(|digits| {
        digits.len() == 40 && digits.bytes().all(|digit| digit.is_ascii_hexdigit())
    });
    let named = [".eth", ".sol", ".bnb"]
        .iter()
        .any(|end| input.ends_with(end));
    hex || (named && input.encode_utf16().count() > 5)
}

/// The two ends of a hexadecimal address. Names stay whole.
pub(super) fn truncate(address: &str) -> String {
    let characters: Vec<char> = address.chars().collect();
    if !address.starts_with("0x") || characters.len() != 42 {
        return address.into();
    }
    let part = |range: std::ops::Range<usize>| characters[range].iter().collect::<String>();
    format!("{}...{}", part(0..6), part(38..42))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_like_beui() {
        for (input, kept) in [
            ("", ""),
            (".", "."),
            ("..", "."),
            ("1.2.3", "1.23"),
            ("1,234.5", "1234.5"),
            ("-1e5 ETH", "15"),
            ("007.10", "007.10"),
            ("\u{0661}2", "2"),
        ] {
            assert_eq!(sanitize(input), kept, "{input}");
        }
    }

    #[test]
    fn takes_a_comma_for_what_it_is() {
        for (input, kept) in [
            ("1,", "1."),
            ("1,5", "1.5"),
            ("0,125", "0.125"),
            ("€ 0,125", "0.125"),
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
            ("1.", 1.),
            (".5", 0.5),
            ("00.5", 0.5),
            ("1e-7", 1e-7),
            ("3,142", 0.),
            ("0.000000000000000001", 1e-18),
            ("123456789012345678901234567890", 1.234_567_890_123_456_8e29),
        ] {
            assert_eq!(parse(input), value, "{input}");
        }
        assert_eq!(parse(&"9".repeat(400)), f64::INFINITY);
    }

    /// The expected texts are Chrome's.
    #[test]
    fn formats_like_to_locale_string() {
        for (value, six, two) in [
            (0., "0", "0"),
            (1.005, "1.005", "1.01"),
            (2.675, "2.675", "2.68"),
            (0.1 + 0.2, "0.3", "0.3"),
            (0.125, "0.125", "0.13"),
            (1e-7, "0", "0"),
            (4.9e-7, "0", "0"),
            (5e-7, "0.000001", "0"),
            (2.5e-6, "0.000003", "0"),
            (1.000_000_5, "1.000001", "1"),
            (999.999_999, "999.999999", "1,000"),
            (999.999_999_6, "1,000", "1,000"),
            (1000., "1,000", "1,000"),
            (1_234_567.895, "1,234,567.9", "1,234,567.9"),
            (
                1e15 + 0.5,
                "1,000,000,000,000,000.5",
                "1,000,000,000,000,000.5",
            ),
            (
                123_456_789_012_345_680.,
                "123,456,789,012,345,680",
                "123,456,789,012,345,680",
            ),
            (
                1e21,
                "1,000,000,000,000,000,000,000",
                "1,000,000,000,000,000,000,000",
            ),
            (3142. / 168., "18.702381", "18.7"),
            (-3., "-3", "-3"),
            (-1e-9, "-0", "-0"),
            (f64::INFINITY, "0", "0"),
            (f64::NAN, "0", "0"),
        ] {
            assert_eq!(format(value, 6), six, "{value}");
            assert_eq!(format(value, 2), two, "{value}");
        }
    }

    #[test]
    fn knows_addresses() {
        let hex = "0x52908400098527886E0F7030069857D2E4169EE7";
        assert!(is_address(hex));
        assert_eq!(truncate(hex), "0x5290...9EE7");
        assert!(!is_address(&hex[..41]));
        assert!(!is_address(&hex.replace('5', "g")));
        assert!(is_address("ab.eth") && is_address("\u{e9}\u{e9}.sol"));
        assert!(!is_address("a.eth") && !is_address("name.com") && !is_address(""));
        assert_eq!(truncate("name.eth"), "name.eth");
    }
}
