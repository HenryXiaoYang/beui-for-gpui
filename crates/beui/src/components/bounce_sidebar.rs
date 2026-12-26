//! A sidebar with a bouncing dot.

use crate::{interaction::focus_visible, prelude::*};
use gpui::{CursorStyle, Role, accesskit::AriaCurrent};
use std::rc::Rc;

/// One destination of a [`BounceSidebar`].
pub struct BounceSidebarItem {
    id: SharedString,
    label: SharedString,
    href: Option<SharedString>,
    icon: Option<AnyElement>,
    disabled: bool,
}

impl BounceSidebarItem {
    /// `id` is the sidebar's value while this is the active item.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            href: None,
            icon: None,
            disabled: false,
        }
    }

    /// Makes it a link, which also opens this address in the system's browser.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Shown before the label.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Fades it, and takes no presses and no focus from Tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A list of destinations with a dot by the active one. The dot hops to the next in a curve, away
/// from the labels.
///
/// ```
/// # use beui::{bounce_sidebar::{BounceSidebar, BounceSidebarItem}, prelude::*};
/// BounceSidebar::new("sections")
///     .item(BounceSidebarItem::new("overview", "Overview"))
///     .item(BounceSidebarItem::new("motion", "Motion"))
///     .on_change(|value, _, _| println!("now {value}"))
///     .w(px(208.));
/// ```
#[derive(IntoElement)]
pub struct BounceSidebar {
    id: ElementId,
    items: Vec<BounceSidebarItem>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    aria_label: SharedString,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl BounceSidebar {
    /// Starts empty, and then with the first item active. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            default_value: None,
            aria_label: "Sidebar navigation".into(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a destination below the others. Its id must be unique in the sidebar.
    pub fn item(mut self, item: BounceSidebarItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds destinations below the others, from top to bottom.
    pub fn items(mut self, items: impl IntoIterator<Item = BounceSidebarItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The id of the active item. The caller changes it, usually from
    /// [`on_change`](Self::on_change).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The item to start on when the sidebar keeps its own value. The first by default.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Names the list for screen readers, "Sidebar navigation" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Called with the id of an item that is picked, also of the active one.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// The items take their type from the sidebar, so `type_base()` makes them larger.
impl Styled for BounceSidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const DOT: f32 = 6.;

/// The dot's way from one item to another, or its place if it hasn't moved yet.
#[derive(Clone)]
struct Hop {
    /// The active item, and how many there were before it.
    value: SharedString,
    nth: usize,
    from: [f32; 2],
    control: [f32; 2],
    to: f32,
    spring: Transition,
    at: [f32; 2],
}

impl Hop {
    fn still(value: SharedString, y: f32) -> Self {
        Self {
            value,
            nth: 0,
            from: [0., y],
            control: [0., y],
            to: y,
            spring: Transition::NONE,
            at: [0., y],
        }
    }

    /// From wherever the dot is now. A longer way takes a softer spring, and bulges further up to
    /// a point.
    fn next(&self, value: SharedString, to: f32) -> Self {
        let travel = (to - self.to).abs();
        let long = ((travel - 48.) / 120.).clamp(0., 1.);
        let from = self.at;
        let strength = if travel > 0. {
            (40. / travel).min(0.26)
        } else {
            0.26
        };
        let (dx, dy) = (-from[0], to - from[1]);
        // The bulge goes left whichever way the dot travels.
        let bulge = if to > self.to { strength } else { -strength };
        Self {
            value,
            nth: self.nth + 1,
            from,
            control: [
                from[0] + dx / 2. - dy * bulge,
                from[1] + dy / 2. + dx * bulge,
            ],
            to,
            spring: Transition::spring(280. - 60. * long, 18. + long, 0.3 + 0.15 * long),
            at: from,
        }
    }

    fn point(&self, t: f32) -> [f32; 2] {
        let to = [0., self.to];
        let u = 1. - t;
        std::array::from_fn(|i| u * u * self.from[i] + 2. * u * t * self.control[i] + t * t * to[i])
    }
}

/// Where the dot goes, given where the active item wants it. That is unknown in the first frame of
/// an item, for which the dot stays where it is.
fn dot(value: SharedString, y: Option<f32>, window: &mut Window, cx: &mut App) -> Option<[f32; 2]> {
    let reduced = motion::reduced_motion(cx);
    let hop = window.use_keyed_state("dot", cx, |_, _| None::<Hop>);
    let now = hop.update(cx, |hop, _| {
        let Some(hop) = hop else {
            *hop = y.map(|y| Hop::still(value, y));
            return hop.clone();
        };
        let y = y.unwrap_or_else(|| {
            hop.value = value.clone();
            hop.at[1]
        });
        if hop.value != value && !reduced {
            *hop = hop.next(value, y);
        } else if hop.value != value || hop.to != y {
            // The layout moved, so the dot moves along with it.
            *hop = Hop {
                nth: hop.nth + 1,
                ..Hop::still(value, y)
            };
        }
        Some(hop.clone())
    })?;
    let start = if now.nth == 0 { 1000. } else { 0. };
    let progress = animated_from(("hop", now.nth), start, 1000., now.spring, window, cx) / 1000.;
    let at = now.point(progress);
    hop.update(cx, |hop, _| *hop = Some(Hop { at, ..now }));
    Some(at)
}

impl RenderOnce for BounceSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            items,
            value,
            default_value,
            aria_label,
            on_change,
            style,
        } = self;
        window.with_id(id.clone(), |window| {
            let first = items.first().map(|item| item.id.clone());
            let seed = default_value.or(first).unwrap_or_default();
            let own = window.use_keyed_state("value", cx, |_, _| seed);
            let controlled = value.is_some();
            let value = value.unwrap_or_else(|| own.read(cx).clone());
            let active = items.iter().position(|item| item.id == value).unwrap_or(0);
            let pick: OnChange = Rc::new(move |id, window, cx| {
                if !controlled {
                    own.update(cx, |own, cx| {
                        *own = id.clone();
                        cx.notify();
                    });
                }
                if let Some(on_change) = &on_change {
                    on_change(id, window, cx);
                }
            });

            let list = bounds_tracker("list", window, cx);
            let mut place = None;
            let mut rows = Vec::with_capacity(items.len());
            for (nth, item) in items.into_iter().enumerate() {
                let is_active = nth == active;
                let (row, bounds) = window.with_id(ElementId::from(item.id.clone()), |window| {
                    let bounds = bounds_tracker("row", window, cx);
                    let key = item.id.clone();
                    let row = row(item, is_active, pick.clone(), window, cx);
                    let row = div()
                        .id(key.clone())
                        .relative()
                        .child(bounds.probe())
                        .child(row);
                    (row, (key, bounds.get(cx)))
                });
                if is_active {
                    place = Some(bounds);
                }
                rows.push(row);
            }
            let mark = place.and_then(|(value, row)| {
                let y = row.zip(list.get(cx)).map(|(row, list)| {
                    let y = row.origin.y - list.origin.y + (row.size.height - px(DOT)) / 2.;
                    f32::from(y)
                });
                let [x, y] = dot(value, y, window, cx)?;
                Some(
                    div()
                        .absolute()
                        .left(px(12. + x))
                        .top(px(y))
                        .size(px(DOT))
                        .rounded_full()
                        .bg(theme.primary),
                )
            });

            let mut nav = div()
                .id(id)
                .relative()
                .flex()
                .flex_col()
                .type_sm()
                .medium()
                .role(Role::Navigation)
                .aria_label(aria_label);
            nav.style().refine(&style);
            nav.child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .pl_6()
                    .child(list.probe())
                    .children(mark)
                    .children(rows),
            )
        })
    }
}

fn row(
    item: BounceSidebarItem,
    active: bool,
    pick: OnChange,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let BounceSidebarItem {
        id,
        label,
        href,
        icon,
        disabled,
    } = item;
    let pointer = pointer("pointer", window, cx);
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let ringed = focus_visible("focus-visible", &focus, window, cx);
    let ink = if active || pointer.hovered {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let ink = animated("ink", ink, Transition::CSS, window, cx);
    let is_link = href.is_some();
    let button = pointer
        .track(div().id("item"))
        .relative()
        .flex()
        .min_h_9()
        .w_full()
        .items_center()
        .gap_2()
        .rounded_lg()
        .px_2()
        .text_color(ink)
        .role(if is_link { Role::Link } else { Role::Button })
        .aria_label(label.clone())
        .aria(move |node| {
            if active {
                node.set_aria_current(AriaCurrent::Page);
            }
            if disabled {
                node.set_disabled();
            }
        })
        .track_focus(&focus.tab_stop(!disabled))
        .cursor(if disabled {
            CursorStyle::OperationNotAllowed
        } else {
            CursorStyle::PointingHand
        })
        .when(!disabled, |this| {
            this.on_click(move |_, window, cx| {
                pick(&id, window, cx);
                if let Some(href) = &href {
                    cx.open_url(href);
                }
            })
        })
        .when(ringed, |this| {
            let rings = [ring(2., theme.background), ring(4., theme.ring)];
            this.child(box_shadow(px(8.), rings))
        })
        .when_some(icon, |this, icon| {
            this.child(div().flex().flex_none().child(icon))
        })
        .child(text(label));
    effect(button).opacity(if disabled { 0.4 } else { 1. })
}

#[cfg(test)]
mod tests;
