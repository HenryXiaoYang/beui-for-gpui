//! beUI's animated components for GPUI.

mod aria;
pub mod color;
mod components;
pub mod env;
pub mod field;
pub mod format;
mod glide;
pub mod icon;
pub mod interaction;
mod laid_out;
mod line_break;
mod modal;
pub mod motion;
#[cfg(test)]
mod motion_reference;
mod movement;
pub mod overlay;
pub mod palette;
mod reveal;
mod scope;
mod scroll;
pub mod shadow;
mod shared;
pub mod sound;
mod style;
pub mod text;
mod theme;
pub mod vector;
mod work;

pub use aria::AriaExt;
pub use beui_enhance::{
    BlendMode, Effect, Filter, ShaderElement, Transform, application, effect, platform, shader,
};
pub use components::*;
/// The dates and times in this library's API.
pub use jiff;
pub use style::TailwindExt;
pub use theme::{ActiveTheme, Theme};

use gpui::App;
use std::borrow::Cow;

/// The font families beUI draws with.
pub mod font {
    pub const SANS: &str = "beUI Sans";
    pub const MONO: &str = "beUI Mono";
    pub const DISPLAY: &str = "beUI Display";
}

/// Loads beUI's fonts and sets its theme from the system's appearance. Call it once, before
/// opening a window.
pub fn init(cx: &mut App) {
    macro_rules! fonts {
        ($($file:literal)*) => {
            vec![$(Cow::Borrowed(include_bytes!(concat!("../assets/fonts/", $file, ".ttf")).as_slice())),*]
        };
    }
    let fonts = fonts!(
        "BeuiSans-Light" "BeuiSans-Regular" "BeuiSans-Medium" "BeuiSans-SemiBold" "BeuiSans-Bold"
        "BeuiMono-Regular" "BeuiMono-Medium" "BeuiMono-SemiBold" "BeuiMono-Bold"
        "BeuiDisplay-Light" "BeuiDisplay-Medium" "BeuiDisplay-SemiBold" "BeuiDisplay-Bold"
    );
    cx.text_system()
        .add_fonts(fonts)
        .expect("beUI's embedded fonts are valid");
    overlay::init(cx);
    field::init(cx);
    interaction::init(cx);
    Theme::for_appearance(cx.window_appearance()).set(cx);
}

/// What components and stories import.
pub mod prelude {
    pub use crate::{
        ActiveTheme as _, AriaExt as _, TailwindExt as _,
        color::{alpha, mix},
        effect,
        icon::{Icon, lucide},
        interaction::{bounds_tracker, pointer},
        motion::{self, Ease, Transition, animated, animated_from, presence},
        shadow::{box_shadow, ring, shadow},
        text::{rich_text, span, text},
    };
    pub use gpui::{
        AnyElement, App, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
        StyleRefinement, Window, div, point, prelude::*, px, rgb, size,
    };
}

/// Compiles the examples in the README.
#[cfg(all(doctest, feature = "all"))]
#[doc = include_str!("../../../README.md")]
struct Readme;
