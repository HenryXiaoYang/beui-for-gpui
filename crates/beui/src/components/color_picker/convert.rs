//! Conversions between hex, RGB, HSV and HSL: `lib/color.ts`.

use gpui::{Hsla, SharedString};

/// A color as the picker keeps it. Hue is 0 to 360, saturation and value 0 to 100, alpha 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsva {
    /// Hue in degrees, from 0 to 360: 0 is red, 120 green and 240 blue.
    pub h: f64,
    /// Saturation in percent, from 0 for grey to 100.
    pub s: f64,
    /// Value, also called brightness, in percent, from 0 for black to 100.
    pub v: f64,
    /// Alpha, from 0 for clear to 1 for opaque. Not a percentage, unlike `s` and `v`.
    pub a: f64,
}

/// Channels from 0 to 255, alpha from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    /// Red, from 0 to 255.
    pub r: f64,
    /// Green, from 0 to 255.
    pub g: f64,
    /// Blue, from 0 to 255.
    pub b: f64,
    /// Alpha, from 0 for clear to 1 for opaque.
    pub a: f64,
}

pub(super) const BLACK: Rgba = Rgba {
    r: 0.,
    g: 0.,
    b: 0.,
    a: 1.,
};

impl From<Rgba> for Hsla {
    fn from(color: Rgba) -> Self {
        let [r, g, b, a] = color.unit();
        gpui::Rgba { r, g, b, a }.into()
    }
}

impl Rgba {
    /// All four from 0 to 1.
    pub(super) fn unit(self) -> [f32; 4] {
        [self.r / 255., self.g / 255., self.b / 255., self.a].map(|channel| channel as f32)
    }
}

/// Converts a color to RGB, with the channels rounded to whole numbers.
pub fn hsva_to_rgba(Hsva { h, s, v, a }: Hsva) -> Rgba {
    let (s, v) = (s / 100., v / 100.);
    let channel = |n: f64| {
        let k = (n + h / 60.) % 6.;
        let value = v - v * s * k.min(4. - k).clamp(0., 1.);
        (value * 255.).round()
    };
    Rgba {
        r: channel(5.),
        g: channel(3.),
        b: channel(1.),
        a,
    }
}

/// Converts a color to HSV. `previous` keeps the hue of greys and the saturation of black, which
/// RGB can't carry; without it they are 0.
pub fn rgba_to_hsva(Rgba { r, g, b, a }: Rgba, previous: Option<Hsva>) -> Hsva {
    let (r, g, b) = (r / 255., g / 255., b / 255.);
    let max = r.max(g).max(b);
    let range = max - r.min(g).min(b);
    let h = if range == 0. {
        previous.map_or(0., |previous| previous.h)
    } else {
        let sixth = if max == r {
            (g - b) / range % 6.
        } else if max == g {
            (b - r) / range + 2.
        } else {
            (r - g) / range + 4.
        };
        (sixth * 60. + 360.) % 360.
    };
    let s = if max == 0. {
        previous.map_or(0., |previous| previous.s)
    } else {
        range / max * 100.
    };
    Hsva {
        h,
        s,
        v: max * 100.,
        a,
    }
}

/// Reads `#rgb`, `#rgba`, `#rrggbb` and `#rrggbbaa`, with or without the `#`. `None` for anything
/// else.
pub fn parse_hex(input: &str) -> Option<Rgba> {
    let hex = input.trim();
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    let digits: Vec<u32> = hex.chars().map(|c| c.to_digit(16)).collect::<Option<_>>()?;
    let channels: Vec<f64> = match digits.len() {
        3 | 4 => digits.iter().map(|digit| f64::from(digit * 17)).collect(),
        6 | 8 => digits
            .chunks(2)
            .map(|pair| f64::from(pair[0] * 16 + pair[1]))
            .collect(),
        _ => return None,
    };
    let alpha = channels
        .get(3)
        .map_or(1., |a| (a / 255. * 100.).round() / 100.);
    Some(Rgba {
        r: channels[0],
        g: channels[1],
        b: channels[2],
        a: alpha,
    })
}

/// Lowercase `#rrggbb`, or `#rrggbbaa` when the color is translucent.
pub fn format_hex(Rgba { r, g, b, a }: Rgba) -> SharedString {
    let byte = |n: f64| n.round() as u8;
    let mut hex = format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b));
    if a < 1. {
        hex += &format!("{:02x}", byte(a * 255.));
    }
    hex.into()
}

/// Hue, saturation and lightness, in the units of [`Hsva`].
pub(super) fn hsv_to_hsl(Hsva { h, s, v, .. }: Hsva) -> [f64; 3] {
    let (s, v) = (s / 100., v / 100.);
    let l = v * (1. - s / 2.);
    let sl = if l == 0. || l == 1. {
        0.
    } else {
        (v - l) / l.min(1. - l)
    };
    [h, sl * 100., l * 100.]
}

/// Keeps the saturation and alpha of `previous` where lightness 0 loses them.
pub(super) fn hsl_to_hsv([h, s, l]: [f64; 3], previous: Hsva) -> Hsva {
    let (s, l) = (s / 100., l / 100.);
    let v = l + s * l.min(1. - l);
    let s = if v == 0. {
        previous.s
    } else {
        2. * (1. - l / v) * 100.
    };
    Hsva {
        h,
        s,
        v: v * 100.,
        a: previous.a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(r: f64, g: f64, b: f64, a: f64) -> Rgba {
        Rgba { r, g, b, a }
    }

    #[test]
    fn hex_is_read_in_all_forms() {
        assert_eq!(parse_hex("#3478f6"), Some(rgb(52., 120., 246., 1.)));
        assert_eq!(parse_hex(" ABC "), Some(rgb(170., 187., 204., 1.)));
        assert_eq!(parse_hex("#0f08"), Some(rgb(0., 255., 0., 0.53)));
        assert_eq!(parse_hex("00000080"), Some(rgb(0., 0., 0., 0.5)));
        for bad in [
            "", "#", "12", "12345", "1234567", "ggg", "##123", "+12", "é1",
        ] {
            assert_eq!(parse_hex(bad), None, "{bad}");
        }
    }

    #[test]
    fn hex_is_written_with_alpha_only_when_translucent() {
        assert_eq!(format_hex(rgb(52., 120., 246., 1.)), "#3478f6");
        assert_eq!(format_hex(rgb(0., 0., 0., 0.5)), "#00000080");
        assert_eq!(format_hex(rgb(255., 1., 0., 0.)), "#ff010000");
    }

    #[test]
    fn every_hex_survives_the_trip_through_hsv_and_hsl() {
        for color in (0..0x100_0000u32).step_by(4_099) {
            let hex = format!("#{color:06x}");
            let hsva = rgba_to_hsva(parse_hex(&hex).unwrap(), None);
            assert_eq!(format_hex(hsva_to_rgba(hsva)), hex.as_str());
            let back = hsl_to_hsv(hsv_to_hsl(hsva), hsva);
            assert_eq!(format_hex(hsva_to_rgba(back)), hex.as_str());
        }
    }

    #[test]
    fn known_colors_convert() {
        let hsva = |h, s, v| Hsva { h, s, v, a: 1. };
        assert_eq!(
            rgba_to_hsva(rgb(255., 0., 255., 1.), None),
            hsva(300., 100., 100.)
        );
        assert_eq!(hsva_to_rgba(hsva(120., 50., 50.)), rgb(64., 128., 64., 1.));
        assert_eq!(hsva_to_rgba(hsva(360., 100., 100.)), rgb(255., 0., 0., 1.));
        assert_eq!(hsv_to_hsl(hsva(0., 0., 100.)), [0., 0., 100.]);
        assert_eq!(hsv_to_hsl(hsva(210., 100., 100.)), [210., 100., 50.]);
    }

    #[test]
    fn greys_keep_the_hue_and_black_the_saturation() {
        let blue = rgba_to_hsva(rgb(0., 0., 255., 1.), None);
        let grey = rgba_to_hsva(rgb(9., 9., 9., 1.), Some(blue));
        assert_eq!((grey.h, grey.s), (240., 0.));
        let black = rgba_to_hsva(BLACK, Some(blue));
        assert_eq!((black.h, black.s, black.v), (240., 100., 0.));
        assert_eq!(hsl_to_hsv([240., 50., 0.], blue).s, 100.);
    }
}
