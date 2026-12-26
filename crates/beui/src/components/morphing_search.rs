//! Morphing Search.

mod chips;
mod motion_parts;
mod parts;
mod state;

pub use chips::{MorphingSearchChips, MorphingSearchChipsLabels, SearchSide};

use crate::{
    Transform,
    aria::announcement,
    field::{Field, field},
    modal::cycle_focus,
    overlay::overlay,
    prelude::*,
};
use gpui::{Div, Entity, Focusable as _, KeyDownEvent, Stateful, WeakEntity, accesskit::HasPopup};
use motion_parts::{glide, reveal, reveal_focused};
use parts::{List, Surface};
use state::Search;
use std::rc::Rc;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnText = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
/// Chooses the row at this place.
type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A result of a [`MorphingSearch`].
#[derive(Clone)]
pub struct MorphingSearchItem {
    id: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    keywords: Vec<SharedString>,
    icon: Option<Icon>,
    on_select: Option<Handler>,
}

impl MorphingSearchItem {
    /// `id` has to be unique in the search. `title` is shown and searched.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            keywords: Vec::new(),
            icon: None,
            on_select: None,
        }
    }

    /// Smaller text under the title, which is searched too.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Words that find this result but are not shown.
    pub fn keywords<K: Into<SharedString>>(
        mut self,
        keywords: impl IntoIterator<Item = K>,
    ) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// Shown before the title.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Called when this result is chosen, before the search's own
    /// [`on_select`](MorphingSearch::on_select). Focus is back where it was by then.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    fn matches(&self, needle: &str) -> bool {
        let description = self.description.as_deref().unwrap_or("");
        let mut words = vec![self.title.as_ref(), description];
        words.extend(self.keywords.iter().map(AsRef::as_ref));
        words.join(" ").to_lowercase().contains(needle)
    }

    fn height(&self) -> f32 {
        // `py-2.5`, the title's line and the description's.
        20. + 20. + if self.description.is_some() { 16. } else { 0. }
    }
}

/// A search field, or a compact icon, that grows into a panel of results over the page.
///
/// It opens on a click, or on a key pressed while no text field has focus. The arrow keys move the
/// active result while the field keeps focus, Enter chooses it, and Escape or a click beside the
/// panel closes. Focus returns to where it was.
///
/// ```
/// # use beui::{morphing_search::{MorphingSearch, MorphingSearchItem}, prelude::*};
/// MorphingSearch::new("search")
///     .placeholder("Find components")
///     .items([MorphingSearchItem::new("tokens", "Design tokens")
///         .description("Color, type, and motion")
///         .keywords(["theme", "styles"])
///         .icon(lucide::PALETTE)])
///     .on_select(|id, _, _| println!("{id}"));
/// ```
#[derive(IntoElement)]
pub struct MorphingSearch {
    id: ElementId,
    items: Vec<MorphingSearchItem>,
    placeholder: SharedString,
    shortcut: SharedString,
    icon_only: bool,
    empty_message: SharedString,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    on_query_change: Option<OnText>,
    on_select: Option<OnSelect>,
    labels: MorphingSearchLabels,
    style: StyleRefinement,
}

/// What a [`MorphingSearch`] tells assistive technology, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct MorphingSearchLabels {
    /// Names what closes the search when pressed: everything beside the panel. "Close search" by
    /// default.
    pub close: SharedString,
    /// Names the panel for screen readers. "Search" by default.
    pub dialog: SharedString,
    /// Names the list of results for screen readers. "Search results" by default.
    pub results: SharedString,
}

impl Default for MorphingSearchLabels {
    fn default() -> Self {
        Self {
            close: "Close search".into(),
            dialog: "Search".into(),
            results: "Search results".into(),
        }
    }
}

impl MorphingSearch {
    /// A closed field without items, which opens on a click or the F key. `id` is unique among its
    /// siblings, and whether it is open is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            placeholder: "Search".into(),
            shortcut: "f".into(),
            icon_only: false,
            empty_message: "No results found.".into(),
            open: None,
            default_open: false,
            on_open_change: None,
            on_query_change: None,
            on_select: None,
            labels: MorphingSearchLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one item after those that are there, as [`items`](Self::items) does.
    pub fn item(self, item: MorphingSearchItem) -> Self {
        self.items([item])
    }

    /// Adds what can be found, by title, description and keywords. All of it shows before anything
    /// is typed.
    pub fn items(mut self, items: impl IntoIterator<Item = MorphingSearchItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Hint in the field, which also names it. "Search" by default.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Opens the search when pressed on its own while no text field has focus. "f" by default; ""
    /// turns it off.
    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.shortcut = key.into();
        self
    }

    /// Shows a round button with an icon in place of the closed field.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    /// Shown when nothing matches. "No results found." by default.
    pub fn empty_message(mut self, message: impl Into<SharedString>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// Makes the caller decide whether the panel is open, from what
    /// [`on_open_change`](Self::on_open_change) reports.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the panel starts open. Without effect together with [`open`](Self::open).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when the panel opens or closes, or asks to if [`open`](Self::open)
    /// controls it.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Called with the query as the user types, and with "" as the panel opens and closes.
    pub fn on_query_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_query_change = Some(Rc::new(handler));
        self
    }

    /// Called with the id of the chosen item, before the panel closes.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Replaces the names that only assistive technology reads.
    pub fn labels(mut self, labels: MorphingSearchLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the closed field.
impl Styled for MorphingSearch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const FIELD: f32 = 48.;
const LIST_PAD: f32 = 8.;
const PANEL_RADIUS: f32 = 16.;
/// The content unfolds with a tween while the surface springs, so that it never snaps ahead.
const UNFOLD: Transition = Transition::tween(0.32, Ease::OUT);
const LIST_IN: Transition = Transition::tween(0.16, Ease::OUT);
const LIST_OUT: Transition = LIST_IN.delay(0.18);

fn morph() -> Transition {
    Transition::spring_for(0.58, 0.22)
}

/// Where the parts are, in window coordinates.
#[derive(Clone, Copy)]
struct Shape {
    anchor: gpui::Bounds<Pixels>,
    /// Of the open panel.
    width: f32,
    /// What the results take up at most, and what the panel leaves for them.
    results: f32,
}

impl Shape {
    fn new(anchor: gpui::Bounds<Pixels>, view: gpui::Size<Pixels>) -> Self {
        let [left, top, width] = [anchor.left(), anchor.top(), anchor.size.width].map(f32::from);
        let room = f32::from(view.width) - left - 16.;
        Self {
            anchor,
            width: width.max(room.min(448.)),
            results: (f32::from(view.height) - top - 80.).clamp(96., 288.),
        }
    }

    fn closed(&self) -> [f32; 2] {
        [self.anchor.size.width, self.anchor.size.height].map(f32::from)
    }

    fn open(&self) -> [f32; 2] {
        [self.width, FIELD + self.results]
    }
}

impl RenderOnce for MorphingSearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id, window, |window| self.build(window, cx))
    }
}

impl MorphingSearch {
    fn build(mut self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let theme = *cx.theme();
        let default_open = self.open.unwrap_or(self.default_open);
        let state = window.use_keyed_state("search", cx, |window, cx| {
            Search::new(default_open, window, cx)
        });
        let open = self.open.unwrap_or_else(|| state.read(cx).open);
        let set_open = self.set_open(state.downgrade());
        let show: Handler = {
            let set_open = set_open.clone();
            Rc::new(move |window, cx| set_open(true, window, cx))
        };
        state.update(cx, |state, cx| {
            state.on_query_change = self.on_query_change.clone();
            state.follow(open, window, cx);
            state.shortcut = self.shortcut.clone();
            state.show = (!open).then(|| show.clone());
        });

        let reduce = motion::reduced_motion(cx);
        let paced = |transition| if reduce { Transition::NONE } else { transition };
        let anchor = bounds_tracker("anchor", window, cx);
        let shape = anchor
            .get(cx)
            .map(|bounds| Shape::new(bounds, window.viewport_size()));
        let target = if open { 1. } else { 0. };
        let content = animated("content", target, paced(morph()), window, cx);
        let unfold = animated("unfold", target, paced(UNFOLD), window, cx);
        let list = if open { LIST_IN } else { LIST_OUT };
        let list = animated("list", target, paced(list), window, cx);
        let fade = Transition::tween(0.1, Ease::OUT).delay(if open { 0.1 } else { 0.12 });
        let label = animated("label", 1. - target, paced(fade), window, cx);
        let surface = shape.map(|shape| {
            let target = if open { shape.open() } else { shape.closed() };
            glide("surface", target, paced(morph()), window, cx)
        });
        let leaving = content != 0. || surface.is_some_and(|(_, progress)| progress != 1.);
        let present = open || leaving;

        let label = effect(self.label(&theme)).opacity(label);
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .h_12()
            .map(|this| {
                if self.icon_only {
                    this.w_12()
                } else {
                    this.w_72().max_w_full()
                }
            })
            .child(anchor.probe());
        root.style().refine(&self.style);
        if !open {
            root = root.child(self.trigger(&state, shape.zip(surface), show, window, cx));
        }
        let Some((shape, (size, progress))) = shape.zip(surface).filter(|_| present) else {
            return root.child(label);
        };

        // Above the panel until that is gone.
        let at = |shape: Shape| {
            div()
                .absolute()
                .left(shape.anchor.left())
                .top(shape.anchor.top())
        };
        let shell = Surface {
            layout: shape.open(),
            shown: size,
            radius: PANEL_RADIUS,
            background: alpha(theme.background, 0.9),
            // On the way back `motion` gives it the trigger's shadow, whose color only the trigger
            // has, so it has none.
            ring: if open {
                theme.border
            } else {
                gpui::transparent_black()
            },
            blur: 24.,
            // The trigger fades in over it on the way back.
            opacity: if open {
                1.
            } else {
                motion::crossfade(progress).1
            },
        };
        let unfolding = Unfolding {
            content,
            unfold,
            list,
        };
        let panel = self.panel(open, shape, unfolding, &state, &set_open, window, cx);
        let beside = div()
            .id("beside")
            .cover()
            .role(gpui::Role::Button)
            .aria_label(self.labels.close.clone())
            .when(open, |this| {
                let set_open = set_open.clone();
                this.on_click(move |_, window, cx| set_open(false, window, cx))
            });
        let layer = overlay(
            "layer",
            div()
                .size_full()
                .child(beside)
                .child(at(shape).child(shell.draw()))
                .child(at(shape).child(panel))
                .child(
                    at(shape)
                        .w(shape.anchor.size.width)
                        .h(shape.anchor.size.height)
                        .child(label),
                ),
        );
        root.child(if open {
            layer
                .modal()
                .on_dismiss(move |_, window, cx| set_open(false, window, cx))
        } else {
            layer
        })
    }

    fn set_open(&self, state: WeakEntity<Search>) -> OnOpenChange {
        let (controlled, on_open_change) = (self.open.is_some(), self.on_open_change.clone());
        Rc::new(move |open, window, cx| {
            let report = state.update(cx, |state, cx| {
                if !controlled {
                    state.open = open;
                }
                cx.notify();
                if open {
                    return None;
                }
                state.field.update(cx, |field, cx| field.set_text("", cx));
                state.on_query_change.clone()
            });
            if let Ok(Some(report)) = report {
                report("", window, cx);
            }
            if let Some(on_open_change) = &on_open_change {
                on_open_change(open, window, cx);
            }
        })
    }

    /// What the closed field shows. It stays in place while the surface morphs around it.
    fn label(&self, theme: &crate::Theme) -> Div {
        let row = div().cover().flex().items_center();
        let icon = lucide::SEARCH.size_4().text_color(theme.muted_foreground);
        if self.icon_only {
            return row.justify_center().child(icon);
        }
        row.gap_2p5()
            .px_3p5()
            .child(icon)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .type_sm()
                    .text_color(theme.muted_foreground)
                    .child(text(self.placeholder.clone()).truncate()),
            )
            .when(!self.shortcut.is_empty(), |this| {
                this.child(
                    key(self.shortcut.to_uppercase(), theme)
                        .min_w_7()
                        .justify_center(),
                )
            })
    }

    fn trigger(
        &self,
        state: &Entity<Search>,
        shape: Option<(Shape, ([f32; 2], f32))>,
        show: Handler,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = *cx.theme();
        let pointer = pointer("trigger-pointer", window, cx);
        let focus = state.read(cx).trigger.clone().tab_stop(true);
        let surface = shape.map(|(shape, (shown, progress))| {
            let layout = shape.closed();
            Surface {
                layout,
                shown,
                radius: layout[0].min(layout[1]) / 2.,
                background: alpha(theme.background, 0.6),
                ring: if pointer.hovered {
                    theme.border_strong
                } else {
                    theme.border
                },
                blur: 12.,
                opacity: motion::crossfade(progress).0,
            }
            .draw()
        });
        pointer
            .track(div().id("trigger").track_focus(&focus))
            .cover()
            .map(|this| {
                if self.icon_only {
                    this.cursor_pointer()
                } else {
                    this.cursor_text()
                }
            })
            .role(gpui::Role::Button)
            .aria_label(self.placeholder.clone())
            .aria_expanded(false)
            .aria(|node| node.set_has_popup(HasPopup::Dialog))
            .on_click(move |_, window, cx| show(window, cx))
            .children(surface)
    }

    #[expect(clippy::too_many_arguments)]
    fn panel(
        &mut self,
        open: bool,
        shape: Shape,
        unfolding: Unfolding,
        state: &Entity<Search>,
        set_open: &OnOpenChange,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let field_state = state.read(cx).field.clone();
        field_state.update(cx, |field, cx| {
            field.set_placeholder(self.placeholder.clone(), cx)
        });
        let query = if open {
            let query = field_state.read(cx).text().to_string();
            state.update(cx, |state, _| state.query.clone_from(&query));
            query
        } else {
            state.read(cx).query.clone()
        };
        let needle = query.trim().to_lowercase();
        let items: Rc<[MorphingSearchItem]> = std::mem::take(&mut self.items)
            .into_iter()
            .filter(|item| needle.is_empty() || item.matches(&needle))
            .collect();
        let ids: Rc<[SharedString]> = items.iter().map(|item| item.id.clone()).collect();
        let choose: Choose = {
            let (items, set_open, on_select) =
                (items.clone(), set_open.clone(), self.on_select.clone());
            let state = state.downgrade();
            Rc::new(move |row, window, cx| {
                let Some(item) = items.get(row) else { return };
                // The handlers act where focus was, and a dialog they open returns it there.
                state
                    .update(cx, |state, cx| state.give_focus_back(window, cx))
                    .ok();
                if let Some(on_select) = &item.on_select {
                    on_select(window, cx);
                }
                if let Some(on_select) = &on_select {
                    on_select(&item.id, window, cx);
                }
                set_open(false, window, cx);
            })
        };
        let rows: f32 = items.iter().map(MorphingSearchItem::height).sum();
        let bounds = bounds_tracker("dialog-bounds", window, cx);
        let list_height = if items.is_empty() {
            // As tall as its message.
            bounds.get(cx).map_or(shape.results, |bounds| {
                f32::from(bounds.size.height) - FIELD
            })
        } else {
            (rows + 2. * LIST_PAD).min(shape.results)
        };
        let active = state.update(cx, |state, _| {
            let active = state.cursor.settle(&ids, &query);
            let shown = Some((active, query.clone()));
            let reveal = if std::mem::take(&mut state.row_focused) {
                reveal_focused
            } else {
                reveal
            };
            if open && state.shown != shown {
                state.shown = shown;
                let start: f32 = items.iter().take(active).map(|item| item.height()).sum();
                let end = start + items.get(active).map_or(0., |item| item.height());
                let top = -f32::from(state.scroll.offset().y);
                let top = reveal(start + LIST_PAD, end + LIST_PAD, top, list_height);
                state.scroll.set_offset(point(px(0.), px(-top)));
            }
            active
        });

        let spoken = match items.get(active) {
            Some(item) => item.title.clone(),
            None => self.empty_message.clone(),
        };
        let results = if items.is_empty() {
            div()
                .px_3()
                .py_8()
                .type_sm()
                .text_center()
                .text_color(theme.muted_foreground)
                .child(text(self.empty_message.clone()))
        } else {
            let list = List {
                items: &items,
                active,
                height: list_height,
                query: &query,
                choose: &choose,
            };
            list.draw(open, state, window, cx)
        };
        let shift = if motion::reduced_motion(cx) {
            0.
        } else {
            6. * (1. - unfolding.list)
        };
        let results = div()
            .id("results")
            .role(gpui::Role::ListBox)
            .aria_label(self.labels.results.clone())
            .max_h(px(shape.results))
            .overflow_y_scroll()
            .track_scroll(&state.read(cx).scroll)
            .p_2()
            .child(results);
        let panel_focus = state.read(cx).panel.clone();
        let keys = {
            let (state, panel, query) = (state.downgrade(), panel_focus.clone(), query.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let step = match event.keystroke.key.as_str() {
                    "down" => 1,
                    "up" => -1,
                    "enter" => {
                        cx.stop_propagation();
                        return choose(active, window, cx);
                    }
                    "tab" => return cycle_focus(event, &panel, window, cx),
                    _ => return,
                };
                cx.stop_propagation();
                state
                    .update(cx, |state, cx| {
                        state.cursor.step(step, &ids, &query);
                        cx.notify();
                    })
                    .ok();
            }
        };
        let dialog = div()
            .id("dialog")
            .track_focus(&panel_focus)
            .absolute()
            .left_0()
            .top_0()
            .w(px(shape.width))
            .flex()
            .flex_col()
            .role(gpui::Role::Dialog)
            .aria_label(self.labels.dialog.clone())
            .aria(|node| node.set_modal())
            // Before the field, which moves its caret with the same keys.
            .when(open, |this| this.occlude().capture_key_down(keys))
            .child(bounds.probe())
            .child(announcement("active", spoken))
            .child(self.header(open, &field_state, &query, cx))
            .child(
                effect(results)
                    .opacity(unfolding.list)
                    .transform(Transform::new().translate(0., shift)),
            );

        // CSS `clip-path: inset(..)`, which starts as the closed field.
        let folded = 1. - unfolding.unfold;
        let hidden = [
            (shape.width - f32::from(shape.anchor.size.width)).max(0.) * folded,
            shape.results * folded,
        ];
        let window = div()
            .relative()
            .w(px(shape.width - hidden[0]))
            .h(px((FIELD + list_height - hidden[1]).max(0.)))
            .child(dialog);
        effect(window)
            .rounded(px(PANEL_RADIUS + 8. * folded))
            .clip()
            .opacity(unfolding.content)
    }

    fn header(&self, open: bool, state: &Entity<Field>, query: &str, cx: &App) -> Div {
        let theme = cx.theme();
        let focus = state.focus_handle(cx);
        let input = div()
            .flex()
            .h_10()
            .min_w_0()
            .flex_1()
            .items_center()
            .type_sm()
            .text_color(theme.foreground);
        let input = if open {
            input
                .cursor_text()
                // The field is one line high; the space above and below it is part of it.
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    window.prevent_default();
                    focus.focus(window, cx);
                })
                .child(
                    field(state)
                        .aria_label(self.placeholder.clone())
                        .combobox(true),
                )
        } else if query.is_empty() {
            // Plain text in place of a leaving field, which would still take focus.
            input
                .text_color(theme.muted_foreground)
                .child(text(self.placeholder.clone()).truncate())
        } else {
            input.child(text(query.to_string()).truncate())
        };
        div()
            .flex()
            .flex_none()
            .h_12()
            .items_center()
            .gap_2p5()
            .border_b_1()
            .border_color(theme.border)
            .map(|this| {
                if self.icon_only {
                    this.px_4()
                } else {
                    this.px_3p5()
                }
            })
            .child(lucide::SEARCH.size_4().text_color(theme.muted_foreground))
            .child(input)
            .child(key("Esc", theme))
    }
}

/// How far in the parts of the panel are.
#[derive(Clone, Copy)]
struct Unfolding {
    content: f32,
    unfold: f32,
    list: f32,
}

/// A key cap.
fn key(name: impl Into<SharedString>, theme: &crate::Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .h_7()
        .items_center()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .px_2()
        .mono()
        .type_xs()
        .text_color(theme.muted_foreground)
        .child(text(name).nowrap())
}

#[cfg(test)]
mod tests;
