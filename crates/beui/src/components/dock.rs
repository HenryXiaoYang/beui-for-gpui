//! A dock of icon buttons.

use crate::{
    Filter,
    glide::{Glide, glide},
    interaction::focus_visible,
    prelude::*,
};
use gpui::{ClickEvent, Role, Toggled};

/// A translucent bar of round items, with a highlight that glides to the active one.
///
/// ```
/// # use beui::{dock::{Dock, DockItem, DockSeparator}, prelude::*};
/// Dock::new("dock")
///     .item(DockItem::new("home").aria_label("Home").active(true).on_click(|_, _, _| {})
///         .child(lucide::HOUSE.size_5()))
///     .child(DockSeparator::new())
///     .item(DockItem::new("settings").aria_label("Settings").on_click(|_, _, _| {})
///         .child(lucide::SETTINGS.size_5()));
/// ```
#[derive(IntoElement)]
pub struct Dock {
    id: ElementId,
    size: f32,
    entries: Vec<Entry>,
    style: StyleRefinement,
}

enum Entry {
    Item(Box<DockItem>),
    Other(AnyElement),
}

impl Dock {
    /// `id` is unique among its siblings: where the highlight is and what has focus are kept under
    /// it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: 44.,
            entries: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Width and height of each item in pixels. 44 by default.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = f32::from(size.into());
        self
    }

    /// Adds an item to the right end.
    pub fn item(mut self, item: DockItem) -> Self {
        self.entries.push(Entry::Item(Box::new(item)));
        self
    }

    /// Adds items to the right end, after what the dock already has.
    pub fn items(self, items: impl IntoIterator<Item = DockItem>) -> Self {
        items.into_iter().fold(self, Self::item)
    }
}

/// Adds things between the items, such as a [`DockSeparator`].
impl ParentElement for Dock {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.entries.extend(elements.into_iter().map(Entry::Other));
    }
}

impl Styled for Dock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Dock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let spring = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                motion::SPRING_LAYOUT
            };
            let glide = glide("pill", spring, window, cx);
            let entries: Vec<AnyElement> = self
                .entries
                .into_iter()
                .map(|entry| match entry {
                    Entry::Item(item) => item.render(self.size, &glide, window, cx),
                    Entry::Other(element) => element,
                })
                .collect();
            let pill = div().size_full().rounded_full().bg(alpha(theme.muted, 0.6));
            let mut dock = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_end()
                .gap_1p5()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(alpha(theme.card, 0.8))
                .px_2()
                .py_1();
            dock.style().refine(&self.style);
            let cast = shadow(0., 25., 50., -12., gpui::black().opacity(0.25));
            let dock = dock.child(box_shadow(px(9999.), [cast]).border(1.));
            effect(glide.fill(dock, pill, entries))
                .rounded(px(9999.))
                .backdrop(Filter::Blur(24.))
        })
    }
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A round slot of a [`Dock`]. With [`on_click`](Self::on_click) it is a button; without, it holds
/// a link or button of your own.
pub struct DockItem {
    id: ElementId,
    active: Option<bool>,
    aria_label: Option<SharedString>,
    on_click: Option<OnClick>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DockItem {
    /// `id` tells the items of one dock apart.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            active: None,
            aria_label: None,
            on_click: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Whether the dock's highlight is here. A button with this is announced as one that stays
    /// pressed.
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Names the button for screen readers. Does nothing without [`on_click`](Self::on_click), as
    /// the item is no button then.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Makes the item a button. Called for a click, and for Enter or Space while it has focus.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    fn render(self, size: f32, glide: &Glide, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let target =
            (self.active == Some(true)).then(|| glide.target(self.id.clone()).inset(px(2.)));
        let mut item = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(size))
            .rounded_full()
            .text_color(theme.foreground)
            .children(target);
        if let Some(on_click) = self.on_click {
            let (focus, ring_shown) = window.with_id(self.id, |window| {
                let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                let focus = focus.read(cx).clone().tab_stop(true);
                let ring_shown = focus_visible("ring", &focus, window, cx);
                (focus, ring_shown)
            });
            item = item
                .track_focus(&focus)
                .cursor_pointer()
                .role(Role::Button)
                .when_some(self.active, |this, active| {
                    this.aria_toggled(if active {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                })
                .when_some(self.aria_label, |this, label| this.aria_label(label))
                .when(ring_shown, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(9999.), rings))
                })
                .on_click(on_click);
        }
        item.style().refine(&self.style);
        item.children(self.children).into_any_element()
    }
}

impl ParentElement for DockItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for DockItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A thin line between groups of items.
#[derive(Default, IntoElement)]
pub struct DockSeparator {
    style: StyleRefinement,
}

impl DockSeparator {
    /// A line 1px wide and 24px high. Add it between items with [`child`](ParentElement::child).
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for DockSeparator {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DockSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut line = div()
            .flex_none()
            .self_center()
            .mx_1()
            .h_6()
            .w(px(1.))
            .bg(cx.theme().border);
        line.style().refine(&self.style);
        line
    }
}
