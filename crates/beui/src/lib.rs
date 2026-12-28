//! beUI's animated components for GPUI.
//!
//! Start an app with [`application`], call [`init`], and import the [`prelude`]. The
//! [guide](https://github.com/HenryXiaoYang/beui-for-gpui/blob/HEAD/docs/GUIDE.md) says how the components
//! are used in an app, and the
//! [index](https://github.com/HenryXiaoYang/beui-for-gpui/blob/HEAD/docs/components/README.md) what each
//! of them is for.

#![warn(missing_docs)]

mod ambient;
mod aria;
pub mod color;
mod components;
pub mod env;
pub mod field;
pub mod format;
mod glide;
pub mod icon;
mod in_sight;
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
#[cfg(test)]
mod testing;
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
    /// Inter. Set it on your root view: components take the font around them.
    pub const SANS: &str = "beUI Sans";
    /// JetBrains Mono, for code and numbers.
    pub const MONO: &str = "beUI Mono";
    /// Plus Jakarta Sans, for headings.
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
    #[cfg(target_os = "macos")]
    beui_enhance::prepare_shaders(SHADERS);
    #[cfg(target_os = "windows")]
    beui_enhance::add_compiled_shaders(SHADERS);
    overlay::init(cx);
    field::init(cx);
    interaction::init(cx);
    Theme::for_appearance(cx.window_appearance()).set(cx);
}

/// From the build script. Without those of `shader_background`, which are large.
#[cfg(target_os = "macos")]
static SHADERS: &[(&str, bool)] = include!(concat!(env!("OUT_DIR"), "/shaders.rs"));
/// From the build script.
#[cfg(target_os = "windows")]
static SHADERS: &[beui_enhance::CompiledShader] = include!(concat!(env!("OUT_DIR"), "/shaders.rs"));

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

/// Compiles the examples in the README and the guides.
#[cfg(all(doctest, feature = "all"))]
#[doc = include_str!("../../../README.md")]
#[doc = include_str!("../../../docs/GUIDE.md")]
struct Readme;
