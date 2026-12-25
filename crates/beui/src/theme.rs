use crate::color::oklch;
use gpui::{App, Global, Hsla, WindowAppearance, rgb};

/// beUI's color tokens. Named as in its CSS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub popover: Hsla,
    pub popover_foreground: Hsla,
    /// Near-black emphasis; white in dark mode.
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub destructive: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub neon: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
    pub glass_bg: Hsla,
    pub glass_border: Hsla,
    pub glass_strong_bg: Hsla,
    pub glass_thin_bg: Hsla,
}

impl Theme {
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

pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.try_global::<Theme>()
            .expect("call beui::init(cx) before showing beUI components")
    }
}
