//! The path to the page one is on.

mod overflow;

use crate::{
    Transform,
    interaction::focus_visible,
    modal::inert,
    motion::{Present, presence_list},
    movement::{Places, placed},
    prelude::*,
};
use gpui::{CursorStyle, FocusHandle, Role, accesskit::AriaCurrent};
use std::rc::Rc;

type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;
type Separator = Rc<dyn Fn() -> AnyElement>;

/// What a [`Breadcrumb`] says for assistive technology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreadcrumbLabels {
    /// Names the whole path. "Breadcrumb" by default.
    pub label: SharedString,
    /// Names the button that shows the steps left out. "Show hidden paths" by default.
    pub show_hidden: SharedString,
}

impl Default for BreadcrumbLabels {
    fn default() -> Self {
        Self {
            label: "Breadcrumb".into(),
            show_hidden: "Show hidden paths".into(),
        }
    }
}

/// A step of a [`Breadcrumb`].
#[derive(Clone)]
pub struct BreadcrumbItem {
    key: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    focus: Option<FocusHandle>,
    /// `None` for the page itself.
    on_click: Option<OnClick>,
}

impl BreadcrumbItem {
    /// A step to go back to. `key` tells it from the others, and which one it is when the path
    /// changes.
    pub fn link(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            on_click: Some(Rc::new(on_click)),
            ..Self::page(key, label)
        }
    }

    /// The page one is on.
    pub fn page(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            focus: None,
            on_click: None,
        }
    }

    /// Goes before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Uses your focus handle. A page can only take the focus from code: give it to the new page
    /// when a link has been followed, or it is lost with the link.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

/// The path to a page, whose steps move softly as it changes. Steps in the middle of a long one
/// are behind a button, which shows them while the pointer is over it.
///
/// It stays in place while pages change: keep its id, and give a step the same key wherever it
/// appears.
///
/// ```
/// # use beui::{breadcrumb::{Breadcrumb, BreadcrumbItem}, prelude::*};
/// # fn go(_: &str) {}
/// Breadcrumb::new("path")
///     .item(BreadcrumbItem::link("home", "Home", |_, _| go("home")).icon(lucide::HOUSE))
///     .item(BreadcrumbItem::link("docs", "Docs", |_, _| go("docs")))
///     .item(BreadcrumbItem::page("intro", "Introduction"));
/// ```
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    max_items: usize,
    separator: Option<Separator>,
    labels: BreadcrumbLabels,
    style: StyleRefinement,
}

impl Breadcrumb {
    /// Starts without steps. Keep the same `id` from page to page, or the steps jump instead of
    /// moving. It must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            max_items: 4,
            separator: None,
            labels: BreadcrumbLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one step at the end of the path. The first one added is the outermost and is never left
    /// out.
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds steps at the end of the path, after those that are already there, from the outermost to
    /// the page itself.
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// How many places there are before steps go behind a button, which takes one itself. 4 by
    /// default and at least 3; `usize::MAX` shows them all.
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = max_items.max(3);
        self
    }

    /// What is between the steps, instead of a chevron. It is drawn in a faint text color.
    pub fn separator<E: IntoElement>(mut self, separator: impl Fn() -> E + 'static) -> Self {
        self.separator = Some(Rc::new(move || separator().into_any_element()));
        self
    }

    /// Replaces what screen readers hear for the path and for the button that shows hidden steps.
    /// Nothing visible changes.
    pub fn labels(mut self, labels: BreadcrumbLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for Breadcrumb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Something in a place of its own: a step, or the button for those left out.
#[derive(Clone)]
enum Slot {
    Item(BreadcrumbItem),
    Hidden(Rc<[BreadcrumbItem]>),
}

impl Slot {
    fn key(&self) -> SharedString {
        match self {
            // Apart from any key an app could think of.
            Self::Hidden(_) => "\0hidden".into(),
            Self::Item(item) => item.key.clone(),
        }
    }
}

/// The first step, those that are left out, and the last ones.
fn slots(items: Vec<BreadcrumbItem>, max_items: usize) -> Vec<Slot> {
    if items.len() <= max_items {
        return items.into_iter().map(Slot::Item).collect();
    }
    let tail = items.len() - (max_items - 2);
    let mut slots = vec![
        Slot::Item(items[0].clone()),
        Slot::Hidden(items[1..tail].into()),
    ];
    slots.extend(items[tail..].iter().cloned().map(Slot::Item));
    slots
}

/// How far a step is below its place when it isn't there yet or any more.
const HIDDEN: f32 = 6.;
const FADE: Transition = Transition::tween(0.2, Ease::OUT);

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let slots = slots(self.items, self.max_items);
            let keys: Vec<_> = slots.iter().map(Slot::key).collect();
            let present = presence_list("items", &keys, FADE, FADE, window, cx);
            // Steps that are on their way out look as they last did.
            let known = window.use_keyed_state("known", cx, |_, _| Vec::<(bool, Slot)>::new());
            let shown: Vec<_> = known.update(cx, |known, _| {
                known.retain(|(_, slot)| present.iter().any(|item| item.key == slot.key()));
                for (nth, slot) in slots.into_iter().enumerate() {
                    let key = slot.key();
                    known.retain(|(_, old)| old.key() != key);
                    known.push((nth > 0, slot));
                }
                let slot = |key: &SharedString| known.iter().find(|(_, slot)| slot.key() == *key);
                present
                    .iter()
                    .filter_map(|item| Some((item.clone(), slot(&item.key)?.clone())))
                    .collect()
            });
            let places = window.use_keyed_state("places", cx, |_, _| Places::default());
            let reduce = motion::reduced_motion(cx);
            let steps: Vec<_> = shown
                .into_iter()
                .map(
                    |(
                        Present {
                            key,
                            presence,
                            initial,
                        },
                        (separated, slot),
                    )| {
                        window.with_id(key.clone(), |window| {
                            let progress = if initial && presence.open {
                                1.
                            } else {
                                presence.progress
                            };
                            let separator = separated.then(|| match &self.separator {
                                Some(separator) => separator(),
                                None => lucide::CHEVRON_RIGHT.size_3p5().into_any_element(),
                            });
                            let content = match slot {
                                Slot::Item(item) => item
                                    .element(presence.open, false, None, window, cx)
                                    .into_any_element(),
                                Slot::Hidden(items) => {
                                    let label = self.labels.show_hidden.clone();
                                    overflow::button(items, label, presence.open, window, cx)
                                }
                            };
                            let step = div()
                                .id(key.clone())
                                .role(Role::ListItem)
                                .relative()
                                .flex()
                                .min_w_0()
                                .max_w_full()
                                .items_center()
                                .gap_1()
                                .children(separator.map(|separator| {
                                    div()
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .text_color(alpha(theme.muted_foreground, 0.5))
                                        .child(separator)
                                }))
                                .child(content);
                            let y = if reduce { 0. } else { HIDDEN * (1. - progress) };
                            let step = effect(inert(step, !presence.open))
                                .transform(Transform::new().translate(0., y))
                                .opacity(progress);
                            let step = div().max_w_full().min_w_0().child(step);
                            placed(step, &places, key, presence.open)
                        })
                    },
                )
                .collect();
            let mut root = div()
                .id(id)
                .min_w_0()
                .role(Role::Navigation)
                .aria_label(self.labels.label)
                .child(
                    div()
                        .id("list")
                        .role(Role::List)
                        .relative()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_1()
                        .type_sm()
                        .child(Places::probe(&places))
                        .children(steps),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

impl BreadcrumbItem {
    /// The step, in the panel of those left out or in the path. `then` follows a click on it. One
    /// that isn't `present` leaves the app's focus handle to the step that comes in its place.
    fn element(
        &self,
        present: bool,
        in_panel: bool,
        then: Option<OnClick>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        window.with_id("step", |window| {
            let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = self.focus.clone().filter(|_| present);
            let focus = focus.unwrap_or_else(|| own.read(cx).clone());
            let ringed = focus_visible("ring", &focus, window, cx);
            let pointer = pointer("pointer", window, cx);
            let link = self.on_click.is_some();
            let (background, color) = match (link, pointer.hovered) {
                (false, _) => (gpui::transparent_black(), theme.foreground),
                (true, false) => (gpui::transparent_black(), theme.muted_foreground),
                (true, true) => (alpha(theme.muted, 0.6), theme.foreground),
            };
            // A link becomes the page, and back, at once.
            let (background, color) =
                window.with_id(if link { "link" } else { "page" }, |window| {
                    (
                        animated("background", background, Transition::CSS, window, cx),
                        animated("color", color, Transition::CSS, window, cx),
                    )
                });
            let label = text(self.label.clone());
            let label = if in_panel || !link {
                label.break_words()
            } else {
                label
            };
            let mut step = div()
                .id("step")
                .relative()
                .flex()
                .min_w_0()
                .min_h_8()
                .items_center()
                .gap_1p5()
                .px_3()
                .rounded_full()
                .medium()
                .bg(background)
                .text_color(color)
                .track_focus(&focus.tab_index(0).tab_stop(link))
                .aria_label(self.label.clone())
                .when(in_panel, |this| this.w_full().py_1())
                .when(ringed, |this| {
                    let ring = if link {
                        // Tailwind's `ring-offset` is white unless a class says otherwise.
                        vec![ring(2., gpui::white()), ring(4., theme.ring)]
                    } else {
                        vec![ring(2., theme.ring)]
                    };
                    this.child(box_shadow(px(9999.), ring))
                })
                .children(self.icon.map(Icon::size_3p5))
                .child(div().min_w_0().child(label));
            if !link {
                let label = self.label.clone();
                step = step.role(Role::Label).aria(move |node| {
                    node.set_value(label.as_ref());
                    node.set_aria_current(AriaCurrent::Page);
                });
            }
            if let Some(on_click) = self.on_click.clone() {
                step = step
                    .role(Role::Link)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| {
                        on_click(window, cx);
                        if let Some(then) = &then {
                            then(window, cx);
                        }
                    });
            }
            pointer.track(step)
        })
    }
}

#[cfg(test)]
mod tests;
