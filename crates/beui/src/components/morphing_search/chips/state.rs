//! What a chip search remembers between frames, and what can be done to it.

use super::{
    MorphingSearchChipsLabels, Normalize, OnTerms,
    logic::{Kind, Row, same_term},
};
use crate::{
    components::morphing_search::{OnOpenChange, OnText, motion_parts::Cursor},
    field::{Field, FieldEvent},
    prelude::*,
};
use gpui::{
    Context, Entity, FocusHandle, Focusable as _, KeyDownEvent, ScrollHandle, Subscription,
    WeakEntity,
};
use std::rc::Rc;

/// What the panel shows, and goes on showing while it leaves.
#[derive(Clone, Default)]
pub(super) struct Shown {
    /// What was typed, trimmed.
    pub query: String,
    pub rows: Rc<[Row]>,
    pub loading: bool,
}

pub(super) struct Chips {
    pub open: bool,
    pub chips: Vec<SharedString>,
    pub recents: Vec<SharedString>,
    pub field: Entity<Field>,
    /// Holds everything in the search that can have focus.
    pub root: FocusHandle,
    had_focus: bool,
    /// The chip the keyboard has selected, to be removed by the next Backspace.
    pub marked: Option<SharedString>,
    pub cursor: Cursor,
    pub list: ScrollHandle,
    /// The active row and the query as of the last scroll into view.
    pub revealed: Option<(usize, String)>,
    /// How far the chips are scrolled, and how many there were.
    pub scrolled: f32,
    pub chip_count: usize,
    was_open: bool,
    had_panel: bool,
    /// The least height of the panel: the most it has needed since it opened.
    pub floor: f32,
    /// Whether the panel is under the bar.
    pub below: bool,
    /// Whether it was there the last time. beUI picks a side as the panel opens, by when the panel
    /// has already set off from the last one.
    pub came_from_below: bool,
    pub shown: Shown,
    /// What assistive technology was told last.
    pub announcement: SharedString,
    pub actions: Option<Rc<Actions>>,
    _subscription: Subscription,
}

impl Chips {
    pub fn new(open: bool, query: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(window, cx).with_text(query));
        let subscription = cx.subscribe_in(&field, window, |this, _, event, window, cx| {
            let Some(actions) = this.actions.clone() else {
                return;
            };
            let typed = match event {
                FieldEvent::Change => true,
                FieldEvent::Focus => false,
                FieldEvent::Blur | FieldEvent::Submit => return cx.notify(),
            };
            cx.notify();
            // GPUI is drawing when focus moves, which would lose a notification.
            window.defer(cx, move |window, cx| {
                if typed {
                    actions.report_query(window, cx);
                }
                if typed || actions.field_focused(window, cx) {
                    actions.set_open(true, window, cx);
                }
            });
        });
        Self {
            open,
            chips: Vec::new(),
            recents: Vec::new(),
            field,
            root: cx.focus_handle(),
            had_focus: false,
            marked: None,
            cursor: Cursor::default(),
            list: ScrollHandle::new(),
            revealed: None,
            scrolled: 0.,
            chip_count: 0,
            was_open: false,
            had_panel: false,
            floor: 0.,
            below: false,
            came_from_below: false,
            shown: Shown::default(),
            announcement: SharedString::default(),
            actions: None,
            _subscription: subscription,
        }
    }

    /// Whether focus has just left the search.
    pub fn lost_focus(&mut self, window: &Window, cx: &App) -> bool {
        let focused = self.root.contains_focused(window, cx);
        std::mem::replace(&mut self.had_focus, focused) && !focused
    }

    /// Starts afresh as the search and its panel open.
    pub fn follow(&mut self, open: bool, panel: bool) {
        if open && !self.was_open {
            self.cursor = Cursor::default();
        }
        if panel && !self.had_panel {
            self.floor = 0.;
            self.revealed = None;
            self.list = ScrollHandle::new();
        }
        (self.was_open, self.had_panel) = (open, panel);
    }

    /// Whether the panel is about to open.
    pub fn opens_panel(&self, panel: bool) -> bool {
        panel && !self.had_panel
    }
}

/// Everything the search does, with the values it had as it was rendered.
pub(super) struct Actions {
    pub state: WeakEntity<Chips>,
    pub open: bool,
    pub panel: bool,
    pub chips: Vec<SharedString>,
    pub recents: Vec<SharedString>,
    pub rows: Rc<[Row]>,
    pub query: String,
    pub max_chips: Option<usize>,
    pub max_recents: usize,
    pub normalize: Option<Normalize>,
    pub labels: MorphingSearchChipsLabels,
    /// Whether the caller decides on the value itself.
    pub controls_open: bool,
    pub controls_chips: bool,
    pub controls_recents: bool,
    pub on_open_change: Option<OnOpenChange>,
    pub on_chips_change: Option<OnTerms>,
    pub on_recents_change: Option<OnTerms>,
    pub on_query_change: Option<OnText>,
}

impl Actions {
    fn update(&self, cx: &mut App, change: impl FnOnce(&mut Chips, &mut Context<Chips>)) {
        self.state
            .update(cx, |state, cx| {
                change(state, cx);
                cx.notify();
            })
            .ok();
    }

    fn announce(&self, message: String, cx: &mut App) {
        self.update(cx, |state, _| {
            // The same message twice is still news, but only a change is read out.
            let again = state.announcement == message;
            state.announcement = if again { message + "\u{a0}" } else { message }.into();
        });
    }

    fn field_focused(&self, window: &Window, cx: &App) -> bool {
        let field = self.state.read_with(cx, |state, _| state.field.clone());
        field.is_ok_and(|field| field.read(cx).is_focused(window))
    }

    pub fn focus_field(&self, window: &mut Window, cx: &mut App) {
        let focus = self
            .state
            .read_with(cx, |state, cx| state.field.focus_handle(cx));
        if let Ok(focus) = focus {
            focus.focus(window, cx);
        }
    }

    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        if open == self.open {
            return;
        }
        if !self.controls_open {
            self.update(cx, |state, _| state.open = open);
        }
        if let Some(report) = &self.on_open_change {
            report(open, window, cx);
        }
    }

    fn report_query(&self, window: &mut Window, cx: &mut App) {
        let query = self
            .state
            .read_with(cx, |state, cx| state.field.read(cx).text().to_string());
        if let (Some(report), Ok(query)) = (&self.on_query_change, query) {
            report(&query, window, cx);
        }
    }

    pub fn clear_query(&self, window: &mut Window, cx: &mut App) {
        if self.query.is_empty() {
            return;
        }
        self.update(cx, |state, cx| {
            state.field.update(cx, |field, cx| field.set_text("", cx))
        });
        self.report_query(window, cx);
    }

    fn set_chips(&self, chips: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        if !self.controls_chips {
            self.update(cx, |state, _| state.chips.clone_from(&chips));
        }
        if let Some(report) = &self.on_chips_change {
            report(&chips, window, cx);
        }
    }

    pub fn set_recents(&self, recents: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        if !self.controls_recents {
            self.update(cx, |state, _| state.recents.clone_from(&recents));
        }
        if let Some(report) = &self.on_recents_change {
            report(&recents, window, cx);
        }
    }

    pub fn add_chip(&self, term: &str, window: &mut Window, cx: &mut App) {
        let value = match &self.normalize {
            Some(normalize) => normalize(term),
            None => Some(term.trim().to_string()),
        };
        let Some(value) = value.filter(|value| !value.is_empty()) else {
            return;
        };
        let value = SharedString::from(value);
        if !self.chips.iter().any(|chip| same_term(chip, &value)) {
            if let Some(max) = self.max_chips.filter(|max| self.chips.len() >= *max) {
                let limit = self.labels.filter_limit.replace("{max}", &max.to_string());
                return self.announce(limit, cx);
            }
            let mut chips = self.chips.clone();
            chips.push(value.clone());
            self.set_chips(chips, window, cx);
            self.announce(self.labels.filter_added.replace("{term}", &value), cx);
        }
        let mut recents = self.recents.clone();
        recents.retain(|recent| !same_term(recent, &value));
        recents.insert(0, value);
        recents.truncate(self.max_recents);
        self.set_recents(recents, window, cx);
        self.clear_query(window, cx);
    }

    pub fn remove_chip(&self, term: &SharedString, window: &mut Window, cx: &mut App) {
        let mut chips = self.chips.clone();
        chips.retain(|chip| chip != term);
        self.set_chips(chips, window, cx);
        self.announce(self.labels.filter_removed.replace("{term}", term), cx);
        self.focus_field(window, cx);
    }

    pub fn remove_recent(&self, term: &SharedString, window: &mut Window, cx: &mut App) {
        let mut recents = self.recents.clone();
        recents.retain(|recent| recent != term);
        self.set_recents(recents, window, cx);
        self.announce(self.labels.recent_removed.replace("{term}", term), cx);
    }

    pub fn clear_recents(&self, window: &mut Window, cx: &mut App) {
        self.set_recents(Vec::new(), window, cx);
        self.announce(self.labels.recents_cleared.to_string(), cx);
        self.focus_field(window, cx);
    }

    fn mark(&self, chip: Option<SharedString>, cx: &mut App) {
        self.update(cx, |state, _| state.marked = chip);
    }

    /// Marks the chip before or after the marked one, or none past the last.
    fn step_mark(&self, marked: Option<&SharedString>, back: bool, cx: &mut App) {
        let count = self.chips.len();
        let at = marked
            .and_then(|marked| self.chips.iter().position(|chip| chip == marked))
            .unwrap_or(count);
        let to = if back { at.saturating_sub(1) } else { at + 1 };
        self.mark(self.chips.get(to).cloned(), cx);
    }

    /// One press of Escape undoes one thing: the mark, then the text, then the panel.
    pub fn escape(&self, window: &mut Window, cx: &mut App) {
        let marked = self.state.read_with(cx, |state, _| state.marked.is_some());
        if marked.unwrap_or(false) {
            self.mark(None, cx);
        } else if !self.query.is_empty() {
            self.clear_query(window, cx);
        } else {
            self.set_open(false, window, cx);
        }
    }

    /// A key in the field, before the field has it. Says whether it is done with.
    pub fn key_down(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let state = self.state.read_with(cx, |state, cx| {
            let at_start = state.field.read(cx).selection() == (0..0);
            (state.marked.clone(), at_start, state.cursor.clone())
        });
        let Ok((marked, at_start, cursor)) = state else {
            return false;
        };
        let key = event.keystroke.key.as_str();
        if let Some(chip) = &marked {
            match key {
                "backspace" | "delete" => {
                    self.mark(None, cx);
                    self.remove_chip(chip, window, cx);
                    return true;
                }
                "left" | "right" => {
                    self.step_mark(Some(chip), key == "left", cx);
                    return true;
                }
                _ => self.mark(None, cx),
            }
        }
        let ids: Vec<SharedString> = self.rows.iter().map(|row| row.id.clone()).collect();
        let query = self.query.trim();
        let active = self
            .rows
            .get(cursor.row(&ids, query))
            .filter(|_| self.panel);
        match key {
            "escape" if marked.is_some() => {}
            "escape" if !self.query.is_empty() => self.clear_query(window, cx),
            "down" | "up" if !self.open => self.set_open(true, window, cx),
            "down" | "up" => self.update(cx, |state, _| {
                let step = if key == "down" { 1 } else { -1 };
                state.cursor.step(step, &ids, query);
            }),
            "enter" => match active {
                Some(row) => self.add_chip(&row.label, window, cx),
                None => return false,
            },
            "delete" => match active.filter(|row| row.kind == Kind::Recent) {
                Some(row) => self.remove_recent(&row.label, window, cx),
                None => return false,
            },
            // Marks first and removes on the second press, so that a stray key loses no filter.
            "backspace" | "left" if at_start && !self.chips.is_empty() => {
                self.step_mark(None, true, cx);
                if let Some(chip) = self.chips.last().filter(|_| key == "backspace") {
                    self.announce(self.labels.filter_marked.replace("{term}", chip), cx);
                }
            }
            _ => return false,
        }
        true
    }
}
