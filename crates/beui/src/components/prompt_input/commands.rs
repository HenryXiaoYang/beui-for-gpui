//! The list of slash commands.

use super::{OnValue, PromptCommand};
use crate::{
    Transform,
    aria::announcement,
    field::Field,
    overlay::{Dismiss, overlay},
    prelude::*,
    shared::{
        agent::ResizeFrame,
        menu::{item_row, mounted},
    },
};
use gpui::{
    Div, Entity, EntityInputHandler as _, Focusable as _, MouseButton, Role, ScrollHandle, Stateful,
};
use std::{collections::HashMap, ops::Range, rc::Rc};

// The list rises in and drops away faster. Rows fade in and out as the filter changes, and the
// rest slide into place.
const LIST_IN: Transition = Transition::tween(0.18, Ease::OUT);
const LIST_OUT: Transition = Transition::tween(0.12, Ease::OUT);
const ROW_IN: Transition = Transition::tween(0.16, Ease::OUT);
const ROW_OUT: Transition = Transition::tween(0.1, Ease::OUT);
/// The height of a row and of the longest list that doesn't scroll.
const ROW: f32 = 32.;
const TALLEST: f32 = 240.;
/// How far past its edges the list draws rows.
const OVERSCAN: f32 = TALLEST;

/// What the list remembers.
#[derive(Default)]
pub(super) struct State {
    /// The row that was last moved to, and the filter at the time.
    cursor: Option<(SharedString, String)>,
    /// Escape closes the list for the slash at this offset, until there is another one.
    dismissed: Option<usize>,
    /// Pointer moves glide the highlight. Arrow keys jump it: a spring would only trail behind.
    glide: bool,
    /// The rows shown last and the active one, for while the list leaves.
    shown: (Vec<SharedString>, usize),
    /// Where each row is, or was before it left.
    places: HashMap<SharedString, usize>,
    scroll: ScrollHandle,
}

/// The word with a slash before the caret, and the commands it finds.
pub(super) struct Found {
    /// Byte offsets of the word.
    word: Range<usize>,
    query: String,
    commands: Vec<PromptCommand>,
    active: usize,
}

#[derive(Clone)]
pub(super) struct Slash {
    pub commands: Rc<[PromptCommand]>,
    pub field: Entity<Field>,
    pub state: Entity<State>,
    pub on_command: Option<OnValue>,
    pub disabled: bool,
}

/// Where the word that ends `text` starts, if that is with a slash.
pub(super) fn slash_word(text: &str) -> Option<usize> {
    let at = text.rfind('/')?;
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
    let starts = text[..at]
        .chars()
        .next_back()
        .is_none_or(char::is_whitespace);
    (starts && text[at + 1..].chars().all(word)).then_some(at)
}

impl Slash {
    /// What the list shows now, or `None` while it is closed. Reads the field, so that it is
    /// right for keys that come before the next frame.
    fn found(&self, cx: &App) -> Option<Found> {
        if self.disabled || self.commands.is_empty() {
            return None;
        }
        let field = self.field.read(cx);
        let caret = field.selection().start;
        let start = slash_word(&field.text()[..caret])?;
        let query = field.text()[start + 1..caret].to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&query);
        let commands: Vec<_> = self
            .commands
            .iter()
            .filter(|command| has(&command.value) || has(&command.label))
            .cloned()
            .collect();
        let state = self.state.read(cx);
        if commands.is_empty() || state.dismissed == Some(start) {
            return None;
        }
        let cursor = state.cursor.as_ref().filter(|(_, of)| *of == query);
        let active = cursor.and_then(|(value, _)| commands.iter().position(|c| c.value == *value));
        Some(Found {
            word: start..caret,
            query,
            commands,
            active: active.unwrap_or(0),
        })
    }

    fn move_to(&self, value: SharedString, glide: bool, cx: &mut App) {
        let Some(found) = self.found(cx) else {
            return;
        };
        self.state.update(cx, |state, cx| {
            state.cursor = Some((value, found.query));
            state.glide = glide;
            cx.notify();
        });
    }

    fn dismiss(&self, cx: &mut App) {
        if let Some(found) = self.found(cx) {
            self.state.update(cx, |state, cx| {
                state.dismissed = Some(found.word.start);
                cx.notify();
            });
        }
    }

    fn pick(&self, value: &SharedString, window: &mut Window, cx: &mut App) {
        let Some(found) = self.found(cx) else {
            return;
        };
        self.field.update(cx, |field, cx| {
            let units = |at: usize| field.text()[..at].encode_utf16().count();
            let word = units(found.word.start)..units(found.word.end);
            field.replace_text_in_range(Some(word), &format!("/{value} "), window, cx);
        });
        self.field.focus_handle(cx).focus(window, cx);
        if let Some(on_command) = &self.on_command {
            on_command(value, window, cx);
        }
    }

    /// Whether the list used the key.
    pub(super) fn key(&self, key: &str, shift: bool, window: &mut Window, cx: &mut App) -> bool {
        let Some(found) = self.found(cx) else {
            return false;
        };
        match key {
            "up" | "down" => {
                let next = if key == "down" {
                    (found.active + 1).min(found.commands.len() - 1)
                } else {
                    found.active.saturating_sub(1)
                };
                self.move_to(found.commands[next].value.clone(), false, cx);
                let scroll = &self.state.read(cx).scroll;
                let (top, seen) = (next as f32 * ROW, -f32::from(scroll.offset().y));
                let height = (found.commands.len() as f32 * ROW).min(TALLEST);
                let to = seen.max(top + ROW - height).min(top);
                scroll.set_offset(point(px(0.), px(-to)));
            }
            "tab" => self.pick(&found.commands[found.active].value, window, cx),
            "enter" if !shift => self.pick(&found.commands[found.active].value, window, cx),
            "escape" => self.dismiss(cx),
            _ => return false,
        }
        true
    }

    /// The list, while it is open or leaving. Call it on every render.
    pub(super) fn list(
        &self,
        label: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let text = self.field.read(cx).text().as_bytes();
        let slash = |at: &usize| text.get(*at) == Some(&b'/');
        let dismissed = self.state.read(cx).dismissed.filter(slash);
        let found = self.found(cx);
        let open = found.is_some();
        let rows = self.state.update(cx, |state, _| {
            state.dismissed = dismissed;
            if let Some(found) = &found {
                let values = found.commands.iter().map(|command| command.value.clone());
                state.shown = (values.collect(), found.active);
                // Rows that come back under another filter don't bring the cursor back.
                let kept = |(value, of): &(SharedString, String)| {
                    *of == found.query && state.shown.0.contains(value)
                };
                if !state.cursor.as_ref().is_some_and(kept) {
                    state.cursor = None;
                }
            } else {
                state.cursor = None;
            }
            state.shown.clone()
        });
        window.with_id("commands", |window| {
            let (mount, now) = mounted(open, window, cx);
            if !now.shown {
                return None;
            }
            window.with_id(("stay", now.stay), |window| {
                let transition = if open { LIST_IN } else { LIST_OUT };
                let opacity = animated_from(
                    "opacity",
                    0.,
                    f32::from(u8::from(open)),
                    transition,
                    window,
                    cx,
                );
                let place = if open { [0., 1.] } else { [4., 1.] };
                let place = animated_from("place", [6., 0.98], place, transition, window, cx);
                if !open && opacity == 0. {
                    mount.update(cx, |mount, _| mount.shown = false);
                    self.state.update(cx, |state, _| state.places.clear());
                    return None;
                }
                let [y, scale] = if motion::reduced_motion(cx) {
                    [0., 1.]
                } else {
                    place
                };
                let content = div().p_2().child(self.rows(rows, open, label, window, cx));
                let panel = div()
                    .relative()
                    .w_full()
                    .when(open, |this| this.occlude())
                    // The field keeps the focus.
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .child(
                        ResizeFrame::new("frame", content)
                            .anchored_at_bottom()
                            .w_full(),
                    );
                // Only here so that Escape closes the list before anything the input is in.
                let this = self.clone();
                let escape = open.then(|| {
                    overlay("escape", div()).on_dismiss(move |reason, _, cx| {
                        if reason == Dismiss::Escape {
                            this.dismiss(cx);
                        }
                    })
                });
                let panel = effect(panel)
                    .opacity(opacity)
                    .transform(Transform::new().translate(0., y).scale(scale))
                    .origin(0., 1.);
                Some(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_full()
                        .mb_2()
                        .child(panel)
                        .children(escape),
                )
            })
        })
    }

    fn rows(
        &self,
        (shown, active): (Vec<SharedString>, usize),
        open: bool,
        label: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let reduce = motion::reduced_motion(cx);
        let (glide, scroll) = {
            let state = self.state.read(cx);
            (state.glide, state.scroll.clone())
        };
        let current = shown.get(active).cloned();
        let spoken = self
            .commands
            .iter()
            .find(|c| Some(&c.value) == current.as_ref());
        // The field keeps the focus, so it is said which row the keys have reached.
        let spoken = spoken.filter(|_| open).map(|command| {
            let description = command.description.as_ref();
            let description = description.map_or(String::new(), |words| format!(", {words}"));
            announcement("active", format!("{}{description}", command.label))
        });
        let id = |value: &SharedString| ElementId::from(value.clone());
        let present = motion::presence_list("rows", &shown, ROW_IN, ROW_OUT, window, cx);
        let rows: Vec<_> = self.state.update(cx, |state, _| {
            let now = shown.iter().enumerate();
            let now = now.map(|(place, value)| (value.clone(), place));
            state.places.extend(now);
            let rows = present
                .into_iter()
                .filter_map(|row| Some((*state.places.get(&row.key)?, row)));
            let rows: Vec<_> = rows.collect();
            state.places = rows
                .iter()
                .map(|(place, row)| (row.key.clone(), *place))
                .collect();
            let seen = -f32::from(state.scroll.offset().y);
            let near = seen - OVERSCAN - ROW..seen + TALLEST + OVERSCAN;
            let rows = rows.into_iter();
            // A screen reader only finds what is drawn.
            let all = window.is_a11y_active();
            rows.filter(|(place, _)| all || near.contains(&(*place as f32 * ROW)))
                .collect()
        });
        let content = shown.len() as f32 * ROW;
        let height = content.min(TALLEST);
        let slide = |slides: bool| match slides {
            true => motion::SPRING_LAYOUT_FROM_REST,
            false => Transition::NONE,
        };
        // It goes to where the active row will be, not along with the row.
        let highlight = active as f32 * ROW - height;
        let highlight = animated("highlight", highlight, slide(glide && !reduce), window, cx);
        let highlight = highlight + height;
        let count = shown.len();
        let draw = |(place, row): (usize, motion::Present<SharedString>)| {
            let command = self.commands.iter().find(|c| c.value == row.key)?;
            // Beside the input, which doesn't move, a row is as far up as the list below it is
            // high.
            let up = place as f32 * ROW - height;
            let up = window.with_id(id(&row.key), |window| {
                animated("up", up, slide(!reduce), window, cx)
            });
            let active = current.as_ref() == Some(&row.key);
            let element = self
                .row(command, open && row.presence.open, active, cx)
                .aria_position_in_set(place + 1)
                .aria_size_of_set(count);
            let shown = if row.initial {
                1.
            } else {
                row.presence.progress
            };
            let shown = if row.presence.open {
                shown
            } else {
                row.presence.progress
            };
            let line = |top: f32| div().absolute().left_0().right_0().top(px(top)).h(px(ROW));
            let behind = active.then(|| {
                let color = alpha(cx.theme().foreground, 0.07);
                line(highlight).rounded_lg().bg(color)
            });
            let layer = div()
                .cover()
                .children(behind)
                .child(line(up + height).child(element));
            Some(effect(layer).opacity(shown))
        };
        let rows: Vec<_> = rows.into_iter().filter_map(draw).collect();
        let list = div()
            .id("list")
            .role(Role::ListBox)
            .aria_label(label)
            .relative()
            .h(px(height))
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            // The rows are placed on top of the room they take.
            .child(div().flex_none().h(px(content)))
            .children(rows);
        div().child(list).children(spoken)
    }

    fn row(&self, command: &PromptCommand, present: bool, active: bool, cx: &App) -> Stateful<Div> {
        #[cfg(test)]
        super::tests::BUILT.set(super::tests::BUILT.get() + 1);
        let theme = *cx.theme();
        let id = ElementId::from(command.value.clone());
        item_row(id)
            .h_full()
            .gap_2p5()
            .text_color(theme.foreground)
            .role(Role::ListBoxOption)
            .aria_label(command.label.clone())
            .when_some(command.description.clone(), |this, words| {
                this.aria_description(words)
            })
            .aria_selected(active)
            .when(active && present, |this| this.aria_active_descendant())
            .children(command.icon.as_ref().map(|icon| {
                div()
                    .flex()
                    .flex_none()
                    .text_color(theme.muted_foreground)
                    .child(icon.element(16.))
            }))
            .child(
                div()
                    .flex_none()
                    .child(text(command.label.clone()).nowrap()),
            )
            .children(command.description.clone().map(|description| {
                div()
                    .min_w_0()
                    .type_xs()
                    .text_color(theme.muted_foreground)
                    .child(text(description).truncate())
            }))
            .child(
                div()
                    .ml_auto()
                    .flex_none()
                    .mono()
                    .type_xs()
                    .text_color(alpha(theme.muted_foreground, 0.7))
                    .child(text(format!("/{}", command.value)).nowrap()),
            )
            .when(present, |this| {
                let (hovered, clicked) = (self.clone(), self.clone());
                let (to, value) = (command.value.clone(), command.value.clone());
                this.on_mouse_move(move |_, _, cx| {
                    if !active {
                        hovered.move_to(to.clone(), true, cx);
                    }
                })
                .on_click(move |_, window, cx| clicked.pick(&value, window, cx))
            })
    }
}
