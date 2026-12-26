//! Where the cards are, on their way between the stack and the list.
//!
//! `motion` moves three things at once there: the jump of the layout, the peek of the cards that
//! lie below, and how far those are inset. All is measured from the bottom, which stays in place.

use super::NotificationStackItem;
use crate::{
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{
    AvailableSpace, Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Style,
};
use std::panic::Location;

/// The space around the cards and the footer, and that between cards.
const PADDING: f32 = 12.;
const GAP: f32 = 4.;
/// How far each card in the stack shows below the one on it, and is narrower on either side.
const PEEK: f32 = 8.;
const INSET: f32 = 12.;
/// The space between cards and footer, and what is added to it for the stack.
const FOOTER_GAP: f32 = 8.;
const STACK_GAP: f32 = 8.;

const CARDS: Transition = Transition::tween(0.32, Ease::OUT);
const BACKGROUND: Transition = Transition::tween(0.26, Ease::OUT);

/// The layout that cards of these heights settle in: how far above the footer the top of each is,
/// how tall each is, and the height of all.
fn settle(heights: &[f32], expanded: bool) -> (Vec<(f32, f32)>, f32) {
    if !expanded {
        // In one place, and all as tall as the tallest.
        let tallest = heights.iter().copied().fold(0., f32::max);
        let total = tallest + STACK_GAP;
        return (vec![(total, tallest); heights.len()], total);
    }
    let total = heights.iter().sum::<f32>() + GAP * heights.len().saturating_sub(1) as f32;
    let mut top = total;
    let places = heights.iter().map(|height| {
        let place = (top, *height);
        top -= height + GAP;
        place
    });
    (places.collect(), total)
}

pub(super) struct Fan {
    items: Vec<NotificationStackItem>,
    expanded: bool,
    /// How far each card peeks and is inset, from 0 in the list to its place in the stack.
    stacked: f32,
    transitions: (Transition, Transition),
    footer: AnyElement,
    /// The height of everything as it will be, for the area that takes the pointer.
    height: Entity<Option<Pixels>>,
    layers: Vec<AnyElement>,
}

impl Fan {
    pub fn new(
        items: Vec<NotificationStackItem>,
        expanded: bool,
        footer: AnyElement,
        height: &Entity<Option<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let transitions = match motion::reduced_motion(cx) {
            true => (Transition::NONE, Transition::NONE),
            false => (CARDS, BACKGROUND),
        };
        let stacked = if expanded { 0. } else { 1. };
        Self {
            items,
            expanded,
            stacked: animated("stacked", stacked, transitions.0, window, cx),
            transitions,
            footer,
            height: height.clone(),
            layers: Vec::new(),
        }
    }
}

impl Element for Fan {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("fan".into())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        style.size.height = gpui::relative(1.).into();
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = *cx.theme();
        let (cards, background) = self.transitions;
        let width = f32::from(bounds.size.width) - 2. * PADDING;
        let room = |width: f32| {
            size(
                AvailableSpace::Definite(px(width.max(0.))),
                AvailableSpace::MaxContent,
            )
        };
        let footer = self.footer.layout_as_root(room(width), window, cx);
        let footer = f32::from(footer.height);
        let heights: Vec<f32> = self
            .items
            .iter()
            .enumerate()
            .map(|(nth, item)| {
                // Between the borders and the padding at the sides.
                let content = window.with_id(("measure", nth), |window| {
                    let mut content = item.content(window, cx).into_any_element();
                    content.layout_as_root(room(width - 34.), window, cx)
                });
                f32::from(content.height) + 2.
            })
            .collect();
        let (places, total) = settle(&heights, self.expanded);
        let below = PADDING + footer + FOOTER_GAP;
        let height = below + total + PADDING;
        self.height.update(cx, |known, _| {
            if *known != Some(px(height)) {
                *known = Some(px(height));
                window.request_animation_frame();
            }
        });

        let bottom = f32::from(bounds.bottom());
        let left = f32::from(bounds.left());
        let shown = animated("background", height, background, window, cx);
        // `motion` squeezes the surface into its former size, and the corners with it.
        let corner = 24. * shown / height;
        let mut surface = plate(corner, theme.muted).into_any_element();
        let place = size(bounds.size.width, px(shown)).map(AvailableSpace::Definite);
        let origin = point(px(left), px(bottom - shown));
        surface.prepaint_as_root(origin, place, window, cx);
        self.layers.push(surface);

        for (index, (item, (top, tall))) in self.items.iter().zip(places).enumerate().rev() {
            let depth = index as f32 * self.stacked;
            let card = window.with_id(ElementId::from(item.id.clone()), |window| {
                let top = animated("top", top, cards, window, cx) - depth * PEEK;
                let inset = depth * INSET;
                let hidden = index > 0 && !self.expanded;
                let card = div()
                    .id(item.id.clone())
                    .absolute()
                    .top_0()
                    .left(px(-inset))
                    .w(px(width))
                    .h(px(tall))
                    .rounded(px(16.))
                    .border_1()
                    .border_color(alpha(theme.border, 0.6))
                    .bg(theme.background)
                    .px_4()
                    .when(!hidden, |this| this.child(item.content(window, cx)));
                // The inset cuts the card's sides off, borders and all.
                let cut = div().relative().size_full().child(card);
                let cut = match inset > 0. {
                    true => effect(cut).rounded(px(16.)).clip().into_any_element(),
                    false => cut.into_any_element(),
                };
                let origin = point(px(left + PADDING + inset), px(bottom - below - top));
                (cut, origin, width - 2. * inset)
            });
            let (mut card, origin, width) = card;
            let place = size(px(width.max(0.)), px(tall)).map(AvailableSpace::Definite);
            card.prepaint_as_root(origin, place, window, cx);
            self.layers.push(card);
        }
        let origin = point(px(left + PADDING), px(bottom - PADDING - footer));
        self.footer.prepaint_at(origin, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for layer in &mut self.layers {
            layer.paint(window, cx);
        }
        self.footer.paint(window, cx);
    }
}

/// A box with corners 24px wide and `corner` high.
fn plate(corner: f32, color: Hsla) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let (rx, ry) = (24f32.min(w / 2.), corner.min(h / 2.));
        SvgPath::builder()
            .move_to(rx, 0.)
            .line_to(w - rx, 0.)
            .arc_to(rx, ry, false, true, [w, ry])
            .line_to(w, h - ry)
            .arc_to(rx, ry, false, true, [w - rx, h])
            .line_to(rx, h)
            .arc_to(rx, ry, false, true, [0., h - ry])
            .line_to(0., ry)
            .arc_to(rx, ry, false, true, [rx, 0.])
            .close()
            .build()
            .fill(Placement::at(bounds.origin, 1.), color, window);
    })
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_lie_on_one_another_or_below() {
        let (stack, total) = settle(&[70., 80., 60.], false);
        assert_eq!((stack, total), (vec![(88., 80.); 3], 88.));
        let (list, total) = settle(&[70., 80., 60.], true);
        assert_eq!(list, [(218., 70.), (144., 80.), (60., 60.)]);
        assert_eq!(total, 218.);
        assert_eq!(settle(&[50.], true).0, [(50., 50.)]);
    }
}
