use gpui::{FontWeight, Styled, px};

/// Tailwind classes that GPUI's own methods of the same name don't match.
pub trait TailwindExt: Styled + Sized {
    /// Sets the size and line height in pixels, as Tailwind's `text-*` classes do together.
    fn type_px(self, size: f32, line_height: f32) -> Self {
        self.text_size(px(size)).line_height(px(line_height))
    }

    /// `text-[10px]` and friends keep the inherited line height ratio, which is 1.5 here.
    fn type_ratio(self, size: f32) -> Self {
        self.type_px(size, size * 1.5)
    }

    fn type_xs(self) -> Self {
        self.type_px(12., 16.)
    }

    fn type_sm(self) -> Self {
        self.type_px(14., 20.)
    }

    fn type_base(self) -> Self {
        self.type_px(16., 24.)
    }

    fn type_lg(self) -> Self {
        self.type_px(18., 28.)
    }

    fn type_xl(self) -> Self {
        self.type_px(20., 28.)
    }

    fn type_2xl(self) -> Self {
        self.type_px(24., 32.)
    }

    fn type_3xl(self) -> Self {
        self.type_px(30., 36.)
    }

    fn type_4xl(self) -> Self {
        self.type_px(36., 40.)
    }

    fn medium(self) -> Self {
        self.font_weight(FontWeight::MEDIUM)
    }

    fn semibold(self) -> Self {
        self.font_weight(FontWeight::SEMIBOLD)
    }

    fn mono(self) -> Self {
        self.font_family(crate::font::MONO)
    }

    /// Fills its positioned ancestor.
    fn cover(self) -> Self {
        self.absolute().inset_0()
    }
}

impl<T: Styled> TailwindExt for T {}
