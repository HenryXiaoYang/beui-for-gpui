//! Page navigation.

use crate::{
    interaction::focus_visible,
    motion::{SPRING_LAYOUT, SPRING_LAYOUT_FROM_REST},
    prelude::*,
};
use gpui::{FontWeight, Role, accesskit::AriaCurrent};
use std::rc::Rc;

/// One thing to press between the arrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Page(usize),
    /// Stands for the pages left out before the current one, and jumps back into them.
    Back,
    Forward,
}

/// `boundaries` pages at each end, `siblings` either side of the current one, and an ellipsis for
/// every gap of two or more pages. There are always equally many, so the row keeps its width.
fn items(page: usize, total: usize, siblings: usize, boundaries: usize) -> Vec<Item> {
    let pages = |from: usize, to: usize| (from..=to).map(Item::Page);
    if total <= boundaries * 2 + siblings * 2 + 3 {
        return pages(1, total).collect();
    }
    let left = page.saturating_sub(siblings).max(boundaries);
    let right = (page + siblings).min(total - boundaries);
    let first = pages(1, boundaries);
    let last = pages(total - boundaries + 1, total);
    let (back, forward) = ([Item::Back], [Item::Forward]);
    match (left > boundaries + 2, right < total - boundaries - 1) {
        (false, true) => pages(1, siblings * 2 + boundaries + 2)
            .chain(forward)
            .chain(last)
            .collect(),
        (true, false) => first
            .chain(back)
            .chain(pages(total - (boundaries + 1 + siblings * 2), total))
            .collect(),
        _ => first
            .chain(back)
            .chain(pages(left, right))
            .chain(forward)
            .chain(last)
            .collect(),
    }
}

/// What a [`Pagination`]'s controls are called for assistive technology.
#[derive(Clone, Debug)]
pub struct PaginationLabels {
    /// Name of the arrow at the left. "Previous page" by default.
    pub previous: SharedString,
    /// Name of the arrow at the right. "Next page" by default.
    pub next: SharedString,
    /// Name of the ellipsis before the current page. `{count}` is how many pages it jumps. "Back
    /// {count} pages" by default.
    pub back: SharedString,
    /// Name of the ellipsis after the current page. `{count}` is how many pages it jumps. "Forward
    /// {count} pages" by default.
    pub forward: SharedString,
    /// Name of a page's button. `{page}` is the page's number. "Page {page}" by default.
    pub page: SharedString,
}

impl Default for PaginationLabels {
    fn default() -> Self {
        Self {
            previous: "Previous page".into(),
            next: "Next page".into(),
            back: "Back {count} pages".into(),
            forward: "Forward {count} pages".into(),
            page: "Page {page}".into(),
        }
    }
}

type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Buttons for the pages around the current one, which a pill marks. The numbers slide along as
/// it changes, and the ellipses jump several pages.
///
/// ```
/// # use beui::{pagination::Pagination, prelude::*};
/// Pagination::new("pages", 20)
///     .default_value(6)
///     .on_change(|page, _, _| println!("page {page}"));
/// ```
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    total: usize,
    page: Option<usize>,
    default_value: usize,
    siblings: usize,
    boundaries: usize,
    jump: usize,
    aria_label: SharedString,
    labels: PaginationLabels,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl Pagination {
    /// Pages count from 1, and there is at least one. `id` is unique among its siblings, and the
    /// current page is kept under it.
    pub fn new(id: impl Into<ElementId>, total_pages: usize) -> Self {
        Self {
            id: id.into(),
            total: total_pages.max(1),
            page: None,
            default_value: 1,
            siblings: 1,
            boundaries: 1,
            jump: 5,
            aria_label: "Pagination".into(),
            labels: PaginationLabels::default(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The current page. The caller changes it, usually from
    /// [`on_change`](Self::on_change).
    pub fn value(mut self, page: usize) -> Self {
        self.page = Some(page);
        self
    }

    /// The page to start on when it keeps its own. The first by default.
    pub fn default_value(mut self, page: usize) -> Self {
        self.default_value = page;
        self
    }

    /// How many pages show either side of the current one. 1 by default.
    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings;
        self
    }

    /// How many pages always show at each end. 1 by default.
    pub fn boundaries(mut self, boundaries: usize) -> Self {
        self.boundaries = boundaries;
        self
    }

    /// How many pages an ellipsis jumps. 5 by default.
    pub fn jump(mut self, jump: usize) -> Self {
        self.jump = jump;
        self
    }

    /// Names the row of buttons for assistive technology. "Pagination" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Replaces the names of the buttons, which only assistive technology reads.
    pub fn labels(mut self, labels: PaginationLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Called with the new page when it changes, or is asked to when controlled.
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Pagination {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Tailwind's `transition-* duration-150 ease-out`, with beUI's own `ease-out`.
const CSS: Transition = Transition::css(0.15, Ease::OUT);
/// The windows at which Tailwind's `sm:` classes apply.
const SM: Pixels = px(640.);

/// What a slot keeps while its item leaves.
#[derive(Clone, Copy, Default)]
struct Kept {
    place: [f32; 2],
    current: bool,
}

/// What all controls share.
struct Row {
    page: usize,
    /// Height and least width.
    size: f32,
    go: OnChange,
}

/// How one control differs from the others.
struct Control {
    label: SharedString,
    target: usize,
    width: f32,
    enabled: bool,
    current: bool,
    /// Tints its background on hover.
    tinted: bool,
}

impl Row {
    /// How wide a page's control is.
    fn width(&self, page: usize, window: &mut Window) -> f32 {
        let mut style = window.text_style();
        style.font_size = px(14.).into();
        if page == self.page {
            style.font_weight = FontWeight::MEDIUM;
        }
        let shaped = text(page.to_string()).tabular().shape(&style, window);
        let digits = shaped.clusters.last().map_or(0., |cluster| cluster.right);
        self.size.max(digits + 16.)
    }

    /// A button whose content is told whether it is hovered or has keyboard focus.
    fn control(
        &self,
        control: Control,
        window: &mut Window,
        cx: &mut App,
        content: impl FnOnce(bool, &mut Window, &mut App) -> AnyElement,
    ) -> crate::Effect {
        let theme = *cx.theme();
        let pointer = pointer("pointer", window, cx);
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("focus-visible", &focus, window, cx) && control.enabled;
        let hovered = pointer.hovered && control.enabled;
        let ink = if control.current {
            theme.primary_foreground
        } else if hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let ink = animated("ink", ink, CSS, window, cx);
        let tint = if hovered && control.tinted && !control.current {
            alpha(theme.foreground, 0.05)
        } else {
            gpui::transparent_black()
        };
        let tint = animated("tint", tint, CSS, window, cx);
        let content = content(hovered || ringed, window, cx);
        // An arrow without a further page is still tracked, so that Tab goes on from there and its
        // hover is up to date when it has one again.
        let button = div()
            .id("control")
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(self.size))
            .w(px(control.width))
            .rounded_full()
            .bg(tint)
            .type_sm()
            .when(control.current, |this| this.medium())
            .text_color(ink)
            .role(Role::Button)
            .aria_label(control.label)
            .aria(move |node| {
                if control.current {
                    node.set_aria_current(AriaCurrent::Page);
                }
                if !control.enabled {
                    node.set_disabled();
                }
            })
            .track_focus(&focus.tab_stop(control.enabled))
            .when(control.enabled, |this| {
                let (go, target) = (self.go.clone(), control.target);
                this.cursor_pointer()
                    .on_click(move |_, window, cx| go(target, window, cx))
            });
        let button = pointer.track(button);
        let pressed = pointer.pressed && control.enabled && !motion::reduced_motion(cx);
        effect(
            button
                .when(ringed, |this| {
                    this.child(box_shadow(px(9999.), [ring(2., theme.ring)]))
                })
                .child(content),
        )
        // Tailwind's `scale-*` isn't among the properties the class moves, so this jumps.
        .transform(crate::Transform::new().scale(if pressed { 0.94 } else { 1. }))
    }

    /// The arrow at either end.
    fn arrow(
        &self,
        id: &'static str,
        icon: Icon,
        target: Option<usize>,
        label: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let control = Control {
            label,
            target: target.unwrap_or(self.page),
            width: self.size,
            enabled: target.is_some(),
            current: false,
            tinted: false,
        };
        window.with_id(id, |window| {
            let arrow = self.control(control, window, cx, |_, _, _| icon.into_any_element());
            let opacity = if target.is_some() { 1. } else { 0.4 };
            div()
                .id(id)
                .flex_none()
                .child(effect(arrow).opacity(opacity))
        })
    }
}

/// An ellipsis whose dots turn into the direction it jumps.
fn dots(icon: Icon, active: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = animated("dots", if active { 0. } else { 1. }, CSS, window, cx);
    let (rest, over) = if active { (0.75, 1.) } else { (1., 0.75) };
    let scaled = |scale: f32| crate::Transform::new().scale(scale);
    div()
        .flex()
        .items_center()
        .justify_center()
        .child(
            effect(text("…").tabular())
                .transform(scaled(rest))
                .opacity(shown),
        )
        .child(
            div()
                .cover()
                .flex()
                .items_center()
                .justify_center()
                .child(effect(icon).transform(scaled(over)).opacity(1. - shown)),
        )
        .into_any_element()
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            total,
            page,
            default_value,
            siblings,
            boundaries,
            jump,
            aria_label,
            labels,
            on_change,
            style,
        } = self;
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("page", cx, |_, _| default_value);
            let controlled = page.is_some();
            let page = page.unwrap_or(*own.read(cx)).clamp(1, total);
            let wide = window.viewport_size().width >= SM;
            let row = Row {
                page,
                size: if wide { 36. } else { 32. },
                go: Rc::new(move |target, window, cx| {
                    let target = target.clamp(1, total);
                    if target == page {
                        return;
                    }
                    if !controlled {
                        own.update(cx, |own, cx| {
                            *own = target;
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(target, window, cx);
                    }
                }),
            };
            let gap = if wide { 4. } else { 2. };

            let shown = items(page, total, siblings, boundaries);
            let mut places = Vec::with_capacity(shown.len());
            let mut right = 0.;
            for item in &shown {
                let width = match item {
                    Item::Page(page) => row.width(*page, window),
                    _ => row.size,
                };
                places.push([right, width]);
                right += width + gap;
            }
            let reduced = motion::reduced_motion(cx);
            let (spring, grow) = if reduced {
                (Transition::NONE, Transition::NONE)
            } else {
                (SPRING_LAYOUT_FROM_REST, SPRING_LAYOUT)
            };
            let fade = Transition::tween(if reduced { 0.12 } else { 0.16 }, Ease::OUT);
            let marked = shown
                .iter()
                .position(|item| *item == Item::Page(page))
                .map_or([0., row.size], |nth| places[nth]);
            let pill = animated("pill", marked, spring, window, cx);

            let present = motion::presence_list("items", &shown, fade, fade, window, cx);
            // The current page, the one before it, and how many there have been.
            let marks = window.use_keyed_state("marks", cx, |_, _| (page, page, 0_usize));
            let (before, nth) = marks.update(cx, |marks, _| {
                if marks.0 != page {
                    *marks = (page, marks.0, marks.2 + 1);
                }
                (marks.1, marks.2)
            });
            let start = if nth == 0 { 1. } else { 0. };
            let come = animated_from(("mark", nth), start, 1., spring, window, cx);
            let (new, old) = motion::crossfade(come);
            let left = present
                .iter()
                .any(|each| each.key == Item::Page(before) && !each.presence.open);
            let new = if left { new } else { 1. };
            let mut slots = Vec::with_capacity(present.len());
            for each in present {
                let (item, open) = (each.key, each.presence.open);
                let id = match item {
                    Item::Page(page) => ElementId::from(("page", page)),
                    Item::Back => "back".into(),
                    Item::Forward => "forward".into(),
                };
                let place = shown.iter().position(|other| *other == item);
                let place = place.map(|nth| places[nth]);
                let slot = window.with_id(id.clone(), |window| {
                    // What leaves stays as it was.
                    let kept = window.use_keyed_state("kept", cx, |_, _| Kept::default());
                    let Kept { place, current } = kept.update(cx, |kept, _| {
                        if let Some(place) = place {
                            *kept = Kept {
                                place,
                                current: item == Item::Page(page),
                            };
                        }
                        *kept
                    });
                    let x = animated("slot", place[0], spring, window, cx);
                    let from = if each.initial { 1. } else { 0. };
                    let on = if open { 1. } else { 0. };
                    let opacity = animated_from("opacity", from, on, fade, window, cx);
                    let small = |on: f32| if reduced { 1. } else { 0.8 + 0.2 * on };
                    let transition = if open { grow } else { fade };
                    let scale =
                        animated_from("scale", small(from), small(on), transition, window, cx);
                    let fill = |label: &SharedString, slot: &str, value: usize| {
                        label.replace(slot, &value.to_string()).into()
                    };
                    let (label, target) = match item {
                        Item::Page(page) => (fill(&labels.page, "{page}", page), page),
                        Item::Back => (
                            fill(&labels.back, "{count}", jump),
                            page.saturating_sub(jump),
                        ),
                        Item::Forward => (
                            fill(&labels.forward, "{count}", jump),
                            page.saturating_add(jump),
                        ),
                    };
                    let scale = if matches!(item, Item::Page(_)) {
                        scale
                    } else {
                        1.
                    };
                    let control = Control {
                        label,
                        target,
                        width: place[1],
                        enabled: open,
                        current,
                        tinted: matches!(item, Item::Page(_)),
                    };
                    let control = row.control(control, window, cx, |active, window, cx| {
                        let number = match item {
                            Item::Back => return dots(lucide::CHEVRONS_LEFT, active, window, cx),
                            Item::Forward => {
                                return dots(lucide::CHEVRONS_RIGHT, active, window, cx);
                            }
                            Item::Page(number) => number,
                        };
                        let mark = current.then(|| {
                            let ([left, width], opacity) = match (reduced, open) {
                                (true, _) => (place, 1.),
                                (false, true) => (pill, new),
                                (false, false) => (pill, old),
                            };
                            div().absolute().top_0().left(px(left - x)).child(
                                effect(
                                    div()
                                        .h(px(row.size))
                                        .w(px(width))
                                        .rounded_full()
                                        .bg(theme.primary),
                                )
                                // It doesn't grow with the page's number, so undo that.
                                .transform(crate::Transform::new().scale(1. / scale))
                                .opacity(opacity),
                            )
                        });
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .children(mark)
                            .child(text(number.to_string()).tabular().nowrap())
                            .into_any_element()
                    });
                    div().id(id).absolute().left(px(x)).top_0().child(
                        effect(control)
                            .transform(crate::Transform::new().scale(scale))
                            .opacity(opacity),
                    )
                });
                slots.push(slot);
            }

            let previous = (page > 1).then(|| page - 1);
            let next = (page < total).then(|| page + 1);
            let mut nav = div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(gap))
                .role(Role::Navigation)
                .aria_label(aria_label);
            nav.style().refine(&style);
            nav.child(row.arrow(
                "previous",
                lucide::CHEVRON_LEFT,
                previous,
                labels.previous.clone(),
                window,
                cx,
            ))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(px((right - gap).max(0.)))
                    .h(px(row.size))
                    .children(slots),
            )
            .child(row.arrow(
                "next",
                lucide::CHEVRON_RIGHT,
                next,
                labels.next.clone(),
                window,
                cx,
            ))
        })
    }
}

#[cfg(test)]
mod tests;
