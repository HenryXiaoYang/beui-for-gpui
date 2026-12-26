//! Colors the way CSS mixes them.

use gpui::{Hsla, Rgba};

/// A CSS `oklch()` color, with lightness from 0 to 1 and the hue in degrees.
pub fn oklch(lightness: f32, chroma: f32, hue: f32) -> Rgba {
    let (sin, cos) = hue.to_radians().sin_cos();
    from_oklab([lightness, chroma * cos, chroma * sin], 1.)
}

/// CSS `color-mix(in oklab, a, b)` where `t` is how much of `b` there is. It is also how CSS
/// transitions move between two of beUI's colors.
pub fn mix(a: impl Into<Hsla>, b: impl Into<Hsla>, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(a.into()), Rgba::from(b.into()));
    let alpha = a.a + (b.a - a.a) * t;
    if alpha <= 0. {
        return Rgba { a: 0., ..b }.into();
    }
    let (from, to) = (oklab(a), oklab(b));
    let channel = |i: usize| (from[i] * a.a * (1. - t) + to[i] * b.a * t) / alpha;
    from_oklab([channel(0), channel(1), channel(2)], alpha).into()
}

/// `color` no lighter than `lightness`, from 0 to 1, for text on a light background: CSS
/// `oklch(from color min(l, lightness) c h)`.
pub fn cap_lightness(color: impl Into<Hsla>, lightness: f32) -> Hsla {
    let color = Rgba::from(color.into());
    let [l, a, b] = oklab(color);
    from_oklab([l.min(lightness), a, b], color.a).into()
}

/// How a CSS transition mixes two colors. Browsers do it in plain sRGB if the stylesheet has both in
/// the older notations, and in Oklab otherwise.
// shortcut: goes by the values beUI's stylesheet writes as hex or rgb(), so an app's own theme
// colors mix in Oklab; let `Theme` say it if someone sees the difference.
pub(crate) fn transition(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let older = |color: Rgba| {
        let [r, g, b] = [color.r, color.g, color.b].map(|c| (c * 255.).round() as u8);
        // `transparent` is black.
        if color.a == 0. {
            return [r, g, b] == [0; 3];
        }
        r == g
            && g == b
            && matches!(r, 0x15 | 0x17 | 0x1c | 0xf5 | 0xfa | 0xff)
            && (color.a == 1. || r == 0xff)
    };
    let (from, to) = (Rgba::from(a), Rgba::from(b));
    if !older(from) || !older(to) {
        return mix(a, b, t);
    }
    let alpha = from.a + (to.a - from.a) * t;
    if alpha <= 0. {
        return Rgba { a: 0., ..to }.into();
    }
    let channel = |a: f32, b: f32| (a * from.a * (1. - t) + b * to.a * t) / alpha;
    Rgba {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a: alpha,
    }
    .into()
}

/// `color` at a fraction of its own opacity, like Tailwind's `bg-foreground/10`.
pub fn alpha(color: impl Into<Hsla>, fraction: f32) -> Hsla {
    color.into().opacity(fraction)
}

fn oklab(color: Rgba) -> [f32; 3] {
    let [r, g, b] = [color.r, color.g, color.b].map(|v| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// Clips each channel to sRGB, as Chromium does.
fn from_oklab([lightness, a, b]: [f32; 3], alpha: f32) -> Rgba {
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let [r, g, b] = [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
    .map(|v| {
        let v = v.clamp(0., 1.);
        if v <= 0.003_130_8 {
            12.92 * v
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        }
    });
    Rgba { r, g, b, a: alpha }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capping_only_darkens() {
        let near = |a: Hsla, b: Hsla| (Rgba::from(a).g - Rgba::from(b).g).abs() < 1e-3;
        let green = Hsla::from(oklch(0.7, 0.1, 160.));
        assert!(near(
            cap_lightness(green, 0.5),
            oklch(0.5, 0.1, 160.).into()
        ));
        assert!(near(cap_lightness(green, 0.8), green));
    }

    /// 80ms into beUI's 200ms transition from its dark primary to its dark background, read from
    /// Chrome.
    #[test]
    fn colors_written_as_hex_change_in_srgb() {
        let gray = |level: u32| Hsla::from(gpui::rgb(level * 0x010101));
        let t = crate::motion::Ease::TAILWIND.at(0.4);
        let red = |color: Hsla| (Rgba::from(color).r * 255.).round();
        assert_eq!(red(transition(gray(0xf5), gray(0x15), t)), 108.);
        assert_eq!(red(mix(gray(0xf5), gray(0x15), t)), 98.);
    }
    use gpui::rgb;

    fn bytes(color: impl Into<Hsla>) -> [u8; 3] {
        let c = Rgba::from(color.into());
        [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8)
    }

    #[test]
    fn oklch_matches_chromium() {
        assert_eq!(bytes(oklch(0.99, 0., 0.)), [252, 252, 252]);
        assert_eq!(bytes(oklch(0.15, 0., 0.)), [11, 11, 11]);
        assert_eq!(bytes(oklch(0.5, 0., 0.)), [99, 99, 99]);
    }

    #[test]
    fn mix_ends_at_its_inputs() {
        for color in [0xe11d48, 0x2563eb, 0x000000, 0xffffff] {
            assert_eq!(bytes(mix(rgb(color), rgb(0x336699), 0.)), bytes(rgb(color)));
            assert_eq!(bytes(mix(rgb(0x336699), rgb(color), 1.)), bytes(rgb(color)));
        }
    }

    /// Fading in from transparent must not darken on the way.
    #[test]
    fn mixing_with_transparent_keeps_the_color() {
        let half = mix(gpui::transparent_black(), rgb(0xe11d48), 0.5);
        assert_eq!(bytes(half), [0xe1, 0x1d, 0x48]);
        assert!((half.a - 0.5).abs() < 1e-6);
    }
}
