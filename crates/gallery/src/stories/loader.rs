use beui::{
    loader::{Loader, LoaderVariant},
    prelude::*,
};

const VARIANTS: [(LoaderVariant, &str); 17] = [
    (LoaderVariant::Spinner, "Spinner"),
    (LoaderVariant::Dots, "Dots"),
    (LoaderVariant::Bars, "Bars"),
    (LoaderVariant::DotMatrix, "Dot Matrix"),
    (LoaderVariant::Dither, "Dither"),
    (LoaderVariant::Morph, "Morph"),
    (LoaderVariant::Comet, "Comet"),
    (LoaderVariant::Metaballs, "Metaballs"),
    (LoaderVariant::Newton, "Newton"),
    (LoaderVariant::Helix, "Helix"),
    (LoaderVariant::Scramble, "Scramble"),
    (LoaderVariant::Percent, "Percent"),
    (LoaderVariant::Ascii, "ASCII"),
    (LoaderVariant::AsciiLine, "ASCII Line"),
    (LoaderVariant::AsciiBraille, "ASCII Braille"),
    (LoaderVariant::AsciiBlocks, "ASCII Blocks"),
    (LoaderVariant::AsciiBounce, "ASCII Bounce"),
];

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_8()
        .p_8()
        .children(VARIANTS.map(|(variant, label)| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .child(Loader::new(label).variant(variant).size(36.))
                .child(div().type_xs().text_color(muted).child(text(label)))
        }))
        .into_any_element()
}
