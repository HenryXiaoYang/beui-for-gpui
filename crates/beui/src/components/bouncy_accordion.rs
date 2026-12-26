//! An accordion whose rows bounce as they part.

use crate::{
    interaction::focus_visible,
    modal::inert,
    prelude::*,
    reveal::{Reveal, reveal},
};
use gpui::{Corners, FocusHandle};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;

/// Rows of which one at a time is open and parts from the others.
///
/// ```
/// # use beui::{bouncy_accordion::*, prelude::*};
/// BouncyAccordion::new("faq")
///     .item(BouncyAccordionItem::new("price", "What does it cost?").description(text("Nothing.")))
///     .item(BouncyAccordionItem::new("where", "Where does it run?").description(text("Anywhere.")))
///     .default_value("price");
/// ```
#[derive(IntoElement)]
pub struct BouncyAccordion {
    id: ElementId,
    items: Vec<BouncyAccordionItem>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    collapsible: bool,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

/// A row of a [`BouncyAccordion`].
pub struct BouncyAccordionItem {
    id: SharedString,
    label: SharedString,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    icon: Option<AnyElement>,
    disabled: bool,
}

impl BouncyAccordionItem {
    /// `id` is the accordion's value while this row is open, and unique in it. The title is cut
    /// off with an ellipsis when it is too long.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: title.into(),
            title: None,
            description: None,
            icon: None,
            disabled: false,
        }
    }

    /// Shows this in place of the title's text, for a badge or an icon in it. The text still names
    /// the row for assistive technology.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// What the row shows when it opens.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Shown before the title.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Dims the row and stops it from opening.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl BouncyAccordion {
    /// Starts without rows and with none open. Which row is open is kept under `id`, so it must be
    /// unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            default_value: None,
            collapsible: true,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds one row at the bottom. For a whole list use [`items`](Self::items).
    pub fn item(mut self, item: BouncyAccordionItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds rows at the bottom, after those that are already there.
    pub fn items(mut self, items: impl IntoIterator<Item = BouncyAccordionItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Controls which row is open, by its id. Without it the component keeps track itself.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// The row that is open at first, when uncontrolled.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Whether a click on the open row closes it. On by default.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Called with the id of the row that opens, or `None` when the open one closes.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for BouncyAccordion {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const HEADER: f32 = 54.;
const GAP: f32 = 12.;
const RADIUS: f32 = 28.;

/// How a row sits next to its neighbours.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    open: bool,
    starts_group: bool,
    ends_group: bool,
    margin: f32,
}

fn place(index: usize, count: usize, active: Option<usize>) -> Place {
    let open = active == Some(index);
    let after_open = index > 0 && active == Some(index - 1);
    Place {
        open,
        starts_group: open || index == 0 || after_open,
        ends_group: open || index + 1 == count || active == Some(index + 1),
        margin: if index > 0 && (open || after_open) {
            GAP
        } else {
            0.
        },
    }
}

impl RenderOnce for BouncyAccordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("value", cx, |_, _| self.default_value);
            let value = match &self.value {
                Some(value) => value.clone(),
                None => own.read(cx).clone(),
            };
            let controlled = self.value.is_some();
            let count = self.items.len();
            let active = self
                .items
                .iter()
                .position(|item| Some(&item.id) == value.as_ref());
            let still = motion::reduced_motion(cx);
            let spring = |duration: f32, bounce: f32| {
                if still {
                    Transition::NONE
                } else {
                    Transition::spring_for(duration, bounce)
                }
            };
            let toggle = |item: &BouncyAccordionItem| {
                let (id, own, on_change) = (item.id.clone(), own.clone(), self.on_change.clone());
                let (controlling, collapsible) = (value.clone(), self.collapsible);
                move |window: &mut Window, cx: &mut App| {
                    // Two clicks can arrive before the next frame.
                    let now = if controlled {
                        controlling.clone()
                    } else {
                        own.read(cx).clone()
                    };
                    let next = match now.as_ref() == Some(&id) {
                        true if collapsible => None,
                        true => return,
                        false => Some(id.clone()),
                    };
                    if !controlled {
                        own.update(cx, |own, cx| {
                            own.clone_from(&next);
                            cx.notify();
                        });
                    }
                    if let Some(on_change) = &on_change {
                        on_change(next.as_ref(), window, cx);
                    }
                }
            };
            let toggles: Vec<_> = self.items.iter().map(toggle).collect();

            // beUI moves each row on its own spring, not on that of the panels above it, so rows
            // are placed from the top. Until every panel has been measured they just stack.
            let mut top = Some(0.);
            let mut bottom = 0.;
            // Layout rounds each height to a device pixel. Adding those up instead of the exact ones
            // keeps the rows from drifting.
            let scale = window.scale_factor();
            let snap = |y: f32| (y * scale).round() / scale;
            let mut root = div().id(id).w_full();
            root.style().refine(&self.style);
            for (index, (item, toggle)) in self.items.into_iter().zip(toggles).enumerate() {
                let place = place(index, count, active);
                root = window.with_id(item.id.clone(), |window| {
                    let content = spring(
                        if place.open { 0.58 } else { 0.55 },
                        if place.open { 0.32 } else { 0.38 },
                    );
                    let mut row = Row::new(item, place, content, spring(0.42, 0.28), window, cx);
                    let mut margin = place.margin;
                    if let Some(target) = &mut top {
                        *target += place.margin;
                        let y = animated("top", *target, spring(0.55, 0.38), window, cx);
                        margin = snap(y) - bottom;
                        bottom = snap(y) + snap(row.height());
                    }
                    let target = row.panel.target.map(|height| HEADER + f32::from(height));
                    top = top.zip(target).map(|(top, height)| top + height);
                    let radius = |id: &'static str, round: bool, window: &mut _, cx: &mut _| {
                        let radius = if round { RADIUS } else { 0. };
                        px(animated(id, radius, spring(0.55, 0.38), window, cx).max(0.))
                    };
                    let above = radius("radius-above", place.starts_group, window, cx);
                    let below = radius("radius-below", place.ends_group, window, cx);
                    row.radii = Corners {
                        top_left: above,
                        top_right: above,
                        bottom_left: below,
                        bottom_right: below,
                    };
                    root.child(div().mt(px(margin)).child(row.render(toggle, window, cx)))
                });
            }
            root
        })
    }
}

/// One row while it is being put together.
struct Row {
    id: SharedString,
    label: SharedString,
    title: Option<AnyElement>,
    icon: Option<AnyElement>,
    disabled: bool,
    place: Place,
    panel: Reveal,
    chevron: f32,
    radii: Corners<Pixels>,
    focus: FocusHandle,
}

impl Row {
    fn new(
        item: BouncyAccordionItem,
        place: Place,
        transition: Transition,
        turn: Transition,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let muted = cx.theme().muted_foreground;
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
        let focus = focus.read(cx).clone();
        let inside = window.use_keyed_state("content-focus", cx, |_, cx| cx.focus_handle());
        let inside = inside.read(cx).clone();
        if !place.open && inside.contains_focused(window, cx) {
            focus.focus(window, cx);
        }
        let has_panel = item.description.is_some();
        let fade = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            Transition::tween(0.18, Ease::OUT)
        };
        let opacity = animated("fade", if place.open { 1. } else { 0. }, fade, window, cx);
        let content = item.description.map(|description| {
            let content = div()
                .id(SharedString::from(format!("{} content", item.id)))
                .track_focus(&inside)
                .role(gpui::Role::Region)
                .aria_label(item.label.clone())
                .px_5()
                .pb_5()
                .type_px(14., 24.)
                .text_color(muted)
                .child(description);
            inert(effect(content).opacity(opacity), !place.open)
        });
        // beUI keeps a closed panel a pixel high.
        let closed = px(if has_panel { 1. } else { 0. });
        let content = div().children(content);
        let open = place.open && has_panel;
        let panel = reveal("panel", open, closed, transition, content, window, cx);
        let degrees = if place.open { 180. } else { 0. };
        Self {
            id: item.id,
            label: item.label,
            title: item.title,
            icon: item.icon,
            disabled: item.disabled,
            place,
            panel,
            chevron: animated_from("chevron", 0., degrees, turn, window, cx),
            radii: Corners::default(),
            focus,
        }
    }

    /// How tall the card is now, if that is known.
    fn height(&self) -> f32 {
        let panel = self.panel.height.or(self.panel.target);
        HEADER + panel.map_or(0., f32::from)
    }

    fn render(
        self,
        toggle: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let theme = *cx.theme();
        let height = self.height();
        let focused = focus_visible("focus-ring", &self.focus, window, cx) && !self.disabled;
        let header = div()
            .id(self.id)
            .relative()
            .flex()
            .h(px(HEADER))
            .w_full()
            .items_center()
            .gap_4()
            .px_5()
            .role(gpui::Role::Button)
            .aria_label(self.label.clone())
            .aria_expanded(self.place.open)
            // Disabled with the focus, it keeps its place for Tab.
            .track_focus(&self.focus.clone().tab_stop(!self.disabled))
            .map(|this| {
                if self.disabled {
                    this.aria(|node| node.set_disabled())
                } else {
                    this.on_click(move |_, window, cx| toggle(window, cx))
                }
            })
            .children(self.icon.map(|icon| {
                div()
                    .size_7()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.muted_foreground)
                    .child(icon)
            }))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .type_base()
                    .medium()
                    .text_color(theme.foreground)
                    .map(|this| match self.title {
                        Some(title) => this.overflow_hidden().child(title),
                        None => this.child(text(self.label).truncate()),
                    }),
            )
            .child(
                div()
                    .size_6()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        lucide::CHEVRON_DOWN
                            .size_4()
                            .rotate(self.chevron)
                            .text_color(theme.muted_foreground),
                    ),
            )
            .when(focused, |this| {
                this.child(
                    div()
                        .cover()
                        .rounded(px(14.))
                        .border_2()
                        .border_color(theme.muted_foreground),
                )
            });
        let Corners {
            top_left: above,
            bottom_left: below,
            ..
        } = self.radii;
        let measured = self.panel.height.is_some();
        let card = div()
            .overflow_hidden()
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .rounded_t(above)
            .rounded_b(below)
            // While a spring overshoots, a closing card is shorter than its header.
            .when(measured, |this| this.h(px(height.max(0.))))
            .child(header)
            .child(self.panel);
        let card = effect(card).opacity(if self.disabled { 0.5 } else { 1. });
        if focused {
            // Only the outline reaches into the corners.
            card.rounded(self.radii).clip()
        } else {
            card
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::{
        cell::{Cell, RefCell},
        time::Duration,
    };

    #[test]
    fn the_open_row_parts_from_its_neighbours() {
        let rows: Vec<_> = (0..4).map(|index| place(index, 4, Some(1))).collect();
        let groups = rows.iter().map(|row| (row.starts_group, row.ends_group));
        assert_eq!(
            groups.collect::<Vec<_>>(),
            [(true, true), (true, true), (true, false), (false, true)]
        );
        let margins: Vec<_> = rows.iter().map(|row| row.margin).collect();
        assert_eq!(margins, [0., GAP, GAP, 0.]);
    }

    #[test]
    fn closed_rows_are_one_group() {
        let first = place(0, 3, None);
        let last = place(2, 3, None);
        assert_eq!((first.starts_group, first.ends_group), (true, false));
        assert_eq!((last.starts_group, last.ends_group), (false, true));
        assert_eq!(place(1, 3, None).margin, 0.);
    }

    struct Page(Rc<dyn Fn() -> AnyElement>);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let page = div().size_full().child((self.0)());
            crate::interaction::browser_focus(page, window, cx)
        }
    }

    fn stage(
        cx: &mut TestAppContext,
        draw: impl Fn() -> AnyElement + 'static,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(move |_, _| Page(Rc::new(draw)));
        cx.simulate_resize(size(px(400.), px(400.)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Lets frames of 16ms pass, and says how many asked for another one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        (0..count)
            .filter(|_| {
                cx.executor().advance_clock(Duration::from_millis(16));
                let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
                cx.run_until_parked();
                asked > 0
            })
            .count()
    }

    fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
        cx.simulate_click(point(px(x), px(y)), gpui::Modifiers::default());
        frames(cx, 1);
    }

    fn key(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        let keystroke = gpui::Keystroke::parse(key).expect("a key");
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        frames(cx, 1);
    }

    fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
        cx.update(|window, cx| window.focused(cx))
    }

    type Log = Rc<RefCell<Vec<String>>>;

    fn lines(log: &Log) -> String {
        log.take().join(" ")
    }

    /// Rows "0" and up, 54px high while closed. What is in one is 40px high and can be pressed.
    fn rows(state: Rc<Cell<usize>>, log: &Log, count: usize) -> impl Fn() -> AnyElement + use<> {
        let log = log.clone();
        move || {
            let rows = (0..count).map(|row| {
                let pressed = log.clone();
                let inside = div().id("inside").h(px(40.));
                let inside = inside.on_click(move |_, _, _| {
                    pressed.borrow_mut().push(format!("inside {row}"));
                });
                let title = "A title that is far too long ".repeat(9);
                let item = BouncyAccordionItem::new(row.to_string(), title)
                    .disabled(row == 0 && state.get() == 1)
                    .description(inside);
                if row == 1 {
                    item.title(text("A title with a badge"))
                } else {
                    item
                }
            });
            let changed = log.clone();
            BouncyAccordion::new("rows")
                .items(rows)
                .collapsible(state.get() != 2)
                .on_change(move |open, _, _| {
                    let open = open.map_or("none".into(), ToString::to_string);
                    changed.borrow_mut().push(open);
                })
                .into_any_element()
        }
    }

    #[gpui::test]
    fn one_row_at_a_time_is_open(cx: &mut TestAppContext) {
        let (log, state) = (Log::default(), Rc::new(Cell::new(0)));
        let cx = stage(cx, rows(state.clone(), &log, 3));
        click(cx, 20., 20.);
        assert!(frames(cx, 120) < 119, "it comes to rest");
        click(cx, 20., 70.);
        assert_eq!(lines(&log), "0 inside 0");
        // Under 114px of the open row and a gap of 12.
        click(cx, 20., 150.);
        click(cx, 20., 70.);
        assert_eq!(lines(&log), "1", "a closing row takes no input");
        frames(cx, 120);
        click(cx, 20., 90.);
        assert_eq!(lines(&log), "none");
        state.set(2);
        redraw(cx);
        frames(cx, 120);
        click(cx, 20., 20.);
        click(cx, 20., 20.);
        assert_eq!(lines(&log), "0");
    }

    #[gpui::test]
    fn disabled_with_the_focus_it_keeps_its_place(cx: &mut TestAppContext) {
        let (log, state) = (Log::default(), Rc::new(Cell::new(0)));
        let cx = stage(cx, rows(state.clone(), &log, 2));
        key(cx, "tab");
        let first = focused(cx);
        state.set(1);
        redraw(cx);
        key(cx, "enter");
        assert_eq!((focused(cx), lines(&log)), (first.clone(), String::new()));
        key(cx, "tab");
        key(cx, "enter");
        assert_ne!(focused(cx), first);
        assert_eq!(lines(&log), "1");
    }

    #[gpui::test]
    fn rows_can_be_many_or_none(cx: &mut TestAppContext) {
        let log = Log::default();
        let page = rows(Rc::default(), &log, 0);
        let more = rows(Rc::default(), &log, 1000);
        let cx = stage(cx, move || {
            div().child(page()).child(more()).into_any_element()
        });
        click(cx, 20., 70.);
        assert_eq!(lines(&log), "1");
    }

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, _| window.refresh());
        frames(cx, 1);
    }
}
