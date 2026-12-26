//! Bloom menu.

#[cfg(test)]
mod tests;

use crate::{
    Transform,
    interaction::{BoundsTracker, focus_visible},
    overlay::{Dismiss, overlay},
    prelude::*,
};
use gpui::{Entity, FocusHandle, Role, accesskit::HasPopup, relative};
use std::{collections::HashMap, rc::Rc};

/// An entry of a [`BloomMenu`].
#[derive(Clone, Debug, PartialEq)]
pub struct BloomItem {
    label: SharedString,
    icon: Icon,
}

impl BloomItem {
    /// `label` has to be unique in the menu, and is what [`BloomMenu::on_select`] is given.
    pub fn new(label: impl Into<SharedString>, icon: Icon) -> Self {
        Self {
            label: label.into(),
            icon,
        }
    }
}

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A button that grows into a menu from its middle, in every direction. Its items show up from the
/// middle outwards. The layout around it stays as it is.
///
/// The arrow keys walk the grid, and Escape, Tab or a press outside close it.
///
/// ```
/// # use beui::{bloom_menu::*, prelude::*};
/// BloomMenu::new("create")
///     .items([
///         BloomItem::new("Doc", lucide::FILE_TEXT),
///         BloomItem::new("Table", lucide::TABLE),
///     ])
///     .on_select(|label, _, _| println!("{label}"));
/// ```
#[derive(IntoElement)]
pub struct BloomMenu {
    id: ElementId,
    items: Vec<BloomItem>,
    /// `items` are still the default ones.
    by_default: bool,
    label: SharedString,
    close_label: SharedString,
    on_select: Option<OnSelect>,
    style: StyleRefinement,
}

impl BloomMenu {
    /// Has the text "Create" and six sample items until you set [`label`](Self::label) and
    /// [`items`](Self::items). `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: vec![
                BloomItem::new("Doc", lucide::FILE_TEXT),
                BloomItem::new("Board", lucide::LAYOUT_GRID),
                BloomItem::new("Table", lucide::TABLE),
                BloomItem::new("Folder", lucide::FOLDER_CLOSED),
                BloomItem::new("Reminder", lucide::BELL),
                BloomItem::new("Link", lucide::LINK),
            ],
            by_default: true,
            label: "Create".into(),
            close_label: "Close menu".into(),
            on_select: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds one entry, as [`items`](Self::items) does for several. The first one replaces the
    /// samples.
    pub fn item(self, item: BloomItem) -> Self {
        self.items([item])
    }

    /// The entries, in rows of three, in place of the default ones: six things to create.
    pub fn items(mut self, items: impl IntoIterator<Item = BloomItem>) -> Self {
        if std::mem::take(&mut self.by_default) {
            self.items.clear();
        }
        self.items.extend(items);
        self
    }

    /// The text of the button and the title of the menu. "Create" by default.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Names the close button. "Close menu" by default.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    /// Called with the label of the item that is picked, before the menu closes.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for BloomMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Folder-open feel: a touch of overshoot as the panel expands, kept subtle.
const MORPH: Transition = Transition::spring(300., 32., 0.9);
const TRIGGER: [f32; 2] = [144., 44.];
const COLUMNS: usize = 3;
/// The height that menus of up to this height are centred in.
const SPACE: f32 = 300.;

/// Left, top, width and height from the trigger's top left corner, and the corner radius.
type Shape = [f32; 5];

const CLOSED: Shape = [0., 0., TRIGGER[0], TRIGGER[1], 22.];

fn opened(width: f32, height: f32) -> Shape {
    let top = (TRIGGER[1] - SPACE) / 2. + (SPACE - height).max(0.) / 2.;
    [(TRIGGER[0] - width) / 2., top, width, height, 24.]
}

struct Menu {
    open: bool,
    /// Counts how often it opened or closed. Each time the shape starts from where it is.
    moves: usize,
    from: Shape,
    shape: Shape,
    /// Counts how often the panel came up from nothing, which is when its content animates in.
    blooms: usize,
    panel_shown: bool,
    active: Option<SharedString>,
    /// Focus was in the panel in the last frame.
    had_focus: bool,
    trigger: FocusHandle,
    panel: FocusHandle,
    close: FocusHandle,
    items: HashMap<SharedString, FocusHandle>,
}

impl Menu {
    fn set_open(&mut self, open: bool, cx: &mut gpui::Context<Self>) {
        if self.open == open {
            return;
        }
        self.open = open;
        self.moves += 1;
        self.from = self.shape;
        if open {
            self.active = None;
            if !self.panel_shown {
                self.blooms += 1;
            }
        }
        cx.notify();
    }

    fn open(this: &Entity<Self>, first: Option<SharedString>, window: &mut Window, cx: &mut App) {
        this.update(cx, |menu, cx| menu.set_open(true, cx));
        if let Some(first) = first {
            Self::focus_item(this, &first, window, cx);
        }
    }

    /// Gives focus back to the trigger: at once if it is `back`, and else if nothing takes it.
    fn close(this: &Entity<Self>, back: bool, window: &mut Window, cx: &mut App) {
        let menu = this.read(cx);
        let (trigger, held) = (
            menu.trigger.clone(),
            menu.panel.contains_focused(window, cx),
        );
        this.update(cx, |menu, cx| {
            menu.had_focus = false;
            menu.set_open(false, cx);
        });
        if back && held {
            trigger.focus(window, cx);
        } else if held {
            let focused = window.focused(cx);
            window.defer(cx, move |window, cx| {
                if window.focused(cx) == focused {
                    trigger.focus(window, cx);
                }
            });
        }
    }

    fn focus_item(this: &Entity<Self>, label: &SharedString, window: &mut Window, cx: &mut App) {
        let focus = this.update(cx, |menu, cx| {
            menu.active = Some(label.clone());
            cx.notify();
            let handle = || cx.focus_handle();
            menu.items
                .entry(label.clone())
                .or_insert_with(handle)
                .clone()
        });
        focus.focus(window, cx);
    }
}

/// Where an arrow key goes from `active` in the grid. It stays where it is at the edges.
fn step(key: &str, active: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let by = match key {
        "right" => 1,
        "left" => -1,
        "down" => COLUMNS as isize,
        "up" => -(COLUMNS as isize),
        "home" => return Some(0),
        "end" => return Some(last),
        _ => return None,
    };
    let to = active.checked_add_signed(by).filter(|to| *to <= last);
    Some(to.unwrap_or(active))
}

impl RenderOnce for BloomMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        crate::scope::scoped(self.id.clone(), window, |window| {
            let menu = window.use_keyed_state("menu", cx, |_, cx| Menu {
                open: false,
                moves: 0,
                from: CLOSED,
                shape: CLOSED,
                blooms: 0,
                panel_shown: false,
                active: None,
                had_focus: false,
                trigger: cx.focus_handle(),
                panel: cx.focus_handle(),
                close: cx.focus_handle(),
                items: HashMap::new(),
            });
            let reduce = motion::reduced_motion(cx);
            let morph = if reduce {
                Transition::tween(0.15, Ease::CSS_OUT)
            } else {
                MORPH
            };
            let moves = menu.read(cx).moves;
            let start = if moves == 0 { 1000. } else { 0. };
            let progress = animated_from(("morph", moves), start, 1000., morph, window, cx) / 1000.;
            let still = progress == 1.;

            let view = f32::from(window.viewport_size().width);
            let width = (view * 0.86).min(420.);
            let content = bounds_tracker("content", window, cx);
            let rows = self.items.len().div_ceil(COLUMNS) as f32;
            let height = content
                .get(cx)
                .map_or(44. + rows * 97., |bounds| f32::from(bounds.size.height));
            let full = opened(width, height + 2.);
            let (open, shape) = menu.update(cx, |menu, _| {
                let to = if menu.open { full } else { CLOSED };
                menu.shape =
                    std::array::from_fn(|i| menu.from[i] + (to[i] - menu.from[i]) * progress);
                if still {
                    menu.shape = to;
                }
                menu.panel_shown = menu.open || !still;
                (menu.open, menu.shape)
            });
            self.follow_focus(&menu, open, window, cx);

            let (coming, going) = if still {
                (1., 0.)
            } else {
                motion::crossfade(progress)
            };
            let trigger = (!open || !still).then(|| {
                let opacity = if open { going } else { coming };
                self.trigger(&menu, open, shape, opacity, window, cx)
            });
            let panel = (open || !still).then(|| {
                let opacity = if open { coming } else { going };
                self.panel(&menu, open, shape, full, opacity, &content, window, cx)
            });
            // The one that comes is on top.
            let layers = if open {
                [trigger, panel]
            } else {
                [panel, trigger]
            };
            let layers = div().cover().children(layers.into_iter().flatten());

            let mut root = div()
                .relative()
                .flex_none()
                .w(px(TRIGGER[0]))
                .h(px(TRIGGER[1]));
            root.style().refine(&self.style);
            // While it is larger than its place it is above what comes after it.
            if still && !open {
                return root.child(layers);
            }
            root.child(gpui::deferred(layers)).when(open, |this| {
                let bounds = bounds_tracker("panel-bounds", window, cx);
                // Draws nothing: it only waits for Escape and presses outside.
                let layer = overlay("dismiss", div()).panel(&bounds).on_dismiss(
                    move |reason, window, cx| {
                        Menu::close(&menu, reason == Dismiss::Escape, window, cx);
                    },
                );
                this.child(layer)
            })
        })
    }
}

impl BloomMenu {
    /// Focus that goes elsewhere from the open menu closes it, as a press outside does. If the item
    /// that has it goes, the first one takes over.
    fn follow_focus(&self, menu: &Entity<Menu>, open: bool, window: &mut Window, cx: &mut App) {
        let lost = menu.update(cx, |menu, _| {
            let here = |label: &SharedString| self.items.iter().any(|item| item.label == *label);
            menu.items.retain(|label, _| here(label));
            let gone = menu.active.as_ref().is_some_and(|active| !here(active));
            if gone {
                menu.active = None;
            }
            gone && menu.had_focus
        });
        if lost {
            let first = self.items.first().map(|item| item.label.clone());
            let menu = menu.clone();
            window.defer(cx, move |window, cx| match first {
                Some(first) => Menu::focus_item(&menu, &first, window, cx),
                None => menu.read(cx).panel.clone().focus(window, cx),
            });
            return;
        }
        let inside = menu.read(cx).panel.contains_focused(window, cx);
        let elsewhere = window.focused(cx).is_some() && !inside;
        let left = menu.update(cx, |menu, _| {
            let had = std::mem::replace(&mut menu.had_focus, open && inside);
            open && had && elsewhere
        });
        if left {
            let menu = menu.clone();
            window.defer(cx, move |window, cx| Menu::close(&menu, false, window, cx));
        }
    }

    fn trigger(
        &self,
        menu: &Entity<Menu>,
        open: bool,
        shape: Shape,
        opacity: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let focus = menu.read(cx).trigger.clone();
        let pointer = pointer("trigger-pointer", window, cx);
        let pressed = pointer.pressed && !open && !motion::reduced_motion(cx);
        let tap = Transition::spring(550., 30., 1.);
        let press = if pressed { 0.97 } else { 1. };
        let press = animated("trigger-press", press, tap, window, cx);
        let ringed = focus_visible("trigger-ring", &focus, window, cx) && !open;
        let [x, y, width, height, _] = shape;
        let scale = [width / TRIGGER[0], height / TRIGGER[1]];
        // The label keeps its distance from the corner of the box as it comes, and its place on
        // the page as it goes.
        let label = if open { [0., 0.] } else { [x, y] };
        let first = self.items.first().map(|item| item.label.clone());
        let (click, key) = (menu.clone(), menu.clone());
        let (click_first, key_first) = (first.clone(), first);
        let hit = div()
            .id("trigger")
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(width))
            .h(px(height))
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_expanded(open)
            .aria(|node| node.set_has_popup(HasPopup::Menu));
        let hit = pointer.track(hit);
        let hit = if open {
            hit
        } else {
            hit.track_focus(&focus.tab_stop(true))
                .on_click(move |_, window, cx| {
                    Menu::open(&click, click_first.clone(), window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    if matches!(event.keystroke.key.as_str(), "down" | "up") {
                        cx.stop_propagation();
                        Menu::open(&key, key_first.clone(), window, cx);
                    }
                })
        };
        let body = div()
            .cover()
            .when(ringed, |this| this.child(outline(shape, scale, theme.ring)))
            .child(surface(shape, scale, cx))
            .child(
                div()
                    .absolute()
                    .left(px(label[0]))
                    .top(px(label[1]))
                    .w(px(TRIGGER[0]))
                    .h(px(TRIGGER[1]))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .type_sm()
                    .medium()
                    .text_color(theme.foreground)
                    .child(text(self.label.clone()).nowrap())
                    .child(lucide::PLUS.size_4()),
            );
        let body = effect(body)
            .opacity(opacity)
            .transform(Transform::new().scale(press));
        div()
            .cover()
            .child(hit)
            .child(div().cover().child(body))
            .into_any_element()
    }

    #[expect(clippy::too_many_arguments, reason = "all of it is the menu's")]
    fn panel(
        &self,
        menu: &Entity<Menu>,
        open: bool,
        shape: Shape,
        full: Shape,
        opacity: f32,
        content: &BoundsTracker,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let state = menu.read(cx);
        let (panel, close, blooms) = (state.panel.clone(), state.close.clone(), state.blooms);
        let bounds = bounds_tracker("panel-bounds", window, cx);
        let scale = [shape[2] / full[2], shape[3] / full[3]];
        let [x, y] = if open {
            [shape[0], shape[1]]
        } else {
            [full[0], full[1]]
        };
        let delay = |seconds| if reduce { 0. } else { seconds };

        // Shown from the middle of the grid outwards to all four corners.
        let iris = Transition::tween(0.45, Ease::OUT).delay(delay(0.08));
        let start = if reduce { 1. } else { 0. };
        let iris = animated_from(("iris", blooms), start, 1., iris, window, cx);
        let grid = self.grid(menu, open, window, cx);
        let grid = if iris == 1. {
            grid
        } else {
            let [across, down] = [0.34, 0.45].map(|inset| relative(inset * (1. - iris)));
            let hole = div().size_full().relative().child(
                div()
                    .absolute()
                    .left(across)
                    .right(across)
                    .top(down)
                    .bottom(down)
                    .bg(gpui::black()),
            );
            effect(grid).mask(hole).into_any_element()
        };

        let ringed = focus_visible("close-ring", &close, window, cx);
        let hover = pointer("close-pointer", window, cx);
        let color = if hover.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("close-color", color, Transition::CSS, window, cx);
        let on_close = menu.clone();
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(theme.border)
            .px_4()
            .py_3()
            .child(
                div()
                    .type_sm()
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text(self.label.clone())),
            )
            .child(
                hover
                    .track(div().id("close"))
                    .relative()
                    .flex_none()
                    .rounded_full()
                    .text_color(color)
                    .cursor_pointer()
                    .role(Role::Button)
                    .aria_label(self.close_label.clone())
                    .when(open, |this| this.track_focus(&close.tab_stop(true)))
                    .on_click(move |_, window, cx| Menu::close(&on_close, true, window, cx))
                    .when(ringed, |this| {
                        this.child(box_shadow(px(8.), [ring(2., theme.ring)]))
                    })
                    .child(lucide::X.size_4()),
            );

        let fade = Transition::tween(0.2, Ease::CSS_OUT).delay(delay(0.12));
        let fade = animated_from(("fade", blooms), 0., 1., fade, window, cx);
        // What is inside the border, as far as the box has grown.
        let inside = [
            shape[0] + scale[0],
            shape[1] + scale[1],
            shape[2] - 2. * scale[0],
            shape[3] - 2. * scale[1],
        ];
        let content = div()
            .absolute()
            .left(px(x + 1. - inside[0]))
            .top(px(y + 1. - inside[1]))
            .w(px(full[2] - 2.))
            .child(content.probe())
            .child(effect(div().w_full().child(header).child(grid)).opacity(fade));
        let clip = effect(div().size_full().relative().child(content))
            .rounded(px(shape[4] - scale[0].min(scale[1])))
            .clip();
        let body = div()
            .cover()
            .child(surface(shape, scale, cx))
            .child(at(inside).child(clip));
        // The box it has or is going to have, which is also what is not outside.
        div()
            .cover()
            .child(
                at([full[0], full[1], full[2], full[3]])
                    .child(bounds.probe())
                    .when(open, |this| this.block_mouse_except_scroll()),
            )
            .child(
                // A press on the panel keeps the focus in it.
                div()
                    .cover()
                    .when(open, |this| this.track_focus(&panel))
                    .child(effect(body).opacity(opacity)),
            )
            .into_any_element()
    }

    fn grid(
        &self,
        menu: &Entity<Menu>,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let blooms = menu.read(cx).blooms;
        let active = menu.read(cx).active.clone();
        let active = active.and_then(|active| self.items.iter().position(|i| i.label == active));
        let active = active.unwrap_or(0);
        let rows = self.items.len().div_ceil(COLUMNS);
        let mut grid = div()
            .id("grid")
            .grid()
            .grid_cols(COLUMNS as u16)
            .role(Role::Menu)
            .aria_label(self.label.clone());
        for (i, item) in self.items.iter().enumerate() {
            let (column, row) = (i % COLUMNS, i / COLUMNS);
            // Items at the same distance from the middle come together.
            let distance = (column as f32 - (COLUMNS - 1) as f32 / 2.)
                .hypot(row as f32 - (rows - 1) as f32 / 2.);
            let focus = menu.update(cx, |menu, cx| {
                let handle = || cx.focus_handle();
                let entry = menu.items.entry(item.label.clone());
                entry.or_insert_with(handle).clone()
            });
            let (menu, select) = (menu.clone(), self.on_select.clone());
            let label = item.label.clone();
            let cell = window.with_id(item.label.clone(), |window| {
                let hover = pointer("pointer", window, cx);
                let ringed = focus_visible("visible", &focus, window, cx);
                let (background, color) = match (ringed, hover.hovered) {
                    (true, _) => (alpha(theme.muted, 0.6), theme.foreground),
                    (false, true) => (gpui::transparent_black(), theme.foreground),
                    (false, false) => (gpui::transparent_black(), theme.muted_foreground),
                };
                let background = animated("background", background, Transition::CSS, window, cx);
                let color = animated("color", color, Transition::CSS, window, cx);
                let delay = if reduce { 0. } else { 0.1 + distance * 0.07 };
                let pop = motion::SPRING_SWAP.delay(delay);
                let pop = animated_from(("pop", blooms), 0., 1., pop, window, cx);
                let (scale, blur) = if reduce {
                    (1., 0.)
                } else {
                    (0.85 + 0.15 * pop, (6. * (1. - pop)).max(0.))
                };
                let inner = div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(item.icon.size_5())
                    .child(
                        div()
                            .type_sm()
                            .medium()
                            .text_center()
                            .child(text(item.label.clone())),
                    );
                hover
                    .track(div().id(item.label.clone()))
                    .flex()
                    .items_center()
                    .justify_center()
                    .px_3()
                    .py_6()
                    .bg(background)
                    .text_color(color)
                    .border_color(theme.border)
                    .when(column != COLUMNS - 1, |this| this.border_r_1())
                    .when(row + 1 < rows, |this| this.border_b_1())
                    .cursor_pointer()
                    .role(Role::MenuItem)
                    .aria_label(item.label.clone())
                    .when(open, |this| this.track_focus(&focus.tab_stop(i == active)))
                    .child(
                        effect(inner)
                            .opacity(pop.clamp(0., 1.))
                            .blur(blur)
                            .transform(Transform::new().scale(scale)),
                    )
                    .when(open, |this| {
                        this.on_click(move |_, window, cx| {
                            if let Some(select) = &select {
                                select(&label, window, cx);
                            }
                            Menu::close(&menu, true, window, cx);
                        })
                    })
            });
            grid = grid.child(cell);
        }
        let labels: Vec<_> = self.items.iter().map(|item| item.label.clone()).collect();
        let menu = menu.clone();
        grid.on_key_down(move |event, window, cx| {
            let focused = labels.iter().position(|label| {
                let focus = menu.read(cx).items.get(label);
                focus.is_some_and(|focus| focus.is_focused(window))
            });
            let from = focused.unwrap_or(active);
            if let Some(to) = step(&event.keystroke.key, from, labels.len()) {
                cx.stop_propagation();
                Menu::focus_item(&menu, &labels[to], window, cx);
            }
        })
        .into_any_element()
    }
}

fn at([x, y, width, height]: [f32; 4]) -> gpui::Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
}

/// The card both sides share. `motion` scales it, and its border with it.
fn surface(shape: Shape, scale: [f32; 2], cx: &App) -> gpui::Div {
    let [x, y, width, height, radius] = shape;
    at([x, y, width, height])
        .rounded(px(radius))
        .bg(cx.theme().card)
        .border_x(px(scale[0]))
        .border_y(px(scale[1]))
        .border_color(cx.theme().border)
}

/// A ring of 2px around a shape, scaled like it. It is filled, and the opaque shape goes on top.
fn outline(shape: Shape, scale: [f32; 2], color: Hsla) -> gpui::Div {
    let [x, y, width, height, radius] = shape;
    let [across, down] = scale.map(|scale| scale * 2.);
    at([
        x - across,
        y - down,
        width + 2. * across,
        height + 2. * down,
    ])
    .rounded(px(radius + (across + down) / 2.))
    .bg(color)
}
