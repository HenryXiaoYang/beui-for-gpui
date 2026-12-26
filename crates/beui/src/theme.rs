use crate::color::oklch;
use gpui::{App, Global, Hsla, WindowAppearance, rgb};

/// beUI's color tokens. Named as in its CSS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Whether this is a dark theme. Components that draw differently in the dark go by it, so set
    /// it together with the colors.
    pub dark: bool,
    /// The page. Give it to your root view: components don't paint it.
    pub background: Hsla,
    /// Text on [`background`](Self::background).
    pub foreground: Hsla,
    /// Surfaces on the page, such as cards.
    pub card: Hsla,
    /// Text on [`card`](Self::card).
    pub card_foreground: Hsla,
    /// Panels above the page.
    pub popover: Hsla,
    /// Text on [`popover`](Self::popover).
    pub popover_foreground: Hsla,
    /// Near-black emphasis; white in dark mode.
    pub primary: Hsla,
    /// Text on [`primary`](Self::primary). Change the two together.
    pub primary_foreground: Hsla,
    /// A quieter fill than `primary`.
    pub secondary: Hsla,
    /// Text on [`secondary`](Self::secondary).
    pub secondary_foreground: Hsla,
    /// Quiet fills: tracks, hovered rows, placeholders.
    pub muted: Hsla,
    /// Text that matters less, on any of the surfaces.
    pub muted_foreground: Hsla,
    /// A color that stands out, such as that of selected text.
    pub accent: Hsla,
    /// Text on [`accent`](Self::accent).
    pub accent_foreground: Hsla,
    /// Errors and dangerous actions.
    pub destructive: Hsla,
    /// What went well.
    pub success: Hsla,
    /// What needs attention.
    pub warning: Hsla,
    /// One of beUI's tokens. No component of this library draws with it.
    pub neon: Hsla,
    /// Lines around and between things.
    pub border: Hsla,
    /// Lines that have to be seen, such as those of a checkbox.
    pub border_strong: Hsla,
    /// One of beUI's tokens. No component of this library draws with it: fields use `border`.
    pub input: Hsla,
    /// The ring around what has the focus.
    pub ring: Hsla,
    /// Translucent surfaces. As with the other `glass_*` tokens, no component of this library draws
    /// with it.
    pub glass_bg: Hsla,
    /// Lines around translucent surfaces.
    pub glass_border: Hsla,
    /// Translucent surfaces that cover more.
    pub glass_strong_bg: Hsla,
    /// Translucent surfaces that cover less.
    pub glass_thin_bg: Hsla,
}

impl Theme {
    /// beUI's light theme.
    pub fn light() -> Self {
        let foreground: Hsla = oklch(0.15, 0., 0.).into();
        let card: Hsla = oklch(0.97, 0., 0.).into();
        let background: Hsla = oklch(0.99, 0., 0.).into();
        let destructive: Hsla = oklch(0.62, 0.22, 25.).into();
        let white: Hsla = rgb(0xffffff).into();
        Self {
            dark: false,
            background,
            foreground,
            card,
            card_foreground: foreground,
            popover: card,
            popover_foreground: foreground,
            primary: rgb(0x171717).into(),
            primary_foreground: rgb(0xfafafa).into(),
            secondary: card,
            secondary_foreground: foreground,
            muted: card,
            muted_foreground: oklch(0.5, 0., 0.).into(),
            accent: oklch(0.72, 0.18, 195.).into(),
            accent_foreground: foreground,
            destructive,
            success: oklch(0.7, 0.18, 155.).into(),
            warning: oklch(0.78, 0.18, 75.).into(),
            neon: oklch(0.8, 0.22, 145.).into(),
            border: foreground.opacity(0.06),
            border_strong: foreground.opacity(0.12),
            input: foreground.opacity(0.06),
            ring: foreground.opacity(0.12),
            glass_bg: background.opacity(0.55),
            glass_border: foreground.opacity(0.08),
            glass_strong_bg: white.opacity(0.7),
            glass_thin_bg: white.opacity(0.45),
        }
    }

    /// beUI's dark theme.
    pub fn dark() -> Self {
        let foreground: Hsla = oklch(0.96, 0., 0.).into();
        let card: Hsla = rgb(0x1c1c1c).into();
        let background: Hsla = rgb(0x151515).into();
        let white: Hsla = rgb(0xffffff).into();
        Self {
            dark: true,
            background,
            foreground,
            card,
            card_foreground: foreground,
            popover: card,
            popover_foreground: foreground,
            primary: rgb(0xf5f5f5).into(),
            primary_foreground: background,
            secondary: card,
            secondary_foreground: foreground,
            muted: card,
            muted_foreground: oklch(0.62, 0., 0.).into(),
            accent: oklch(0.8, 0.18, 195.).into(),
            accent_foreground: background,
            border: white.opacity(0.05),
            border_strong: white.opacity(0.1),
            input: white.opacity(0.05),
            ring: white.opacity(0.1),
            glass_bg: card.opacity(0.55),
            glass_border: white.opacity(0.08),
            glass_strong_bg: card.opacity(0.6),
            glass_thin_bg: background.opacity(0.45),
            ..Self::light()
        }
    }

    /// [`dark`](Self::dark) or [`light`](Self::light), as the system or a window has it:
    /// `Theme::for_appearance(cx.window_appearance())`.
    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            _ => Self::light(),
        }
    }

    /// Replaces the theme every beUI component uses. Change any token first to brand it.
    pub fn set(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
}

impl Global for Theme {}

/// Brings `cx.theme()`.
pub trait ActiveTheme {
    /// The theme that was set last. Panics before [`init`](crate::init). Read it on every render
    /// rather than keeping it.
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.try_global::<Theme>()
            .expect("call beui::init(cx) before showing beUI components")
    }
}
