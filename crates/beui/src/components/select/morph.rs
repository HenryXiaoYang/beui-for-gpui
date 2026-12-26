//! A select whose button grows into the list.

use super::{
    Common, Control, Name, PANEL_RADIUS, SelectItem, TRIGGER_RADIUS, Trigger, border_box, corners,
    dismissible, forward, line,
};
use crate::{
    Transform,
    interaction::BoundsTracker,
    modal::inert,
    overlay::overlay,
    prelude::*,
    shared::menu::{Placed, floating, mounted, rounded},
    vector::{Placement, SvgPath, drawing},
};
use gpui::{FontWeight, Role, TextAlign, accesskit::HasPopup};

/// Shorter than the way there and without its bounce, so that the panel settles as it leaves.
fn close() -> Transition {
    Transition::spring_for(0.35, 0.)
}
/// `motion`'s own transitions for what has none.
const ROW_FADE: Transition = Transition::tween(0.3, Ease(0.25, 0.1, 0.35, 1.));
const ROW_RISE: Transition = Transition::spring(500., 25., 1.);
/// The button's height, and that of the row at the top of the panel.
const ROW: f32 = 40.;
/// Where what is under that row starts, below the panel's border.
const HEAD: f32 = ROW + 1.;

/// A select whose button itself grows into the panel, and shrinks back when it closes. Opened or
/// closed by a key it does so at once.
///
/// The panel covers what is below the button, whatever room there is. For long lists and buttons
/// near the end of the window use [`Select`](super::Select).
///
/// `Styled` applies to the box around the button, which is 40px high.
///
/// ```
/// # use beui::{prelude::*, select::{MorphSelect, SelectItem}};
/// MorphSelect::new("framework")
///     .placeholder("Pick a framework")
///     .item(SelectItem::new("next").label("Next.js"))
///     .item(SelectItem::new("astro").label("Astro"));
/// ```
#[derive(IntoElement)]
pub struct MorphSelect {
    common: Common,
}

impl MorphSelect {
    /// `id` is unique among its siblings: the chosen value is kept under it. Nothing is chosen at
    /// first.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            common: Common::new(id.into()),
        }
    }
}

forward!(MorphSelect);

/// The box that button and panel share, on its way from one to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Surface {
    pub(super) height: f32,
    radius: f32,
    /// How visible the button and the panel are.
    button: f32,
    panel: f32,
}

impl Surface {
    pub(super) const CLOSED: Self = Self {
        height: ROW,
        radius: TRIGGER_RADIUS,
        button: 1.,
        panel: 0.,
    };

    /// `progress` of the way from here to being open with a panel of `height`, or closed. What
    /// comes fades in over what goes, which only starts to fade once that is there.
    fn towards(self, open: bool, height: f32, progress: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * progress;
        let half = (progress / 0.5).clamp(0., 1.);
        let comes = (1. - (1. - half) * (1. - half)).sqrt();
        let goes = 1. - ((progress - 0.5) / 0.45).clamp(0., 1.);
        let (height, radius) = if open {
            (height, PANEL_RADIUS)
        } else {
            (ROW, TRIGGER_RADIUS)
        };
        let (button, panel) = if open {
            (self.button * goes, comes)
        } else {
            (comes, self.panel * goes)
        };
        Self {
            height: mix(self.height, height),
            radius: mix(self.radius, radius),
            button,
            panel,
        }
    }
}

struct Trip {
    open: bool,
    count: usize,
    from: Surface,
    now: Surface,
}

/// Where the surface is, and whether it has arrived.
fn travel(
    open: bool,
    height: f32,
    instant: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Surface, bool) {
    let trip = window.use_keyed_state("trip", cx, |_, _| Trip {
        open: false,
        count: 0,
        from: Surface::CLOSED,
        now: Surface::CLOSED,
    });
    let count = trip.update(cx, |trip, _| {
        if trip.open != open {
            trip.open = open;
            trip.count += 1;
            trip.from = trip.now;
        }
        trip.count
    });
    let transition = match (instant || count == 0, open) {
        (true, _) => Transition::NONE,
        (_, true) => motion::spring_morph(),
        (_, false) => close(),
    };
    let progress = animated_from(("trip", count), 0., 1., transition, window, cx);
    trip.update(cx, |trip, _| {
        trip.now = trip.from.towards(open, height, progress);
        (trip.now, progress == 1.)
    })
}

impl Surface {
    /// The background and border of a box that is `height` high, stretched to the surface as a
    /// browser does it: the lines across get thinner or thicker, and the corners stay round.
    pub(super) fn stretched(
        self,
        height: f32,
        border: Hsla,
        background: Hsla,
    ) -> impl IntoElement + use<> {
        let across = self.height / height;
        drawing(move |bounds, window, _| {
            let at = Placement::at(bounds.origin, 1.);
            let (w, h, r) = (f32::from(bounds.size.width), self.height, self.radius);
            let outside = || rounded(SvgPath::builder(), [0., 0., w, h], [r; 4]);
            outside().build().fill(at, background, window);
            let (left, top, right, bottom) = (1., across, w - 1., h - across);
            let (rx, ry) = ((r - 1.).max(0.), (r - across).max(0.));
            // Traced the other way round, so that what is inside the border is a hole in it.
            outside()
                .move_to(left + rx, top)
                .arc_to(rx, ry, false, false, [left, top + ry])
                .line_to(left, bottom - ry)
                .arc_to(rx, ry, false, false, [left + rx, bottom])
                .line_to(right - rx, bottom)
                .arc_to(rx, ry, false, false, [right, bottom - ry])
                .line_to(right, top + ry)
                .arc_to(rx, ry, false, false, [right - rx, top])
                .close()
                .build()
                .fill(at, border, window);
        })
        .size_full()
    }
}

impl RenderOnce for MorphSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let common = self.common;
        window.with_id(common.id.clone(), |window| {
            let control = common.control(None, false, None, None, window, cx);
            let open = control.open;
            let anchor = bounds_tracker("trigger", window, cx);
            let bounds = bounds_tracker("panel", window, cx);
            let still = motion::reduced_motion(cx) || control.instant(cx);
            let height = bounds.get(cx).map_or(ROW, |panel| panel.size.height.into());
            let (surface, arrived) = travel(open, height, still, window, cx);
            let (state, mount) = mounted(open, window, cx);
            if !open && arrived {
                state.update(cx, |mount, _| mount.shown = false);
            }

            let chosen = common.chosen(&control);
            let is_chosen = chosen.is_some();
            let label = (chosen.unwrap_or(common.placeholder), is_chosen);
            let name = Name::new(common.label, &label.0);
            let tabular = common.tabular;
            let shown = |(label, chosen): (SharedString, bool), cx: &App| {
                let line = line(label, chosen, tabular, cx);
                div().min_w_0().child(line).into_any_element()
            };
            let radius = surface.radius;
            let button = (surface.button > 0.).then(|| {
                let button = Trigger {
                    radii: corners(radius, radius, false),
                    turn: 0.,
                    disabled: common.disabled,
                    name: name.clone(),
                    style: StyleRefinement::default(),
                    surface: (!arrived).then_some(surface),
                };
                button.render(shown(label.clone(), cx), &control, window, cx)
            });
            let mut root = div().id(common.id).relative().child(
                // Keeps the button's place while it is drawn above the page.
                div().relative().w_full().h(px(ROW)).child(anchor.probe()),
            );
            root.style().refine(&common.style);
            if !open && arrived {
                return root.child(div().cover().children(button));
            }

            let panel = window.with_id(("stay", mount.stay), |window| {
                let panel = Panel {
                    name,
                    surface,
                    height,
                    still,
                    moving: !arrived,
                    bounds: &bounds,
                    width: anchor.get(cx).map_or(px(0.), |anchor| anchor.size.width),
                };
                // The panel leaves with the label it had.
                let kept = window.use_keyed_state("label", cx, |_, _| label.clone());
                if open {
                    kept.update(cx, |kept, _| *kept = label);
                }
                let head = shown(kept.read(cx).clone(), cx);
                panel.render(head, common.items, tabular, &control, window, cx)
            });
            let place = |child: AnyElement, opacity: f32, gone: bool| {
                let anchor = anchor.clone();
                // What isn't painted at all can't take the focus.
                let child = effect(inert(child, gone)).opacity(opacity.max(0.001));
                floating(child, move |_, _, cx| {
                    Some(Placed {
                        at: anchor.get(cx)?.origin,
                        transform: Transform::new(),
                        origin: point(px(0.), px(0.)),
                        max_height: Pixels::MAX,
                    })
                })
            };
            let width = anchor.get(cx).map_or(px(0.), |anchor| anchor.size.width);
            let button = button.map(|button| {
                let button = div().w(width).child(button).into_any_element();
                place(button, surface.button, open)
            });
            let panel = place(panel, surface.panel, !open);
            let layer = overlay("layer", div().children(button).child(panel));
            root.child(dismissible(layer, &control, &anchor, &bounds))
        })
    }
}

struct Panel<'a> {
    name: Name,
    surface: Surface,
    /// Without being stretched.
    height: f32,
    still: bool,
    moving: bool,
    bounds: &'a BoundsTracker,
    width: Pixels,
}

impl Panel<'_> {
    fn render(
        self,
        label: AnyElement,
        items: Vec<SelectItem>,
        tabular: bool,
        control: &Control,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let stretch = self.surface.height / self.height;
        let turn = if self.still {
            Transition::NONE
        } else {
            motion::spring_morph()
        };
        let turn = animated_from("turn", 0., 180., turn, window, cx);
        let close = control.clone();
        let list_name = self.name.name.clone();
        let head = self
            .name
            .give(div().id("head"))
            .flex()
            .w_full()
            .h(px(ROW))
            .items_center()
            .justify_between()
            .gap_2()
            .px_4()
            .aria_expanded(true)
            .aria(|node| node.set_has_popup(HasPopup::Listbox))
            .cursor_pointer()
            .on_click(move |_, window, cx| close.set_open(false, false, window, cx))
            .child(label)
            .child(
                lucide::CHEVRON_DOWN
                    .size_4()
                    .text_color(theme.muted_foreground)
                    .rotate(turn),
            );

        let highlight = control.highlight(window, cx);
        let shade = alpha(theme.foreground, 0.07);
        // `motion` keeps the highlight at its own size and place while the panel is stretched, but
        // as the panel leaves only if the highlight has moved since it came.
        let apart = self.moving && (control.open || highlight.moved());
        let rows = if apart { shade.opacity(0.) } else { shade };
        let rows = control.rows(items, (&highlight, rows), tabular, window, cx);
        let active = control.active_index(cx);
        let mut marked = None;
        let rows: Vec<_> = rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                // Opacity and blur.
                let (fade, rise) = if self.still {
                    (Transition::NONE, Transition::NONE)
                } else {
                    let delay = 0.08 + 0.035 * index as f32;
                    (ROW_FADE.delay(delay), ROW_RISE.delay(delay))
                };
                let id = ("fade", index);
                let [opacity, blur] = animated_from(id, [0., 3.], [1., 0.], fade, window, cx);
                let y = animated_from(("rise", index), -6., 0., rise, window, cx);
                let shown = move |child: AnyElement, y: f32| {
                    effect(child)
                        .opacity(opacity)
                        .blur(blur)
                        .transform(Transform::new().translate(0., y))
                };
                if apart
                    && active == Some(index)
                    && let (Some(row), Some(panel)) = (highlight.bounds(), self.bounds.get(cx))
                {
                    let at = row.origin - panel.origin;
                    let mark = div()
                        .absolute()
                        .left(at.x)
                        .top(at.y)
                        .w(row.size.width)
                        .h(row.size.height)
                        .rounded_lg()
                        .bg(shade);
                    marked = Some(shown(mark.into_any_element(), y * stretch));
                }
                shown(row.into_any_element(), y)
            })
            .collect();
        let marked = marked.map(|mark| {
            let (surface, all) = (self.surface, div().absolute().inset(px(-1.)));
            let cut = drawing(move |bounds, window, _| {
                let shape = [0., 0., bounds.size.width.into(), surface.height];
                rounded(SvgPath::builder(), shape, [surface.radius; 4])
                    .build()
                    .fill(Placement::at(bounds.origin, 1.), gpui::black(), window);
            });
            effect(all.child(mark)).mask(cut.size_full())
        });
        let below = (self.height - HEAD - 1.).max(1.);
        let options = effect(
            div()
                .child(div().h(px(1.)).bg(theme.border))
                .child(div().flex().flex_col().p_2().children(rows)),
        )
        .transform(Transform::new().scale_xy(1., stretch))
        .origin(0.5, -HEAD / below);

        let radius = px(self.surface.radius);
        let black = gpui::black().opacity(0.16);
        let keys = control.clone();
        let panel = div()
            .id("panel")
            .relative()
            .flex()
            .flex_col()
            .w(self.width)
            .border_1()
            .rounded(radius)
            // It hangs in the tree by its button, whose text style it must not take.
            .font_family(crate::font::SANS)
            .font_weight(FontWeight::NORMAL)
            .text_align(TextAlign::Left)
            .type_sm()
            .role(Role::ListBox)
            .aria_label(list_name)
            .track_focus(&control.list(cx))
            .occlude()
            .on_key_down(move |event, window, cx| {
                // Tab only closes it.
                if keys.key(event, window, cx) || event.keystroke.key == "tab" {
                    cx.stop_propagation();
                }
            })
            .child(border_box(self.bounds))
            .map(|this| {
                let (border, background) = (theme.border, theme.background);
                if !self.moving {
                    return this
                        .border_color(border)
                        .bg(background)
                        .child(box_shadow(radius, [shadow(0., 8., 24., -8., black)]).border(1.));
                }
                // The same shadow, but stretched. The surface hides what is behind it.
                let shape = div().absolute().inset(px(8.)).top(px(16.)).bottom(px(0.));
                let shadow = effect(
                    div()
                        .relative()
                        .size_full()
                        .child(shape.rounded(radius - px(8.)).bg(black)),
                )
                .blur(12.)
                .transform(Transform::new().scale_xy(1., stretch))
                .origin(0.5, 0.);
                let surface = self.surface.stretched(self.height, border, background);
                let whole = || div().absolute().inset(px(-1.));
                this.border_color(gpui::transparent_black())
                    .child(whole().child(shadow))
                    .child(whole().child(surface))
            })
            .children(marked)
            .child(head)
            .child(options);
        panel.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_fades_in_over_the_button_and_out_again() {
        let open = |progress| Surface::CLOSED.towards(true, 200., progress);
        assert_eq!(open(0.), Surface::CLOSED);
        let half = open(0.5);
        assert_eq!((half.height, half.radius), (120., 18.));
        assert_eq!((half.button, half.panel), (1., 1.));
        let there = open(1.);
        assert_eq!((there.height, there.button, there.panel), (200., 0., 1.));
        assert_eq!(there.towards(false, 200., 1.), Surface::CLOSED);
        // A bounce goes past the end.
        assert_eq!(open(1.1).height, 216.);
        assert_eq!((open(1.1).button, open(1.1).panel), (0., 1.));
    }

    #[test]
    fn turning_back_starts_from_where_it_was() {
        let half = Surface::CLOSED.towards(true, 200., 0.25);
        let back = half.towards(false, 200., 0.);
        assert_eq!((back.height, back.panel), (half.height, half.panel));
    }
}
