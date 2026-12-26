use beui::{
    prelude::*,
    price_target_fan::{
        PriceTarget, PriceTargetFan, PriceTargetFanAxes, PriceTargetFanCursor,
        PriceTargetFanHeader, PriceTargetFanHistory, PriceTargetFanNow, PriceTargetFanPlot,
        PriceTargetFanSvg, PriceTargetFanTargets, PriceTargetFanTooltip,
    },
};
use jiff::civil::date;

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    // Illustrative prices.
    let history = [
        (date(2025, 9, 14), 158.4),
        (date(2025, 10, 14), 164.2),
        (date(2025, 11, 14), 160.8),
        (date(2025, 12, 14), 173.1),
        (date(2026, 1, 14), 170.6),
        (date(2026, 2, 14), 181.3),
        (date(2026, 3, 14), 175.8),
        (date(2026, 4, 14), 183.7),
        (date(2026, 5, 14), 178.2),
        (date(2026, 6, 14), 184.1),
        (date(2026, 7, 14), 180.5),
        (date(2026, 8, 14), 177.3),
        (date(2026, 9, 14), 178.52),
    ];
    let targets = [
        PriceTarget::new("High", 232., 9),
        PriceTarget::new("Mean", 205., 34),
        PriceTarget::new("Low", 168., 6),
    ];
    let layers = PriceTargetFanSvg::new()
        .child(PriceTargetFanAxes::new())
        .child(PriceTargetFanHistory::new())
        .child(PriceTargetFanTargets::new())
        .child(PriceTargetFanNow::new())
        .child(PriceTargetFanCursor::new());
    PriceTargetFan::new("fan", 178.52, targets)
        .history(history)
        .horizon("Sep 2027")
        .child(PriceTargetFanHeader::new())
        .child(
            PriceTargetFanPlot::new()
                .child(layers)
                .child(PriceTargetFanTooltip::new()),
        )
        .into_any_element()
}
