//! How seats and the people in them are drawn.

use super::{
    SeatType,
    cabin::{SEAT_D, SEAT_W},
    plane::{Item, Rect},
};
use crate::{Theme, color::oklch, prelude::*};
use gpui::{BoxShadow, RenderImage, Rgba, black};
use std::{collections::HashMap, sync::Arc};

/// Seatback height, and how far a head peeks over it.
pub(super) const BACK_H: f32 = 46.;
pub(super) const PEEK: f32 = 19.;
pub(super) const BACK_W: f32 = SEAT_W - 2.;
pub(super) const HEAD: f32 = 25.;

/// Hair colours for travellers already seated, picked per seat so the cabin looks lived in, and
/// skin tones for their ears.
const HAIR: [u32; 6] = [0x2f2a26, 0x5b4030, 0xa7804f, 0x8f8f8f, 0x1f1f1f, 0x6e3b2a];
const SKIN: [u32; 5] = [0xe3b48f, 0xc68d64, 0x8d5a3b, 0xf0c9a8, 0x5f3a26];

/// Who a seat is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Taken {
    Free,
    Sold,
    /// By the passenger being seated.
    Mine,
    /// By another one of the booking.
    Other,
}

/// A color to mix further, as Oklab. beUI's green and orange are more vivid than sRGB can show,
/// which is lost in a [`Hsla`] and shows in the darker shades of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shade([f32; 3]);

const BLACK: Shade = Shade([0.; 3]);
const WHITE: Shade = Shade([1., 0., 0.]);

impl Shade {
    fn oklch(lightness: f32, chroma: f32, hue: f32) -> Self {
        let (sin, cos) = hue.to_radians().sin_cos();
        Self([lightness, chroma * cos, chroma * sin])
    }

    fn of(color: Hsla) -> Self {
        let color = Rgba::from(color);
        let [r, g, b] = [color.r, color.g, color.b].map(|c| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        Self([
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        ])
    }

    /// CSS `color-mix(in oklab, ..)` with this much of `other`.
    fn mix(self, other: Self, share: f32) -> Self {
        Self(std::array::from_fn(|i| {
            self.0[i] + (other.0[i] - self.0[i]) * share
        }))
    }

    pub fn color(self) -> Hsla {
        let [l, a, b] = self.0;
        oklch(l, a.hypot(b), b.atan2(a).to_degrees()).into()
    }

    /// As `0xrrggbb`.
    fn bits(self) -> u32 {
        let color = Rgba::from(self.color());
        [color.r, color.g, color.b]
            .iter()
            .fold(0, |bits, c| bits << 8 | (c * 255.).round() as u32)
    }
}

impl std::fmt::Display for Shade {
    /// As SVG writes it.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "#{:06x}", self.bits())
    }
}

pub(super) fn fabric(kind: SeatType, taken: Taken, theme: &Theme) -> Shade {
    let vivid = |color: Hsla, l, c, h| {
        // The last digits depend on whether the compiler or the computer worked them out.
        let (seen, ours) = (Rgba::from(color), oklch(l, c, h));
        let apart = [seen.r - ours.r, seen.g - ours.g, seen.b - ours.b];
        if apart.iter().all(|apart| apart.abs() < 1e-3) {
            Shade::oklch(l, c, h)
        } else {
            Shade::of(color)
        }
    };
    let foreground = Shade::of(theme.foreground);
    let (color, share) = match (taken, kind) {
        (Taken::Mine, _) => return Shade::of(theme.primary),
        (Taken::Sold, _) => (foreground, 0.11),
        (_, SeatType::Standard) => (foreground, 0.22),
        (_, SeatType::ExtraLegroom) => (vivid(theme.success, 0.7, 0.18, 155.), 0.55),
        (_, SeatType::Premium) => (vivid(theme.warning, 0.78, 0.18, 75.), 0.62),
    };
    Shade::of(theme.background).mix(color, share)
}

fn seed(id: &str) -> usize {
    let hash = |h: i32, unit: u16| h.wrapping_mul(31).wrapping_add(unit.into());
    id.encode_utf16().fold(0, hash).unsigned_abs() as usize
}

/// `blur` is that of the CSS filter, which counts half of what a CSS shadow does.
fn blurred(color: Hsla, blur: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Picture {
    Cushion(u32),
    Armrest(u32, u32),
    /// Fabric, plastic and screen colors.
    Shell([u32; 3], bool, bool),
    Head(usize, usize),
}

/// Pictures of seatbacks and heads, each drawn once however many seats show it.
#[derive(Default)]
pub(super) struct Art(HashMap<Picture, Arc<RenderImage>>);

impl Art {
    fn picture(
        &mut self,
        key: Picture,
        at: Rect,
        svg: impl FnOnce() -> String,
        cx: &App,
    ) -> Option<Item> {
        let image = match self.0.get(&key) {
            Some(image) => image.clone(),
            None => {
                let svg = svg();
                let image = cx.svg_renderer().render_single_frame(svg.as_bytes(), 1.);
                let image = image.ok()?;
                self.0.insert(key, image.clone());
                image
            }
        };
        Some(Item::Picture(at, at, image))
    }

    /// What lies on the floor at `x`, `y`: the shadow the seat casts and its cushion with a stitched
    /// seam.
    pub fn cushion(&mut self, x: f32, y: f32, fabric: Shade, cx: &App) -> [Option<Item>; 2] {
        let shadow = blurred(alpha(black(), 0.3), 3.);
        let shadow = Item::Shadow([x + 2., y + 6., SEAT_W - 4., SEAT_D - 3.], 10., shadow);
        let at = [x + 5., y + 3., SEAT_W - 10., SEAT_D - 5.];
        let key = Picture::Cushion(fabric.bits());
        [
            Some(shadow),
            self.picture(key, at, || cushion_svg(fabric), cx),
        ]
    }

    /// An armrest from `top` to `bottom`: a padded top and a darker cap at the front.
    pub fn armrest(&mut self, x: f32, top: f32, bottom: f32, cx: &App) -> [Option<Item>; 2] {
        let theme = *cx.theme();
        let key = [theme.foreground, theme.background].map(|color| Shade::of(color).bits());
        let key = Picture::Armrest(key[0], key[1]);
        let at = [x, top, 6., bottom - top];
        let shadow = BoxShadow {
            offset: point(px(0.), px(2.)),
            ..blurred(alpha(black(), 0.3), 1.5)
        };
        [
            Some(Item::Shadow(at, 3., shadow)),
            self.picture(key, at, || armrest_svg(&theme), cx),
        ]
    }

    /// The seatback seen from behind. The upholstered backrest, in the seat's colour, rises above
    /// a moulded shell and ends in a winged headrest with its cover. The shell carries the
    /// seatback screen, which is lit for the seat you picked, a stowed tray table with its latch
    /// and the seat pocket.
    pub fn shell(
        &mut self,
        [x, y]: [f32; 2],
        fabric: Shade,
        premium: bool,
        lit: bool,
        cx: &App,
    ) -> Option<Item> {
        let theme = *cx.theme();
        let plastic = Shade::of(theme.background).mix(fabric, 0.38);
        let screen = lit.then(|| Shade::of(theme.primary));
        let bits = [fabric, plastic, screen.unwrap_or(BLACK)].map(Shade::bits);
        let key = Picture::Shell(bits, premium, lit);
        let svg = || shell_svg(fabric, plastic, screen, premium);
        self.picture(key, [x, y, BACK_W, BACK_H], svg, cx)
    }

    /// A traveller already seated, seen from behind: hair and a little of each ear.
    pub fn stranger(&mut self, [x, y]: [f32; 2], seat: &str, cx: &App) -> Option<Item> {
        let seed = seed(seat);
        let (hair, skin) = (seed % HAIR.len(), (seed >> 3) % SKIN.len());
        let svg = || {
            let [hair, skin] = [HAIR[hair], SKIN[skin]].map(|color| Shade::of(rgb(color).into()));
            head_svg(hair, skin)
        };
        self.picture(Picture::Head(hair, skin), [x, y, HEAD + 6., HEAD], svg, cx)
    }
}

/// The stops of a gradient through `colors`. CSS mixes these colors in Oklab and SVG in sRGB, so it
/// gets some in between.
fn oklab_stops(colors: &[(f32, Shade)]) -> String {
    const BETWEEN: usize = 8;
    let pairs = colors.windows(2).flat_map(|pair| {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        (0..=BETWEEN).map(move |i| {
            let t = i as f32 / BETWEEN as f32;
            (from + (to - from) * t, a.mix(b, t))
        })
    });
    pairs
        .map(|(at, color)| format!(r#"<stop offset="{at}" stop-color="{}"/>"#, color))
        .collect()
}

fn cushion_svg(fabric: Shade) -> String {
    let stops = oklab_stops(&[
        (0., fabric.mix(WHITE, 0.22)),
        (0.6, fabric),
        (1., fabric.mix(BLACK, 0.18)),
    ]);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="47" viewBox="0 0 48 47">
        <defs><linearGradient id="cloth" x1="0" y1="0" x2="0" y2="1">{stops}</linearGradient></defs>
        <rect width="48" height="47" rx="10" fill="url(#cloth)"/>
        <rect x="4" y="18" width="40" height="1" fill="black" fill-opacity="0.15"/>
        <rect x="4" y="2" width="40" height="1" fill="white" fill-opacity="0.4"/>
        </svg>"##
    )
}

fn armrest_svg(theme: &Theme) -> String {
    let tone = |share| Shade::of(theme.background).mix(Shade::of(theme.foreground), share);
    let stops = oklab_stops(&[(0., tone(0.34)), (0.5, tone(0.52)), (1., tone(0.3))]);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="6" height="45" viewBox="0 0 6 45" preserveAspectRatio="none">
        <defs><linearGradient id="pad" x1="0" y1="0" x2="1" y2="0">{stops}</linearGradient></defs>
        <rect width="6" height="45" rx="3" fill="url(#pad)"/>
        <rect width="6" height="9" rx="3" fill="black" fill-opacity="0.35"/>
        </svg>"##
    )
}

fn shell_svg(fabric: Shade, plastic: Shade, lit: Option<Shade>, premium: bool) -> String {
    let gradient = |id: &str, stops: &[(f32, Shade)]| {
        let stops: String = stops
            .iter()
            .map(|(at, color)| format!(r#"<stop offset="{at}" stop-color="{}"/>"#, color))
            .collect();
        format!(r#"<linearGradient id="{id}" x1="0" y1="0" x2="0" y2="1">{stops}</linearGradient>"#)
    };
    let cloth = gradient(
        "fabric",
        &[
            (0., fabric.mix(WHITE, 0.25)),
            (0.3, fabric),
            (1., fabric.mix(BLACK, 0.38)),
        ],
    );
    let moulded = gradient(
        "shell",
        &[
            (0., plastic.mix(WHITE, 0.14)),
            (1., plastic.mix(BLACK, 0.22)),
        ],
    );
    let headrest = fabric.mix(WHITE, 0.12);
    let cover = if premium { 0.92 } else { 0.55 };
    let screen = match lit {
        Some(color) => format!(
            r#"<rect x="19" y="17.4" width="18" height="10.2" rx="1.4" fill="{}"/>
            <rect x="19" y="17.4" width="18" height="4" rx="1.4" fill="white" fill-opacity="0.25"/>"#,
            color
        ),
        None => r##"<rect x="19" y="17.4" width="18" height="10.2" rx="1.4" fill="#0a0c10"/>
            <path d="M22 27.2 L29.5 17.8 L32.5 17.8 L25 27.2 Z" fill="white" fill-opacity="0.09"/>"##
            .to_string(),
    };
    const BACKREST: &str = "M3.5 46 L2 13 C2 4.5 7.5 1 15 1 L41 1 C48.5 1 54 4.5 54 13 L52.5 46 Z";
    const SHELL: &str = "M6 46 L5 18 C5 14.5 7.5 13 11 13 L45 13 C48.5 13 51 14.5 51 18 L50 46 Z";
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="56" height="46" viewBox="0 0 56 46">
        <defs>{cloth}{moulded}
        <linearGradient id="side" x1="0" y1="0" x2="1" y2="0">
            <stop offset="0" stop-color="black" stop-opacity="0.3"/>
            <stop offset="0.14" stop-color="black" stop-opacity="0"/>
            <stop offset="0.86" stop-color="black" stop-opacity="0"/>
            <stop offset="1" stop-color="black" stop-opacity="0.3"/>
        </linearGradient></defs>
        <path d="{BACKREST}" fill="url(#fabric)"/>
        <path d="{BACKREST}" fill="url(#side)"/>
        <path d="M4.5 12 C4.5 5.5 9 3 15 3 L41 3 C47 3 51.5 5.5 51.5 12" fill="none" stroke="white" stroke-opacity="0.4"/>
        <path d="M9 4.5 C9 2.8 10.5 2 13 2 L43 2 C45.5 2 47 2.8 47 4.5 L47 9.5 C47 11.5 45.5 12 43.5 11.5 L40 10.5 L16 10.5 L12.5 11.5 C10.5 12 9 11.5 9 9.5 Z" fill="{headrest}" stroke="black" stroke-opacity="0.18" stroke-width="0.75"/>
        <rect x="17" y="3.4" width="22" height="6" rx="2" fill="white" fill-opacity="{cover}"/>
        <path d="{SHELL}" fill="url(#shell)"/>
        <path d="{SHELL}" fill="url(#side)"/>
        <path d="M5.5 16.5 C5.5 14.5 8 13.5 11 13.5 L45 13.5 C48 13.5 50.5 14.5 50.5 16.5" fill="none" stroke="white" stroke-opacity="0.3"/>
        <rect x="17.5" y="16" width="21" height="13" rx="2.4" fill="#16181d" stroke="black" stroke-opacity="0.35" stroke-width="0.75"/>
        {screen}
        <rect x="12" y="31" width="32" height="8.5" rx="2" fill="black" fill-opacity="0.07" stroke="black" stroke-opacity="0.24" stroke-width="0.75"/>
        <rect x="24.5" y="30" width="7" height="2.6" rx="1" fill="black" fill-opacity="0.5"/>
        <path d="M13 41.5 Q28 43.5 43 41.5" fill="none" stroke="black" stroke-opacity="0.28" stroke-width="0.9"/>
        <path d="M13 42.5 Q28 44.5 43 42.5" fill="none" stroke="white" stroke-opacity="0.18" stroke-width="0.75"/>
        </svg>"##
    )
}

fn head_svg(hair: Shade, skin: Shade) -> String {
    let (light, dark) = (hair.mix(WHITE, 0.28), hair.mix(BLACK, 0.2));
    let stops = oklab_stops(&[(0., light), (0.62, hair), (1., dark)]);
    // A 25px box with corners of 46% above and 42% below, and a circle around the point 28% down
    // it that reaches the farthest corners.
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="31" height="25" viewBox="0 0 31 25">
        <defs><radialGradient id="hair" gradientUnits="userSpaceOnUse" cx="15.5" cy="7" r="{}">{stops}</radialGradient></defs>
        <circle cx="3.5" cy="14.5" r="3.5" fill="{skin}"/>
        <circle cx="27.5" cy="14.5" r="3.5" fill="{skin}"/>
        <path d="M14.5 0 H16.5 A11.5 11.5 0 0 1 28 11.5 V14.5 A10.5 10.5 0 0 1 17.5 25 H13.5 A10.5 10.5 0 0 1 3 14.5 V11.5 A11.5 11.5 0 0 1 14.5 0 Z" fill="url(#hair)"/>
        </svg>"##,
        12.5f32.hypot(18.)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shades_mix_as_the_theme_does() {
        let theme = Theme::dark();
        let near = |a: Hsla, b: Hsla| {
            let (a, b) = (Rgba::from(a), Rgba::from(b));
            (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs() < 0.01
        };
        let color = mix(theme.background, theme.foreground, 0.22);
        let shade = fabric(SeatType::Standard, Taken::Free, &theme);
        assert!(near(shade.color(), color));
        let primary = Shade::of(theme.primary);
        assert!(near(primary.color(), theme.primary));
        assert_eq!(BLACK.to_string(), "#000000");
        assert_eq!(WHITE.to_string(), "#ffffff");
    }

    #[test]
    fn a_color_of_the_theme_is_known_by_all_but_its_last_digits() {
        let shade = |theme: &Theme| fabric(SeatType::ExtraLegroom, Taken::Free, theme);
        let mut theme = Theme::dark();
        let vivid = shade(&theme);
        theme.success.l = theme.success.l.next_up();
        assert_eq!(shade(&theme), vivid);
        theme.success.l += 0.05;
        assert_ne!(shade(&theme), vivid);
    }

    #[test]
    fn a_seat_always_has_the_same_traveller() {
        // `hash` in beUI's source gives these.
        assert_eq!(seed("1A"), 49 * 31 + 65);
        assert_eq!(seed("12F"), (49 * 31 + 50) * 31 + 70);
    }
}
