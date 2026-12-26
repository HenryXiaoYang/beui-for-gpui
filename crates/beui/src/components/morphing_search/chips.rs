//! Chip search.

mod bar;
mod logic;
mod panel;
mod state;

use super::{OnOpenChange, OnText};
use crate::{
    Effect,
    aria::announcement,
    overlay::{Dismiss, overlay},
    prelude::*,
};
use bar::{BarView, chip_width, field_width};
use gpui::{Div, Entity, FocusHandle, GlobalElementId, InspectorElementId, LayoutId, Stateful};
use logic::{Bar, rows};
use panel::{Panel, growth, natural_height};
use state::{Actions, Chips, Shown};
use std::rc::Rc;

type Filter = Rc<dyn Fn(&str, &str) -> bool>;
type Normalize = Rc<dyn Fn(&str) -> Option<String>>;
type OnTerms = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// The way the panel of a [`MorphingSearchChips`] grows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchSide {
    /// Up from the bar, over what is above it.
    #[default]
    Top,
    /// Down from the bar, over what is below it.
    Bottom,
    /// Up, unless there is no room there and more below.
    Auto,
}

/// A search bar that collects terms as chips, and grows a card of recent searches and suggestions.
///
/// Enter adds the active row as a chip. Backspace at the start of the field selects the last chip,
/// and again removes it; the arrow keys walk over the chips. Delete removes the active recent
/// search. Escape clears the text first and then closes the card.
///
/// It keeps its values itself. To control one, pass it with [`chips`](Self::chips),
/// [`query`](Self::query), [`recents`](Self::recents) or [`open`](Self::open) and update it from
/// what the handler of the same name reports.
///
/// ```
/// # use beui::{morphing_search::MorphingSearchChips, prelude::*};
/// MorphingSearchChips::new("filters")
///     .placeholder("Search inspiration")
///     .default_recents(["dashboards", "empty states"])
///     .suggestions(["dashboards", "dark mode", "onboarding"])
///     .max_chips(4)
///     .on_chips_change(|chips, _, _| println!("{chips:?}"));
/// ```
#[derive(IntoElement)]
pub struct MorphingSearchChips {
    id: ElementId,
    chips: Option<Vec<SharedString>>,
    default_chips: Vec<SharedString>,
    on_chips_change: Option<OnTerms>,
    query: Option<SharedString>,
    default_query: SharedString,
    on_query_change: Option<OnText>,
    recents: Option<Vec<SharedString>>,
    default_recents: Vec<SharedString>,
    on_recents_change: Option<OnTerms>,
    max_recents: usize,
    suggestions: Vec<SharedString>,
    filter: Option<Filter>,
    max_suggestions: usize,
    loading: bool,
    max_chips: Option<usize>,
    normalize: Option<Normalize>,
    empty_state: Option<AnyElement>,
    side: SearchSide,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    disabled: bool,
    placeholder: SharedString,
    label: SharedString,
    actions: Option<AnyElement>,
    labels: MorphingSearchChipsLabels,
    style: StyleRefinement,
}

/// The other texts of a [`MorphingSearchChips`], for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct MorphingSearchChipsLabels {
    /// The heading over the matches while something is typed, which also names their list.
    /// "Suggestions" by default.
    pub suggestions: SharedString,
    /// The heading over the recent searches while the field is empty. "Recent" by default.
    pub recent: SharedString,
    /// Names the list of recent searches for assistive technology. "Recent searches" by default.
    pub recent_searches: SharedString,
    /// On the button that removes all recent searches. "Clear" by default.
    pub clear: SharedString,
    /// Shown with a spinner while suggestions are [`loading`](MorphingSearchChips::loading).
    /// "Searching…" by default.
    pub searching: SharedString,
    /// Names the button of a chip for assistive technology. `{term}` stands for the chip. "Remove
    /// filter {term}" by default.
    pub remove_filter: SharedString,
    /// Tells assistive technology how the field works: which keys add a chip, remove one and remove
    /// a recent search.
    pub hint: SharedString,
    /// Announced by assistive technology when a chip would be one too many. `{max}` is how many
    /// there can be. "Up to {max} filters" by default.
    pub filter_limit: SharedString,
    /// Announced by assistive technology when a chip is added. "Added filter {term}" by default.
    pub filter_added: SharedString,
    /// Announced by assistive technology when a chip is removed. "Removed filter {term}" by
    /// default.
    pub filter_removed: SharedString,
    /// Announced by assistive technology when Backspace has selected the last chip. "{term}
    /// selected. Press Backspace again to remove it." by default.
    pub filter_marked: SharedString,
    /// Announced by assistive technology when one recent search is removed. "Removed {term} from
    /// recent searches" by default.
    pub recent_removed: SharedString,
    /// Announced by assistive technology when all recent searches are removed. "Cleared recent
    /// searches" by default.
    pub recents_cleared: SharedString,
}

impl Default for MorphingSearchChipsLabels {
    fn default() -> Self {
        Self {
            suggestions: "Suggestions".into(),
            recent: "Recent".into(),
            recent_searches: "Recent searches".into(),
            clear: "Clear".into(),
            searching: "Searching…".into(),
            remove_filter: "Remove filter {term}".into(),
            hint: "Enter adds a filter. Backspace at the start of the field selects the last \
                   filter, and again removes it. Delete removes the highlighted recent search."
                .into(),
            filter_limit: "Up to {max} filters".into(),
            filter_added: "Added filter {term}".into(),
            filter_removed: "Removed filter {term}".into(),
            filter_marked: "{term} selected. Press Backspace again to remove it.".into(),
            recent_removed: "Removed {term} from recent searches".into(),
            recents_cleared: "Cleared recent searches".into(),
        }
    }
}

fn terms<T: Into<SharedString>>(terms: impl IntoIterator<Item = T>) -> Vec<SharedString> {
    let mut unique: Vec<SharedString> = Vec::new();
    for term in terms.into_iter().map(Into::into) {
        if !unique.contains(&term) {
            unique.push(term);
        }
    }
    unique
}

impl MorphingSearchChips {
    /// An empty search bar without suggestions. `id` is unique among its siblings, and the chips,
    /// the text and the recent searches are kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            chips: None,
            default_chips: Vec::new(),
            on_chips_change: None,
            query: None,
            default_query: SharedString::default(),
            on_query_change: None,
            recents: None,
            default_recents: Vec::new(),
            on_recents_change: None,
            max_recents: 5,
            suggestions: Vec::new(),
            filter: None,
            max_suggestions: 6,
            loading: false,
            max_chips: None,
            normalize: None,
            empty_state: None,
            side: SearchSide::default(),
            open: None,
            default_open: false,
            on_open_change: None,
            disabled: false,
            placeholder: "Search".into(),
            label: "Search".into(),
            actions: None,
            labels: MorphingSearchChipsLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The chips, for a caller that keeps them.
    pub fn chips<T: Into<SharedString>>(mut self, chips: impl IntoIterator<Item = T>) -> Self {
        self.chips = Some(terms(chips));
        self
    }

    /// The chips to start with.
    pub fn default_chips<T: Into<SharedString>>(
        mut self,
        chips: impl IntoIterator<Item = T>,
    ) -> Self {
        self.default_chips = terms(chips);
        self
    }

    /// Called with all chips when one is added or removed.
    pub fn on_chips_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_chips_change = Some(Rc::new(handler));
        self
    }

    /// The text in the field, for a caller that keeps it.
    pub fn query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// The text to start with.
    pub fn default_query(mut self, query: impl Into<SharedString>) -> Self {
        self.default_query = query.into();
        self
    }

    /// Called with the new text when it is typed or cleared, which also happens when it becomes a
    /// chip.
    pub fn on_query_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_query_change = Some(Rc::new(handler));
        self
    }

    /// Recent searches, newest first, for a caller that keeps them.
    pub fn recents<T: Into<SharedString>>(mut self, recents: impl IntoIterator<Item = T>) -> Self {
        self.recents = Some(terms(recents));
        self
    }

    /// The recent searches to start with, newest first. They are remembered while the app runs; to
    /// keep them longer, save what [`on_recents_change`](Self::on_recents_change) reports.
    pub fn default_recents<T: Into<SharedString>>(
        mut self,
        recents: impl IntoIterator<Item = T>,
    ) -> Self {
        self.default_recents = terms(recents);
        self
    }

    /// Called with all recent searches when one is added or removed.
    pub fn on_recents_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_recents_change = Some(Rc::new(handler));
        self
    }

    /// How many recent searches to keep. 5 by default.
    pub fn max_recents(mut self, max: usize) -> Self {
        self.max_recents = max;
        self
    }

    /// Terms offered while typing.
    pub fn suggestions<T: Into<SharedString>>(
        mut self,
        suggestions: impl IntoIterator<Item = T>,
    ) -> Self {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }

    /// Whether a suggestion matches what is typed. By default it has to contain it, in any case.
    /// Pass `|_, _| true` for suggestions that already arrive filtered.
    pub fn filter(mut self, filter: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(filter));
        self
    }

    /// How many matches to list under what is typed. 6 by default.
    pub fn max_suggestions(mut self, max: usize) -> Self {
        self.max_suggestions = max;
        self
    }

    /// Whether suggestions are on their way, which shows a spinner in the panel.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The most chips allowed at once, without a limit by default. A term beyond it isn't added,
    /// which only assistive technology is told.
    pub fn max_chips(mut self, max: usize) -> Self {
        self.max_chips = Some(max);
        self
    }

    /// Cleans up a term before it becomes a chip, or rejects it with `None`. By default the spaces
    /// around it go.
    pub fn normalize(mut self, normalize: impl Fn(&str) -> Option<String> + 'static) -> Self {
        self.normalize = Some(Rc::new(normalize));
        self
    }

    /// Shown while the field is empty and there are no recent searches.
    pub fn empty_state(mut self, empty: impl IntoElement) -> Self {
        self.empty_state = Some(empty.into_any_element());
        self
    }

    /// Which way the panel grows. Up by default.
    pub fn side(mut self, side: SearchSide) -> Self {
        self.side = side;
        self
    }

    /// Whether the panel is open, for a caller that decides.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the panel is open at first, unless [`open`](Self::open) controls it. It shows only
    /// when there is something in it.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called with the new state when the panel opens or closes, or asks to if [`open`](Self::open)
    /// controls it. It opens as soon as the field gets the focus.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Fades it, keeps the panel closed and takes no text, no focus and no presses on chips.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hint in the empty field. "Search" by default. The bar at rest is as wide as this needs.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Names the field for assistive technology. "Search" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Controls at the end of the bar, such as filter buttons.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Replaces the English texts, on screen and for assistive technology.
    pub fn labels(mut self, labels: MorphingSearchChipsLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for MorphingSearchChips {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Half the bar: a pill, whose corners the panel shares.
const RADIUS: f32 = 28.;
/// Room the panel wants above the bar before [`SearchSide::Auto`] sends it below.
const PANEL_ROOM: f32 = 320.;

impl RenderOnce for MorphingSearchChips {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| self.build(window, cx))
    }
}

impl MorphingSearchChips {
    fn build(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let (chips, recents) = (
            std::mem::take(&mut self.default_chips),
            std::mem::take(&mut self.default_recents),
        );
        let state = window.use_keyed_state("chips", cx, |window, cx| {
            let query = self.query.as_ref().unwrap_or(&self.default_query);
            let mut state = Chips::new(self.default_open, query, window, cx);
            state.recents = recents;
            state.chips = chips;
            state.below = self.side == SearchSide::Bottom;
            state.chip_count = self.chips.as_ref().unwrap_or(&state.chips).len();
            state
        });
        self.sync_field(&state, cx);
        let (chips, recents, open, query) = {
            let state = state.read(cx);
            (
                self.chips.take().unwrap_or_else(|| state.chips.clone()),
                self.recents.take().unwrap_or_else(|| state.recents.clone()),
                self.open.unwrap_or(state.open) && !self.disabled,
                state.field.read(cx).text().to_string(),
            )
        };
        let trimmed = query.trim().to_string();
        let rows: Rc<[_]> = rows(
            &trimmed,
            &recents,
            &self.suggestions,
            &chips,
            self.filter.as_ref(),
            self.max_suggestions,
        )
        .into();
        let shows_empty = rows.is_empty() && trimmed.is_empty() && self.empty_state.is_some();
        let panel_open = open && (!rows.is_empty() || self.loading || shows_empty);
        let shown = Shown {
            query: trimmed,
            rows: rows.clone(),
            loading: self.loading,
        };
        let has_recents = !recents.is_empty();
        let actions =
            Rc::new(self.handlers(&state, open, panel_open, &chips, recents, rows, query));

        let footprint = bounds_tracker("footprint", window, cx);
        let lost_focus = state.update(cx, |state, cx| {
            if state.opens_panel(panel_open) {
                state.came_from_below = state.below;
                state.below = self.goes_below(footprint.get(cx), window);
            }
            state.follow(open, panel_open);
            state.actions = Some(actions.clone());
            if panel_open {
                state.shown = shown;
            }
            if state
                .marked
                .as_ref()
                .is_some_and(|marked| !chips.contains(marked))
            {
                state.marked = None;
            }
            state.lost_focus(window, cx)
        });
        if lost_focus {
            let (state, actions) = (state.downgrade(), actions.clone());
            window.defer(cx, move |window, cx| {
                state.update(cx, |state, _| state.marked = None).ok();
                actions.set_open(false, window, cx);
            });
        }

        let mut root = div()
            .id(self.id.clone())
            .track_focus(&state.read(cx).root)
            .relative()
            .flex_none()
            .h(px(bar::HEIGHT))
            .w_full()
            .max_w(px(576.))
            .child(footprint.probe());
        root.style().refine(&self.style);
        let Some(area) = footprint.get(cx) else {
            return effect(root);
        };
        let room = f32::from(area.size.width);

        let slot = bounds_tracker("actions", window, cx);
        let widths: Vec<f32> = chips.iter().map(|chip| chip_width(chip, window)).collect();
        let slot_width = self.actions.as_ref().map(|_| {
            slot.get(cx)
                .map_or(0., |bounds| f32::from(bounds.size.width))
        });
        let layout = Bar::new(
            room,
            &widths,
            field_width(&self.placeholder, window),
            slot_width,
            open,
        );
        let card = bounds_tracker("card", window, cx);
        let panel = self
            .panel(panel_open, room, has_recents, &state, &actions, window, cx)
            .map(|panel| panel.child(card.probe()));
        let growing = panel.is_some();
        let bar = BarView {
            layout,
            room,
            chips: &chips,
            widths: &widths,
            disabled: self.disabled,
            labels: &self.labels,
            label: self.label.clone(),
            panel: panel_open,
            actions_slot: self.actions.take().map(|actions| {
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .child(slot.probe())
                    .child(actions)
                    .into_any_element()
            }),
            actions: &actions,
            state: &state,
        }
        .draw(window, cx);
        let spoken = {
            let state = state.read(cx);
            let ids: Vec<_> = actions.rows.iter().map(|row| row.id.clone()).collect();
            let active = actions
                .rows
                .get(state.cursor.row(&ids, actions.query.trim()));
            let active = active.filter(|_| panel_open).map(|row| row.label.clone());
            [
                ("active", active.unwrap_or_default()),
                ("announcement", state.announcement.clone()),
            ]
        };
        root = root.children(spoken.map(|(id, message)| announcement(id, message)));
        // The card is over the page, and under the bar that it grows out of.
        let content = div().cover().children(panel).child(bar);
        root = root.child(if growing {
            Raised(Some(content.into_any_element())).into_any_element()
        } else {
            content.into_any_element()
        });
        if open {
            root = root.child(dismissal(&card, &footprint, &actions));
        }
        effect(root).opacity(if self.disabled { 0.6 } else { 1. })
    }

    /// Gives the field what the caller controls.
    fn sync_field(&self, state: &Entity<Chips>, cx: &mut App) {
        let field = state.read(cx).field.clone();
        field.update(cx, |field, cx| {
            field.set_placeholder(self.placeholder.clone(), cx);
            field.set_disabled(self.disabled, cx);
            if let Some(query) = &self.query {
                field.set_text(query.to_string(), cx);
            }
        });
    }

    #[expect(clippy::too_many_arguments)]
    fn handlers(
        &self,
        state: &Entity<Chips>,
        open: bool,
        panel: bool,
        chips: &[SharedString],
        recents: Vec<SharedString>,
        rows: Rc<[logic::Row]>,
        query: String,
    ) -> Actions {
        Actions {
            state: state.downgrade(),
            open,
            panel,
            chips: chips.to_vec(),
            recents,
            rows,
            query,
            max_chips: self.max_chips,
            max_recents: self.max_recents,
            normalize: self.normalize.clone(),
            labels: self.labels.clone(),
            controls_open: self.open.is_some(),
            controls_chips: self.chips.is_some(),
            controls_recents: self.recents.is_some(),
            on_open_change: self.on_open_change.clone(),
            on_chips_change: self.on_chips_change.clone(),
            on_recents_change: self.on_recents_change.clone(),
            on_query_change: self.on_query_change.clone(),
        }
    }

    fn goes_below(&self, bar: Option<gpui::Bounds<Pixels>>, window: &Window) -> bool {
        match (self.side, bar) {
            (SearchSide::Top, _) | (SearchSide::Auto, None) => false,
            (SearchSide::Bottom, _) => true,
            (SearchSide::Auto, Some(bar)) => {
                let below = window.viewport_size().height - bar.bottom();
                bar.top() < px(PANEL_ROOM) && below > bar.top()
            }
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn panel(
        &mut self,
        open: bool,
        width: f32,
        has_recents: bool,
        state: &Entity<Chips>,
        actions: &Rc<Actions>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Div> {
        let shown = state.read(cx).shown.clone();
        let view = f32::from(window.viewport_size().height);
        let empty = shown.rows.is_empty() && shown.query.is_empty() && self.empty_state.is_some();
        let measured = bounds_tracker("empty", window, cx);
        let mut natural = natural_height(shown.rows.len(), shown.loading, view);
        if empty {
            // Its line of paddings, and whatever the caller put there.
            natural += 12.
                + measured
                    .get(cx)
                    .map_or(0., |bounds| f32::from(bounds.size.height));
        }
        // It grows with what is typed but never shrinks, until it opens again.
        let height = state.update(cx, |state, _| {
            if open {
                state.floor = state.floor.max(natural);
            }
            state.floor
        });
        let below = state.read(cx).below;
        let growth = growth(open, [width, height], below, window, cx)?;
        let empty_state = self.empty_state.take().map(|empty| {
            div()
                .relative()
                .child(measured.probe())
                .child(empty)
                .into_any_element()
        });
        let panel = Panel {
            shown,
            has_recents,
            open,
            width,
            height,
            growth,
            empty_state,
            labels: &self.labels,
            actions,
            state,
        };
        Some(panel.draw(window, cx))
    }
}

/// Escape, and a press beside the bar and the card, which both close it.
fn dismissal(
    card: &crate::interaction::BoundsTracker,
    footprint: &crate::interaction::BoundsTracker,
    actions: &Rc<Actions>,
) -> impl IntoElement + use<> {
    let actions = actions.clone();
    overlay("layer", gpui::Empty)
        .panel(card)
        .ignore(footprint)
        .on_dismiss(move |reason, window, cx| match reason {
            Dismiss::Escape => actions.escape(window, cx),
            Dismiss::Outside => actions.set_open(false, window, cx),
        })
}

/// CSS `z-index`: paints its child over what comes after it, clipped as if it were in place, which
/// is what [`gpui::deferred`] leaves out.
struct Raised(Option<AnyElement>);

impl gpui::Element for Raised {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = match &mut self.0 {
            Some(child) => child.request_layout(window, cx),
            None => window.request_layout(gpui::Style::default(), [], cx),
        };
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        if let Some(child) = self.0.take() {
            let (offset, mask) = (window.element_offset(), window.content_mask());
            window.defer_draw(child, offset, 0, Some(mask));
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

/// A thin tint of the page over a saturated blur, with a hairline edge, a highlight at the top and
/// a soft drop.
fn glass(size: [f32; 2], cx: &App) -> Effect {
    let theme = cx.theme();
    let radius = panel::corners(size);
    let glass = div()
        .relative()
        .w(px(size[0]))
        .h(px(size[1]))
        .rounded(radius)
        .border_1()
        .border_color(alpha(theme.foreground, 0.08))
        .bg(alpha(theme.background, 0.55))
        .child(
            box_shadow(
                radius,
                [
                    shadow(0., 1., 0., 0., alpha(gpui::white(), 0.06)).inset(),
                    shadow(0., 24., 60., -24., alpha(gpui::black(), 0.45)),
                ],
            )
            .border(1.),
        );
    effect(glass)
        .rounded(radius)
        .backdrop(crate::Filter::Blur(20.))
        .backdrop(crate::Filter::Saturate(1.6))
}

/// A round button with a cross, which darkens under the pointer.
fn cross(id: &'static str, color: Hsla, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let theme = *cx.theme();
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let (color, fill) = if pointer.hovered {
            (theme.foreground, 0.1)
        } else {
            (color, 0.)
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let fill = alpha(theme.foreground, fill);
        let fill = animated("fill", fill, Transition::CSS, window, cx);
        pointer
            .track(div().id(id))
            .relative()
            .flex()
            .flex_none()
            .size_7()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(fill)
            .child(lucide::X.size_3p5().text_color(color))
    })
}

fn handle(id: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}
