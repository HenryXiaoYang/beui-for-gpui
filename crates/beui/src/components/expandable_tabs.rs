//! A bar of icon tabs that opens into a panel.

use crate::{
    Transform, interaction::focus_visible, motion::presence_list, overlay::overlay, prelude::*,
};
use gpui::{AvailableSpace, Role, Size};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;
type Content = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A bar of icons. Pressing one opens its panel above the bar and shows its label; pressing it
/// again, pressing outside or Escape closes the panel.
///
/// It grows upwards, so align it to the bottom of its place.
///
/// ```
/// # use beui::{expandable_tabs::{ExpandableTabs, ExpandableTabsItem}, prelude::*};
/// ExpandableTabs::new("nav").item(
///     ExpandableTabsItem::new("inbox", "Inbox")
///         .icon(lucide::INBOX)
///         .content(|_, _| div().w(px(240.)).child(text("Nothing new."))),
/// );
/// ```
#[derive(IntoElement)]
pub struct ExpandableTabs {
    id: ElementId,
    items: Vec<ExpandableTabsItem>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_change: Option<OnChange>,
    aria_label: SharedString,
    style: StyleRefinement,
}

impl ExpandableTabs {
    /// `id` is unique among its siblings: which tab is open is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            aria_label: "Navigation tabs".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a tab to the right end.
    pub fn item(mut self, item: ExpandableTabsItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds tabs to the right end, after those there are.
    pub fn items(mut self, items: impl IntoIterator<Item = ExpandableTabsItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Makes it controlled: the id of the open tab, or `None` for only the bar. Change it in
    /// [`on_change`](Self::on_change).
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// The id of the tab that is open at first.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Called with the id of the tab that opens, or `None` when the panel closes.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Names the bar for screen readers, "Navigation tabs" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }
}

impl Styled for ExpandableTabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One tab of [`ExpandableTabs`].
pub struct ExpandableTabsItem {
    id: SharedString,
    label: SharedString,
    icon: Option<AnyElement>,
    content: Content,
}

impl ExpandableTabsItem {
    /// `id` is unique in the bar, for `value` and `on_change`. `label` shows beside the icon while
    /// the tab is open, and names the tab and its panel for screen readers.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            content: Box::new(|_, _| gpui::Empty.into_any_element()),
        }
    }

    /// The tab's icon, 16 pixels wide.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// The panel, which should have a width of its own. All of them are measured to find the size
    /// of the open shell, so this is called often.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Box::new(move |window, cx| content(window, cx).into_any_element());
        self
    }
}

const BAR: f32 = 52.;
const TAB: f32 = 32.;
const BAR_PADDING: f32 = 16.;
const BAR_GAP: f32 = 4.;
/// Both sides of the shell's border.
const BORDER: f32 = 2.;
const LABEL_GAP: f32 = 7.;
/// The open tab's padding and icon.
const ACTIVE_TAB: f32 = 10. + 16. + 16.;
/// The bar and the gap that keeps the panel off it.
const DOCK: f32 = BAR + 4.;

/// The size of the shell around only the bar.
fn closed_size(tabs: usize) -> [f32; 2] {
    let gaps = tabs.saturating_sub(1) as f32 * BAR_GAP;
    [
        tabs as f32 * TAB + gaps + BAR_PADDING + BORDER,
        BAR + BORDER,
    ]
}

/// The size of the shell around the largest of the panels, the same for all of them.
fn open_size(panels: impl IntoIterator<Item = [f32; 2]>, closed: [f32; 2]) -> [f32; 2] {
    panels.into_iter().fold(closed, |[width, height], panel| {
        [
            width.max(panel[0] + BAR_PADDING + BORDER),
            height.max(panel[1] + 8. + DOCK + BORDER),
        ]
    })
}

/// What `element` takes up when nothing limits it, in whole pixels like `offsetWidth`.
fn natural_size(mut element: AnyElement, window: &mut Window, cx: &mut App) -> [f32; 2] {
    let any = Size {
        width: AvailableSpace::MaxContent,
        height: AvailableSpace::MaxContent,
    };
    let size = element.layout_as_root(any, window, cx);
    [size.width, size.height].map(|side| f32::from(side).round())
}

impl RenderOnce for ExpandableTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id, window, |window| self.render_in_scope(window, cx))
    }
}

impl ExpandableTabs {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let reduced = motion::reduced_motion(cx);
        let seed = self.default_value.clone();
        let own = window.use_keyed_state("value", cx, |_, _| seed);
        let current = match &self.value {
            Some(value) => value.clone(),
            None => own.read(cx).clone(),
        };
        let active = current.filter(|id| self.items.iter().any(|item| item.id == *id));
        let own_value = self.value.is_none().then_some(own);
        let on_change = self.on_change.clone();
        let set: OnChange = Rc::new(move |value, window, cx| {
            if let Some(own) = &own_value {
                own.update(cx, |own, cx| {
                    *own = value.cloned();
                    cx.notify();
                });
            }
            if let Some(on_change) = &on_change {
                on_change(value, window, cx);
            }
        });

        let shell = |transition| {
            if reduced {
                Transition::NONE
            } else {
                transition
            }
        };
        let closed = closed_size(self.items.len());
        let target = if active.is_some() {
            let panels: Vec<_> = self
                .items
                .iter()
                .map(|item| {
                    let content = window.with_id(scoped("measure", &item.id), |window| {
                        (item.content)(window, cx)
                    });
                    natural_size(div().child(content).into_any_element(), window, cx)
                })
                .collect();
            open_size(panels, closed)
        } else {
            closed
        };
        let size = animated_from(
            "shell",
            closed,
            target,
            shell(Transition::spring_for(0.58, 0.06)),
            window,
            cx,
        );

        let panels = self.panels(&active, window, cx);
        let bounds = bounds_tracker("bounds", window, cx);
        let mut bar = div()
            .id("bar")
            .role(Role::TabList)
            .aria_label(self.aria_label)
            .aria_orientation(gpui::Orientation::Horizontal)
            .absolute()
            .bottom_0()
            .left_0()
            .w_full()
            .h(px(BAR))
            .p_2()
            .flex()
            .items_center()
            .justify_between()
            .gap_1();
        let count = self.items.len();
        for (index, item) in self.items.into_iter().enumerate() {
            let is_active = active.as_ref() == Some(&item.id);
            let place = [index + 1, count];
            bar = bar.child(tab(item, place, is_active, set.clone(), window, cx));
        }

        let mut root = div()
            .relative()
            .flex_none()
            .w(px(size[0]))
            .h(px(size[1]))
            .rounded(px(26.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.card);
        root.style().refine(&self.style);
        let root = root.child(bounds.probe()).child(panels).child(bar);
        // At rest everything is clear of the corners.
        let root = if size == target {
            effect(root)
        } else {
            effect(root).rounded(px(26.)).clip()
        };
        div()
            .flex()
            .flex_none()
            .child(root)
            .when(active.is_some(), |this| {
                this.child(
                    overlay("dismiss", gpui::Empty)
                        .panel(&bounds)
                        .on_dismiss(move |_, window, cx| set(None, window, cx)),
                )
            })
    }

    /// The open panel and those that are leaving, clipped to the room above the bar.
    fn panels(
        &self,
        active: &Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let reduced = motion::reduced_motion(cx);
        let enter = if reduced {
            Transition::tween(0.15, Ease::OUT)
        } else {
            Transition::spring_for(0.46, 0.08)
        };
        let exit = Transition::tween(0.08, Ease::OUT);
        // Offset, scale, opacity and blur.
        let there = [0., 1., 1., 0.];
        let (before, after) = if reduced {
            ([0., 1., 0., 0.], [0., 1., 0., 0.])
        } else {
            ([-8., 0.98, 0., 4.], [-6., 0.98, 0., 4.])
        };
        let present = presence_list("panels", active.as_slice(), enter, exit, window, cx);
        let mut blurred = false;
        let panels: Vec<AnyElement> = present
            .into_iter()
            .filter_map(|panel| {
                // A tab that was taken away has no panel to show.
                let item = self.items.iter().find(|item| item.id == panel.key)?;
                let id = scoped("panel", &item.id);
                Some(window.with_id(id.clone(), |window| {
                    let from = if panel.initial { there } else { before };
                    let (to, transition) = if panel.presence.open {
                        (there, enter)
                    } else {
                        (after, exit)
                    };
                    let [y, scale, opacity, blur] =
                        animated_from("look", from, to, transition, window, cx);
                    blurred |= blur > 0.;
                    let content = div()
                        .id(id)
                        .absolute()
                        .top_2()
                        .left_2()
                        .role(Role::TabPanel)
                        .aria_label(item.label.clone())
                        .child((item.content)(window, cx));
                    effect(content)
                        .origin(0.5, 0.)
                        .transform(Transform::new().translate(0., y).scale(scale))
                        .opacity(opacity)
                        .blur(blur.max(0.))
                        .into_any_element()
                }))
            })
            .collect();
        let room = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom(px(DOCK))
            .children(panels);
        if blurred {
            // GPUI's own clip would cut the panels before they are blurred.
            effect(room).clip().into_any_element()
        } else {
            room.overflow_hidden().into_any_element()
        }
    }
}

fn scoped(prefix: &str, id: &SharedString) -> ElementId {
    SharedString::from(format!("{prefix}-{id}")).into()
}

fn tab(
    item: ExpandableTabsItem,
    [position, count]: [usize; 2],
    active: bool,
    set: OnChange,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let reduced = motion::reduced_motion(cx);
    let id = item.id.clone();
    window.with_id(id.clone(), |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone().tab_stop(true);
        let ring_shown = focus_visible("ring", &focus, window, cx);

        // Measured by itself, because GPUI's layout rounds text up to a device pixel.
        let mut style = window.text_style();
        style.font_size = px(14.).into();
        style.font_weight = gpui::FontWeight::MEDIUM;
        let line = text(item.label.clone()).shape(&style, window);
        let label_width = line.wrap(None, None)[0].width.round();
        let unless_reduced = |transition| {
            if reduced {
                Transition::NONE
            } else {
                transition
            }
        };
        // The widths are measured after the first render in beUI, so a tab that starts out open
        // still slides its label in.
        let (width, closed_width) = if active {
            (ACTIVE_TAB + LABEL_GAP + label_width, ACTIVE_TAB + LABEL_GAP)
        } else {
            (TAB, TAB)
        };
        let width = animated_from(
            "width",
            closed_width,
            width,
            unless_reduced(Transition::spring_for(0.46, 0.04)),
            window,
            cx,
        );
        let blurred = if reduced { 0. } else { 3. };
        // Width, opacity, gap and blur.
        let (from, to, transition) = if active {
            (
                [0., 1., LABEL_GAP, 0.],
                [label_width, 1., LABEL_GAP, 0.],
                Transition::spring_for(0.38, 0.03),
            )
        } else {
            let closed = [0., 0., 0., blurred];
            (closed, closed, Transition::tween(0.16, Ease::OUT))
        };
        let transition = unless_reduced(transition);
        let [slot, opacity, gap, blur] = animated_from("label", from, to, transition, window, cx);
        let label = effect(
            // Shrinks while the tab is still too narrow for it.
            div()
                .w(px(slot.max(0.)))
                .ml(px(gap.max(0.)))
                .overflow_hidden()
                .type_sm()
                .medium()
                .child(text(item.label.clone()).nowrap()),
        )
        .opacity(opacity)
        .blur(blur.max(0.));

        let color = if active || pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let pill = div()
            .cover()
            .rounded(px(18.))
            .bg(alpha(theme.foreground, 0.1));
        let button = div()
            .id(id.clone())
            .relative()
            .flex()
            .size_full()
            .items_center()
            .overflow_hidden()
            .rounded(px(18.))
            .text_color(color)
            .map(|this| {
                if active {
                    this.pl(px(10.)).pr_4()
                } else {
                    this.px_2().justify_center()
                }
            })
            .role(Role::Tab)
            .aria_label(item.label.clone())
            .aria_selected(active)
            .aria_position_in_set(position)
            .aria_size_of_set(count)
            .cursor_pointer()
            .track_focus(&focus)
            .on_click(move |_, window, cx| set((!active).then_some(&id), window, cx))
            .when(active, |this| this.child(pill))
            .child(div().flex_none().children(item.icon))
            .when(opacity > 0., |this| this.child(label));
        div()
            .relative()
            .flex_none()
            .h_9()
            .w(px(if active {
                width.max(0.)
            } else {
                width.max(TAB)
            }))
            .when(ring_shown, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                this.child(box_shadow(px(18.), rings))
            })
            .child(pointer.track(button))
    })
}

#[cfg(test)]
mod tests;
