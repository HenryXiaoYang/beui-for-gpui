//! Tabs whose selection glides from one to the next.

mod scroller;

use crate::{
    Transform,
    glide::{Glide, glide},
    interaction::{BoundsTracker, Roving, focus_visible},
    prelude::*,
};
use gpui::{Axis, FocusHandle, Role};
use std::rc::Rc;

/// How the selected tab is marked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    /// A filled shape behind the tab, in a rounded bar.
    #[default]
    Pill,
    /// A line below the tab, on a thin one along the whole row.
    Underline,
    /// Like a pill, in a tighter bar.
    Segment,
}

/// Which tabs show their icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsIcons {
    /// Every tab shows its icon.
    #[default]
    Always,
    /// The icon springs open on the selected tab and folds away on the others.
    Selected,
}

/// The words of [`Tabs`] that no one sees, for screen readers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsLabels {
    /// Name of the arrow at the left of a row that is too wide, "Scroll tabs left" by default.
    pub scroll_left: SharedString,
    /// Name of the arrow at the right of a row that is too wide, "Scroll tabs right" by default.
    pub scroll_right: SharedString,
}

impl Default for TabsLabels {
    fn default() -> Self {
        Self {
            scroll_left: "Scroll tabs left".into(),
            scroll_right: "Scroll tabs right".into(),
        }
    }
}

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A row of tabs, and optionally the panel of the selected one below it.
///
/// Arrow keys, Home and End move the selection. A row that is too wide scrolls, with arrows and
/// faded ends.
///
/// ```
/// # use beui::{tabs::{Tab, Tabs}, prelude::*};
/// Tabs::new("tabs")
///     .default_value("overview")
///     .tab(Tab::new("overview", "Overview"))
///     .tab(Tab::new("activity", "Activity"))
///     .content("overview", text("High-level summary."))
///     .content("activity", text("Recent events."));
/// ```
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    value: Option<SharedString>,
    default_value: SharedString,
    variant: TabsVariant,
    icons: TabsIcons,
    sound: bool,
    aria_label: Option<SharedString>,
    labels: TabsLabels,
    indicator_height: f32,
    tabs: Vec<Tab>,
    contents: Vec<(SharedString, AnyElement)>,
    on_change: Option<OnChange>,
    list_style: StyleRefinement,
    style: StyleRefinement,
}

impl Tabs {
    /// A row without tabs. `id` is unique among its siblings, as the selection is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: SharedString::default(),
            variant: TabsVariant::default(),
            icons: TabsIcons::default(),
            sound: false,
            aria_label: None,
            labels: TabsLabels::default(),
            indicator_height: 1.,
            tabs: Vec::new(),
            contents: Vec::new(),
            on_change: None,
            list_style: StyleRefinement::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The value of the selected tab, for keeping it yourself. Pair it with
    /// [`on_change`](Self::on_change).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The value of the tab that is selected at first. Without it none is, and no panel shows.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Called with a tab's value when it is picked, also when it already was.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// How the selected tab is marked, [`TabsVariant::Pill`] by default.
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Which tabs show their [`icon`](Tab::icon), [`TabsIcons::Always`] by default.
    pub fn icons(mut self, icons: TabsIcons) -> Self {
        self.icons = icons;
        self
    }

    /// Plays a soft tick when another tab is picked.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Names the row of tabs for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Replaces the names of the scroll arrows, which only screen readers hear.
    pub fn labels(mut self, labels: TabsLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Thickness of the line in pixels, 1 by default. Only [`TabsVariant::Underline`] has one.
    pub fn indicator_height(mut self, height: impl Into<Pixels>) -> Self {
        self.indicator_height = f32::from(height.into());
        self
    }

    /// Adds a tab to the right of the ones before it.
    pub fn tab(mut self, tab: Tab) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Adds tabs to the right of the ones before them.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = Tab>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// The panel shown below the row while the tab with this value is selected.
    pub fn content(mut self, value: impl Into<SharedString>, content: impl IntoElement) -> Self {
        self.contents
            .push((value.into(), content.into_any_element()));
        self
    }

    /// Panels by the value of their tab.
    pub fn contents(
        self,
        contents: impl IntoIterator<Item = (impl Into<SharedString>, impl IntoElement)>,
    ) -> Self {
        let add = |this: Self, (value, content)| this.content(value, content);
        contents.into_iter().fold(self, add)
    }

    /// Restyles the row of tabs, such as its background or gap.
    pub fn list_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.list_style = style(self.list_style);
        self
    }
}

impl Styled for Tabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One tab of [`Tabs`]. Its style is that of the button.
pub struct Tab {
    value: SharedString,
    label: SharedString,
    icon: Option<Rc<dyn Fn() -> AnyElement>>,
    disabled: bool,
    indicator_color: Option<Hsla>,
    selected_color: Option<Hsla>,
    press_scale: f32,
    style: StyleRefinement,
}

impl Tab {
    /// `value` tells the tab from the others in [`Tabs::on_change`] and [`Tabs::content`], and is
    /// unique in the row. `label` is its text.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            indicator_color: None,
            selected_color: None,
            press_scale: 1.,
            style: StyleRefinement::default(),
        }
    }

    /// An icon before the label. It is drawn more than once, so this takes a function.
    pub fn icon<E: IntoElement>(mut self, icon: impl Fn() -> E + 'static) -> Self {
        self.icon = Some(Rc::new(move || icon().into_any_element()));
        self
    }

    /// Can't be picked, and the arrow keys skip it. It looks no different by itself, so style it
    /// too.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The color of the pill or underline while this tab is selected.
    pub fn indicator_color(mut self, color: impl Into<Hsla>) -> Self {
        self.indicator_color = Some(color.into());
        self
    }

    /// The color of the label where the pill or underline marks it.
    pub fn selected_color(mut self, color: impl Into<Hsla>) -> Self {
        self.selected_color = Some(color.into());
        self
    }

    /// How large the label is while the tab is held down: Tailwind's `active:scale-*`. As large as
    /// ever by default. Tabs with an underline don't have it.
    pub fn press_scale(mut self, scale: f32) -> Self {
        self.press_scale = scale;
        self
    }
}

impl Styled for Tab {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Settles without overshoot, which in a scrolling row would show as a jump.
const GLIDE: Transition = Transition::spring(245., 36., 1.2);
/// Between a selected tab's icon and its label.
const ICON_GAP: f32 = 6.;

/// How open a tab's icon is.
#[derive(Clone, Copy)]
enum IconFold {
    Open,
    Closed,
    Moving {
        width: f32,
        gap: f32,
        opacity: f32,
        scale: f32,
    },
}

impl IconFold {
    fn animated(open: bool, natural: &BoundsTracker, window: &mut Window, cx: &mut App) -> Self {
        // Its width is known from the second frame on, and doesn't move until then.
        let Some(natural) = natural.get(cx) else {
            return if open { Self::Open } else { Self::Closed };
        };
        let natural = f32::from(natural.size.width).max(1.);
        let transition = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_SWAP
        };
        let mut value = |id: &'static str, opened: f32, closed: f32| {
            let target = if open { opened } else { closed };
            animated(id, target, transition, window, cx)
        };
        let width = value("width", natural, 0.).max(0.);
        Self::Moving {
            width,
            gap: value("gap", ICON_GAP, 0.).max(0.),
            opacity: value("opacity", 1., 0.),
            // An icon shrinks to fit its slot.
            scale: value("scale", 1., 0.6) * (width / natural).min(1.),
        }
    }

    fn draw(self, icon: AnyElement, natural: Option<&BoundsTracker>) -> AnyElement {
        let icon = div()
            .relative()
            .flex_none()
            .children(natural.map(|natural| natural.probe()))
            .child(icon);
        let slot = div().flex().flex_none().items_center().justify_center();
        match self {
            Self::Open => slot.mr(px(ICON_GAP)).child(icon).into_any_element(),
            Self::Closed => slot.w_0().child(icon.opacity(0.)).into_any_element(),
            Self::Moving {
                width,
                gap,
                opacity,
                scale,
            } => effect(slot.w(px(width)).mr(px(gap)).child(icon))
                .opacity(opacity)
                .transform(Transform::new().scale(scale))
                .into_any_element(),
        }
    }
}

/// The parts of a tab that its several copies have in common.
struct TabParts {
    fold: Option<IconFold>,
    natural: BoundsTracker,
    bounds: BoundsTracker,
    focus: FocusHandle,
    ring_shown: bool,
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id, window, |window| self.render_in_scope(window, cx))
    }
}

impl Tabs {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> gpui::Div {
        let theme = *cx.theme();
        let reduced = motion::reduced_motion(cx);
        let seed = self.default_value.clone();
        let own = window.use_keyed_state("value", cx, |_, _| seed);
        let current = self.value.clone().unwrap_or_else(|| own.read(cx).clone());
        let selected = self.tabs.iter().position(|tab| tab.value == current);
        let underline = self.variant == TabsVariant::Underline;
        // The pill of tabs that change width as they are picked goes straight to where the tab
        // will be, or it would squeeze and catch up.
        let ahead = self.icons == TabsIcons::Selected && !underline;

        let own_value = self.value.is_none().then_some(own);
        let (sound, on_change) = (self.sound, self.on_change.clone());
        let before = current.clone();
        let pick: OnChange = Rc::new(move |value, window, cx| {
            if sound && *value != before {
                crate::sounds::SELECT.play(cx);
            }
            if let Some(own) = &own_value {
                own.update(cx, |own, cx| {
                    *own = value.clone();
                    cx.notify();
                });
            }
            if let Some(on_change) = &on_change {
                on_change(value, window, cx);
            }
        });

        let parts: Vec<TabParts> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(index, tab)| {
                window.with_id(tab.value.clone(), |window| {
                    let natural = bounds_tracker("icon", window, cx);
                    let fold = tab.icon.as_ref().map(|_| match self.icons {
                        TabsIcons::Always => IconFold::Open,
                        TabsIcons::Selected => {
                            IconFold::animated(selected == Some(index), &natural, window, cx)
                        }
                    });
                    let focus = focus_handle(window, cx);
                    TabParts {
                        ring_shown: focus_visible("ring", &focus, window, cx),
                        fold,
                        natural,
                        bounds: bounds_tracker("bounds", window, cx),
                        focus,
                    }
                })
            })
            .collect();
        let focus = Roving::new(
            self.tabs
                .iter()
                .zip(&parts)
                .map(|(tab, part)| (part.focus.clone(), !tab.disabled)),
            selected,
        );
        let focused = parts.iter().position(|part| part.focus.is_focused(window));

        let transition = if reduced { Transition::NONE } else { GLIDE };
        let mut glide = glide("indicator", transition, window, cx);
        if ahead {
            glide = glide.springs();
        }

        let row = |surface: bool| {
            let row = div().relative().flex().flex_none().items_center();
            let mut row = match self.variant {
                TabsVariant::Pill => row.gap_1().rounded_full().bg(theme.card).p_1(),
                TabsVariant::Segment => row.rounded_full().bg(theme.card).p_0p5(),
                TabsVariant::Underline => row.gap_1().border_b_1().border_color(theme.border),
            };
            row.style().refine(&self.list_style);
            if !surface {
                row.style().background = None;
            }
            row
        };

        let mut items: Vec<AnyElement> = Vec::with_capacity(self.tabs.len() + 1);
        let mut scales = vec![1.; self.tabs.len()];
        for (index, (tab, part)) in self.tabs.iter().zip(&parts).enumerate() {
            let active = selected == Some(index);
            let target = (active && !ahead).then(|| {
                let target = glide.target(tab.value.clone());
                if underline {
                    target.top_auto().h(px(self.indicator_height))
                } else {
                    target
                }
            });
            let button = if underline {
                underline_tab(tab, part, active, window, cx)
            } else {
                let hover =
                    window.with_id(tab.value.clone(), |window| pointer("hover", window, cx));
                let color = if hover.hovered {
                    theme.foreground
                } else {
                    tab.style.text.color.unwrap_or(theme.muted_foreground)
                };
                if hover.pressed && hover.hovered && !tab.disabled {
                    scales[index] = tab.press_scale;
                }
                let button = pill_tab(tab, part.fold, Some(&part.natural));
                hover.track(button.id(tab.value.clone()).text_color(color))
            };
            let (pick, value) = (pick.clone(), tab.value.clone());
            let button = button
                .role(Role::Tab)
                .aria_label(tab.label.clone())
                .aria_selected(active)
                .aria_disabled(tab.disabled)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(self.tabs.len())
                .track_focus(focus.handle(index))
                .when(!tab.disabled, |this| {
                    this.cursor_pointer()
                        .on_click(move |_, window, cx| pick(&value, window, cx))
                })
                .when(part.ring_shown && !tab.disabled, |this| {
                    let outline = div()
                        .cover()
                        .border_2()
                        .border_color(theme.muted_foreground);
                    this.child(if underline {
                        outline.rounded(px(8.))
                    } else {
                        outline.rounded_full()
                    })
                });
            let item = if underline {
                button
                    .children(target)
                    .child(part.bounds.probe())
                    .into_any_element()
            } else {
                div()
                    .relative()
                    .flex_none()
                    .children(target)
                    .child(part.bounds.probe())
                    .child(scaled(button, scales[index]))
                    .into_any_element()
            };
            items.push(item);
        }
        if ahead {
            items.push(self.settled_row(row(false), selected, &glide));
        }

        let marked = selected.map(|at| &self.tabs[at]);
        let pill = div()
            .size_full()
            .bg(marked
                .and_then(|tab| tab.indicator_color)
                .unwrap_or(theme.primary))
            .when(!underline, |this| this.rounded_full());
        if !underline {
            // The labels again in the color they have on the pill, cut to its shape, so that they
            // change color where it passes.
            let labels = self.tabs.iter().zip(&parts).zip(scales);
            let labels = labels.map(|((tab, part), scale)| {
                let label = pill_tab(tab, part.fold, None)
                    .text_color(tab.selected_color.unwrap_or(theme.primary_foreground));
                scaled(label, scale)
            });
            glide = glide.over(row(false).size_full().children(labels));
        }

        let tabs: Vec<_> = self
            .tabs
            .iter()
            .map(|tab| (tab.value.clone(), !tab.disabled))
            .collect();
        let list = row(true)
            .id("list")
            .role(Role::TabList)
            .when_some(self.aria_label.clone(), |this, label| {
                this.aria_label(label)
            })
            .on_key_down(move |event, window, cx| {
                let Some(at) = focused else {
                    return;
                };
                let mut enabled = (0..tabs.len()).filter(|&at| tabs[at].1);
                let end = match event.keystroke.key.as_str() {
                    _ if event.keystroke.modifiers.modified() => None,
                    "home" => enabled.next(),
                    "end" => enabled.next_back(),
                    _ => None,
                };
                if let Some(end) = end {
                    window.focus(focus.handle(end), cx);
                    cx.stop_propagation();
                }
                let next =
                    end.or_else(|| focus.arrow(at, Some(Axis::Horizontal), event, window, cx));
                if let Some(next) = next {
                    pick(&tabs[next].0, window, cx);
                }
            });
        let list = glide.fill(list, pill, items);

        let mut scroller = scroller::scroller(window, cx);
        scroller.selected = selected;
        scroller.focused = focused;
        scroller.labels = self.labels;
        scroller.surface = (!underline).then_some(theme.card);
        let bounds = parts.iter().map(|part| part.bounds.clone()).collect();
        let list = scroller.wrap(list, bounds, window, cx);

        let content = self
            .contents
            .into_iter()
            .find(|(value, _)| *value == current)
            .map(|(value, content)| {
                let label = selected.map(|at| self.tabs[at].label.clone());
                panel(value, label, content, window, cx)
            });
        let mut root = div().child(list).children(content);
        root.style().refine(&self.style);
        root
    }

    /// The row as it will be when the icons have stopped moving, for placing the pill.
    fn settled_row(&self, row: gpui::Div, selected: Option<usize>, glide: &Glide) -> AnyElement {
        row.absolute()
            .inset_0()
            .invisible()
            .children(self.tabs.iter().enumerate().map(|(index, tab)| {
                let active = selected == Some(index);
                let fold = tab.icon.as_ref().map(|_| {
                    if active {
                        IconFold::Open
                    } else {
                        IconFold::Closed
                    }
                });
                div()
                    .relative()
                    .flex_none()
                    .children(active.then(|| glide.target(tab.value.clone())))
                    .child(pill_tab(tab, fold, None))
            }))
            .into_any_element()
    }
}

fn scaled(button: impl IntoElement, scale: f32) -> impl IntoElement {
    effect(button).transform(Transform::new().scale(scale))
}

fn focus_handle(window: &mut Window, cx: &mut App) -> FocusHandle {
    let handle = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
    handle.read(cx).clone()
}

fn icon_and_label(
    tab: &Tab,
    fold: Option<IconFold>,
    natural: Option<&BoundsTracker>,
) -> [Option<AnyElement>; 2] {
    let icon = tab
        .icon
        .as_ref()
        .zip(fold)
        .map(|(icon, fold)| fold.draw(icon(), natural));
    let label = text(tab.label.clone()).nowrap().into_any_element();
    [icon, Some(label)]
}

/// A tab of the pill and segment variants, without its behavior.
fn pill_tab(tab: &Tab, fold: Option<IconFold>, natural: Option<&BoundsTracker>) -> gpui::Div {
    let mut button = div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .px_3p5()
        .py_1p5()
        .type_sm()
        .medium()
        .rounded_full();
    button.style().refine(&tab.style);
    button.children(icon_and_label(tab, fold, natural).into_iter().flatten())
}

fn underline_tab(
    tab: &Tab,
    part: &TabParts,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    window.with_id(tab.value.clone(), |window| {
        let pointer = pointer("pointer", window, cx);
        let color = if active {
            tab.selected_color.unwrap_or(theme.foreground)
        } else if pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let mut button = div()
            .id(tab.value.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .min_h(px(44.))
            .mb(px(-1.))
            .px_3()
            .pt_1()
            .pb_2p5()
            .type_sm()
            .medium()
            .rounded(px(8.))
            .text_color(color);
        button.style().refine(&tab.style);
        let content = icon_and_label(tab, part.fold, Some(&part.natural));
        pointer.track(button.children(content.into_iter().flatten()))
    })
}

fn panel(
    value: SharedString,
    label: Option<SharedString>,
    content: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let ring_color = alpha(cx.theme().ring, 0.4);
    let rise = if motion::reduced_motion(cx) { 0. } else { 4. };
    let id = ElementId::from(SharedString::from(format!("panel-{value}")));
    window.with_id(id.clone(), |window| {
        let enter = Transition::tween(0.18, Ease::OUT);
        let shown = animated_from("shown", 0., 1., enter, window, cx);
        let focus = focus_handle(window, cx).tab_stop(true);
        let ring_shown = focus_visible("ring", &focus, window, cx);
        let panel = div()
            .id(id)
            .relative()
            .rounded(px(6.))
            .role(Role::TabPanel)
            .when_some(label, |this, label| this.aria_label(label))
            .track_focus(&focus)
            .when(ring_shown, |this| {
                this.child(box_shadow(px(6.), [ring(2., ring_color)]))
            })
            .child(content);
        div().mt_4().child(
            effect(panel)
                .opacity(shown)
                .transform(Transform::new().translate(0., rise * (1. - shown))),
        )
    })
}

#[cfg(test)]
mod tests;
