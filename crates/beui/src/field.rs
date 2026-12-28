//! Editable text: what `<input>` and `<textarea>` are to beUI's own components.

mod lines;
#[cfg(any(
    feature = "input",
    feature = "password-reveal",
    feature = "prompt-input"
))]
mod watched;

use crate::{
    prelude::*,
    text::{from_right, paint_line},
};
use beui_enhance::without_font_smoothing;
use gpui::{
    Bounds, ClipboardItem, Context, CursorStyle, ElementInputHandler, Entity, EntityInputHandler,
    EventEmitter, FocusHandle, Focusable, GlobalElementId, Hitbox, HitboxBehavior,
    InspectorElementId, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Point, ScrollHandle, Style, Subscription, Task, TextAlign, UTF16Selection, fill,
    relative,
};
use lines::{Lines, Row, Rows};
use std::{cell::Cell, ops::Range, panic::Location, rc::Rc};
use unicode_segmentation::UnicodeSegmentation as _;
#[cfg(any(
    feature = "input",
    feature = "password-reveal",
    feature = "prompt-input"
))]
pub(crate) use watched::{OnText, Watched};

/// What a [`Field`] tells those who subscribe to it: `cx.subscribe(&field, ..)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldEvent {
    /// The user changed the text.
    Change,
    /// Enter was pressed in a field of one line.
    Submit,
    /// It took the focus.
    Focus,
    /// It lost the focus.
    Blur,
}

impl EventEmitter<FieldEvent> for Field {}

thread_local! {
    /// Whether the last key pressed was Tab.
    static TAB_WAS_LAST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) fn init(cx: &mut App) {
    cx.intercept_keystrokes(|event, _, _| TAB_WAS_LAST.set(event.keystroke.key == "tab"))
        .detach();
}

/// The text of a field and its caret. Create one with [`Field::new`] and show it with [`field`].
pub struct Field {
    focus: FocusHandle,
    text: String,
    /// Byte offsets, always on grapheme boundaries. The caret is at `head`.
    anchor: usize,
    head: usize,
    /// The caret stands at the end of the row before `head`, where a long word or a text without
    /// spaces wraps, and not at the start of the next one.
    upstream: bool,
    /// Where Up and Down aim, across shorter rows.
    column: Option<f32>,
    /// Text an input method is still composing.
    marked: Option<Range<usize>>,
    placeholder: SharedString,
    multiline: bool,
    masked: bool,
    disabled: bool,
    max_length: Option<usize>,
    accepts: Option<fn(char) -> bool>,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    /// What the last key did, which the next one may join as one undo step.
    typing: Option<Typing>,
    /// What the button was pressed on, while it is held.
    pressed: Option<(Grain, Range<usize>)>,
    layout: Option<FieldLayout>,
    /// The length of the text and the selection when the caret was last brought into view.
    revealed: Option<(usize, Range<usize>)>,
    scroll: Point<Pixels>,
    /// The caret stays lit while it moves and blinks from then on.
    moved_at: f64,
    /// Draws the field again when the caret comes or goes.
    blink: Option<Task<()>>,
    _subscriptions: [Subscription; 2],
}

/// One step of undoing: `old` was replaced by `new` at a byte offset.
struct Edit {
    at: usize,
    old: String,
    new: String,
    /// The anchor and the head before and after.
    before: (usize, usize),
    after: (usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Typing {
    Added,
    Deleted,
}

/// What a press takes, and dragging extends by.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grain {
    Character,
    Word,
    /// All of the text in a field of one line.
    Paragraph,
}

struct FieldLayout {
    /// Whether rows stand in the middle, as under `text-center`.
    centered: bool,
    /// What the text was shaped for.
    look: Look,
    lines: Rc<Lines>,
    rows: Rows,
    bounds: Bounds<Pixels>,
}

/// Everything beside the text that decides what it looks like.
#[derive(Clone, PartialEq)]
struct Look {
    style: gpui::TextStyle,
    rem: Pixels,
    scale: f32,
    tracking: f32,
}

thread_local! {
    static CARET_VISIBLE: Cell<bool> = const { Cell::new(true) };
}

/// Hides carets, whose blinking makes screenshots differ.
#[doc(hidden)]
pub fn set_caret_visible(visible: bool) {
    CARET_VISIBLE.set(visible);
}

impl Focusable for Field {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Field {
    /// Reads `Field::new(window, cx).placeholder("Email")` inside `cx.new`.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let subscriptions = [
            cx.on_focus(&focus, window, |this, window, cx| {
                this.moved_at = motion::now(cx);
                // As in a browser, Tab into a line of text selects it.
                if TAB_WAS_LAST.get() && window.last_input_was_keyboard() && !this.multiline {
                    this.select_all(cx);
                }
                cx.emit(FieldEvent::Focus);
                cx.notify();
            }),
            cx.on_blur(&focus, window, |this, _, cx| {
                this.marked = None;
                cx.emit(FieldEvent::Blur);
                cx.notify();
            }),
        ];
        Self {
            focus,
            text: String::new(),
            anchor: 0,
            head: 0,
            upstream: false,
            column: None,
            marked: None,
            placeholder: SharedString::default(),
            multiline: false,
            masked: false,
            disabled: false,
            max_length: None,
            accepts: None,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: None,
            pressed: None,
            layout: None,
            revealed: None,
            scroll: Point::default(),
            moved_at: 0.,
            blink: None,
            _subscriptions: subscriptions,
        }
    }

    /// Shown in a muted color while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The text it starts with, with the caret at its end. [`max_length`](Self::max_length) and
    /// [`accepts`](Self::accepts) don't apply to it.
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into().replace("\r\n", "\n");
        self.anchor = self.text.len();
        self.head = self.text.len();
        self
    }

    /// Wraps and takes line breaks, like a `<textarea>`. Its height follows its content.
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }

    #[cfg(feature = "prompt-input")]
    pub(crate) fn set_multiline(&mut self, cx: &mut Context<Self>) {
        if !self.multiline {
            self.multiline = true;
            cx.notify();
        }
    }

    /// Shows bullets, like a password input.
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// The most characters it takes.
    pub fn max_length(mut self, length: usize) -> Self {
        self.max_length = Some(length);
        self
    }

    /// Drops typed and pasted characters that `accepts` refuses.
    pub fn accepts(mut self, accepts: fn(char) -> bool) -> Self {
        self.accepts = Some(accepts);
        self
    }

    /// What is in the field now, also when it is [`masked`](Self::masked).
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text without a [`FieldEvent::Change`], and puts the caret at its end.
    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        let text = text.into().replace("\r\n", "\n");
        if text == self.text {
            return;
        }
        self.text = text;
        self.marked = None;
        self.undo.clear();
        self.redo.clear();
        self.move_head(self.text.len(), false, cx);
    }

    /// Changes the [`placeholder`](Self::placeholder) of a field that exists.
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let placeholder = placeholder.into();
        if self.placeholder != placeholder {
            self.placeholder = placeholder;
            cx.notify();
        }
    }

    /// Shows bullets or the text itself, for a button that reveals a password.
    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        if self.masked != masked {
            self.masked = masked;
            cx.notify();
        }
    }

    /// While it is disabled, nothing the user does changes the text. [`set_text`](Self::set_text)
    /// still does.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    /// Whether the keys go to this field.
    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Selected byte range of the text.
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    /// Selects the whole text, as Cmd+A does.
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.anchor = 0;
        self.move_head(self.text.len(), true, cx);
    }

    /// Puts the caret at byte `at`, or before the character that is there.
    pub fn move_to(&mut self, at: usize, cx: &mut Context<Self>) {
        self.move_head(at, false, cx);
    }

    /// Replaces the selection, as typing does.
    pub fn insert(&mut self, text: &str, cx: &mut Context<Self>) {
        self.replace(self.selection(), text, cx);
    }

    fn move_head(&mut self, to: usize, select: bool, cx: &mut Context<Self>) {
        // Rows are those of the last frame, and the text may have changed since.
        self.head = self.text.floor_char_boundary(to);
        if !select {
            self.anchor = self.head;
        }
        self.typing = None;
        self.upstream = false;
        self.column = None;
        self.moved_at = motion::now(cx);
        cx.notify();
    }

    fn cleaned(&self, text: &str, replaced: &Range<usize>) -> String {
        let text = text.replace("\r\n", "\n");
        let mut text: String = text
            .chars()
            .filter(|c| self.multiline || !matches!(c, '\n' | '\r'))
            .filter(|c| self.accepts.is_none_or(|accepts| accepts(*c)))
            .collect();
        if let Some(max) = self.max_length {
            let kept = self.text.chars().count() - self.text[replaced.clone()].chars().count();
            text = text.chars().take(max.saturating_sub(kept)).collect();
        }
        text
    }

    /// Returns where the new text is, if there was anything to change.
    fn replace(
        &mut self,
        range: Range<usize>,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        if self.disabled {
            return None;
        }
        let new = self.cleaned(text, &range);
        if new.is_empty() && (range.is_empty() || !text.is_empty()) {
            return None;
        }
        // As in a browser, one step takes back everything that was typed, or deleted, in a row. What
        // is typed right after deleting belongs to that.
        let typed = new.graphemes(true).count() == 1;
        let joins = typed && range.is_empty() && self.typing.is_some();
        // What an input method writes is one step too, however often it changes its mind.
        let composing = !range.is_empty() && self.marked.as_ref() == Some(&range);
        let before = (self.anchor, self.head);
        let old = self.text[range.clone()].to_owned();
        self.text.replace_range(range.clone(), &new);
        self.marked = None;
        self.redo.clear();
        let at = range.start;
        let end = at + new.len();
        match self.undo.last_mut() {
            Some(edit) if joins || composing => {
                edit.new
                    .replace_range(at - edit.at..range.end - edit.at, &new);
                edit.after = (end, end);
                if edit.old.is_empty() && edit.new.is_empty() {
                    // The input method gave up.
                    self.undo.pop();
                }
            }
            _ => {
                if self.undo.len() == 200 {
                    self.undo.remove(0);
                }
                self.undo.push(Edit {
                    at,
                    old,
                    new,
                    before,
                    after: (end, end),
                });
            }
        }
        self.move_head(end, false, cx);
        self.typing = typed.then_some(Typing::Added);
        cx.emit(FieldEvent::Change);
        Some(at..end)
    }

    /// What the Backspace and Delete keys do to `range`.
    fn delete(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        let joins = self.typing == Some(Typing::Deleted);
        self.marked = None;
        if self.replace(range, "", cx).is_none() {
            return;
        }
        self.typing = Some(Typing::Deleted);
        if joins
            && let Some(edit) = self.undo.pop()
            && let Some(step) = self.undo.last_mut()
        {
            if edit.at < step.at {
                step.old.insert_str(0, &edit.old);
            } else {
                step.old.push_str(&edit.old);
            }
            step.at = edit.at;
            step.after = edit.after;
        }
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(edit) = self.undo.pop() {
            self.swap(edit.at, &edit.new, &edit.old, edit.before, cx);
            self.redo.push(edit);
        }
    }

    fn redo(&mut self, cx: &mut Context<Self>) {
        if let Some(edit) = self.redo.pop() {
            self.swap(edit.at, &edit.old, &edit.new, edit.after, cx);
            self.undo.push(edit);
        }
    }

    fn swap(
        &mut self,
        at: usize,
        from: &str,
        to: &str,
        (anchor, head): (usize, usize),
        cx: &mut Context<Self>,
    ) {
        self.text.replace_range(at..at + from.len(), to);
        self.marked = None;
        self.anchor = anchor;
        self.move_head(head, true, cx);
        cx.emit(FieldEvent::Change);
    }

    fn before(&self, at: usize) -> usize {
        self.text[..at]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn after(&self, at: usize) -> usize {
        self.text[at..]
            .graphemes(true)
            .next()
            .map_or(at, |g| at + g.len())
    }

    fn word_before(&self, at: usize) -> usize {
        if self.masked {
            return 0;
        }
        self.text[..at]
            .split_word_bound_indices()
            .rfind(|(_, word)| !word.trim().is_empty())
            .map_or(0, |(i, _)| i)
    }

    fn word_after(&self, at: usize) -> usize {
        if self.masked {
            return self.text.len();
        }
        let mut words = self.text[at..].split_word_bound_indices();
        let end = words
            // Windows stops at the end of a line too.
            .find(|(_, word)| {
                !word.trim().is_empty() || cfg!(target_os = "windows") && *word == "\n"
            })
            .map_or(self.text.len(), |(i, word)| at + i + word.len());
        self.after_spaces(end)
    }

    /// On Windows the spaces after a word belong to it.
    fn after_spaces(&self, at: usize) -> usize {
        if !cfg!(target_os = "windows") {
            return at;
        }
        let rest = &self.text[at..];
        self.text.len() - rest.trim_start_matches([' ', '\t']).len()
    }

    /// Where the row of the caret starts and ends.
    fn caret_row(&self) -> (usize, usize) {
        let Some((layout, index)) = self.layout.as_ref().map(|it| (it, self.row(it))) else {
            return (0, self.text.len());
        };
        let row = layout.rows[index];
        (self.real_offset(row.start), self.real_offset(row.stop))
    }

    /// The index of that row.
    fn row(&self, layout: &FieldLayout) -> usize {
        layout.row_at(self.shown_offset(self.head), self.upstream)
    }

    /// Moves to `at`, which is in row `index`.
    fn move_in_row(&mut self, at: usize, index: usize, select: bool, cx: &mut Context<Self>) {
        self.move_head(at, select, cx);
        let next = self.layout.as_ref().and_then(|it| it.rows.get(index + 1));
        self.upstream = next.is_some_and(|next| next.start == self.shown_offset(at));
    }

    fn move_to_row_end(&mut self, select: bool, cx: &mut Context<Self>) {
        let index = self.layout.as_ref().map_or(0, |layout| self.row(layout));
        self.move_in_row(self.caret_row().1, index, select, cx);
    }

    /// Offsets in the shown text, which differs from the real one when it is masked.
    fn shown_offset(&self, at: usize) -> usize {
        if self.masked {
            self.text[..at].graphemes(true).count() * BULLET.len()
        } else {
            at
        }
    }

    fn real_offset(&self, at: usize) -> usize {
        if self.masked {
            self.text
                .grapheme_indices(true)
                .nth(at / BULLET.len())
                .map_or(self.text.len(), |(i, _)| i)
        } else {
            at
        }
    }

    fn vertical(&mut self, down: bool, select: bool, cx: &mut Context<Self>) {
        let target = self.layout.as_ref().and_then(|layout| {
            let index = self.row(layout);
            let next = index.checked_add_signed(if down { 1 } else { -1 })?;
            layout.rows.get(next)?;
            let here = || layout.x(index, self.shown_offset(self.head));
            let x = self.column.unwrap_or_else(here);
            Some((next, x, self.real_offset(layout.nearest(next, x))))
        });
        if let Some((row, x, at)) = target {
            self.move_in_row(at, row, select, cx);
            self.column = Some(x);
        } else {
            self.move_head(if down { self.text.len() } else { 0 }, select, cx);
        }
    }

    /// What a press of the left button does: the caret goes to the pointer, two clicks take the word
    /// and three the paragraph, and dragging takes more of the same. The text listens by itself.
    /// This is for a box around it whose padding belongs to the field too.
    pub fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        window.focus(&self.focus, cx);
        let (at, row) = self.under(event.position);
        let grain = match event.click_count {
            0 | 1 => Grain::Character,
            2 => Grain::Word,
            _ => Grain::Paragraph,
        };
        if grain == Grain::Character {
            self.move_in_row(at, row, event.modifiers.shift, cx);
            self.pressed = Some((grain, self.anchor..self.anchor));
        } else {
            let taken = self.around(at, grain);
            self.anchor = taken.start;
            self.move_head(taken.end, true, cx);
            self.pressed = Some((grain, taken));
        }
    }

    /// Extends the selection to the pointer.
    fn drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some((grain, first)) = self.pressed.clone() else {
            return;
        };
        let (at, row) = self.under(position);
        if grain == Grain::Character {
            return self.move_in_row(at, row, true, cx);
        }
        let taken = self.around(at, grain);
        if taken.start < first.start {
            self.anchor = first.end;
            self.move_head(taken.start, true, cx);
        } else {
            self.anchor = first.start;
            self.move_head(taken.end.max(first.end), true, cx);
        }
    }

    /// The word or paragraph at `at`.
    fn around(&self, at: usize, grain: Grain) -> Range<usize> {
        if self.masked || !self.multiline && grain == Grain::Paragraph {
            return 0..self.text.len();
        }
        let start = self.text[..at].rfind('\n').map_or(0, |at| at + 1);
        let end = self.text[at..]
            .find('\n')
            .map_or(self.text.len(), |to| at + to);
        if grain == Grain::Paragraph {
            // With its line break, as in a browser.
            return start..(end + 1).min(self.text.len());
        }
        let words = self.text[start..end].split_word_bound_indices();
        let mut words = words.map(|(i, word)| start + i..start + i + word.len());
        // After the last word that one is taken.
        let mut last = at..at;
        let word = words
            .find(|word| {
                last = word.clone();
                word.contains(&at)
            })
            .unwrap_or(last);
        word.start..self.after_spaces(word.end)
    }

    /// The offset nearest to `position`, and its row.
    fn under(&self, position: Point<Pixels>) -> (usize, usize) {
        let Some(layout) = &self.layout else {
            return (0, 0);
        };
        let local = position - layout.bounds.origin + self.scroll;
        let row = (f32::from(local.y) / layout.lines.metrics().line_height).max(0.) as usize;
        let row = row.min(layout.rows.len() - 1);
        let at = self.real_offset(layout.nearest(row, f32::from(local.x)));
        // The text may have changed since that was drawn.
        (self.text.floor_char_boundary(at), row)
    }

    fn copy(&self, cx: &mut App) {
        let range = self.selection();
        if !range.is_empty() && !self.masked {
            cx.write_to_clipboard(ClipboardItem::new_string(self.text[range].to_string()));
        }
    }

    /// Whether the key meant something here.
    fn key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        // It keeps the focus if it had it, unlike in a browser.
        if self.disabled {
            return false;
        }
        let keys = event.keystroke.modifiers;
        let mac = cfg!(target_os = "macos");
        let (word, jump) = if mac {
            (keys.alt, keys.platform)
        } else {
            (keys.control && !keys.alt, false)
        };
        // Windows sends AltGr, which types letters, as both of these.
        let command = if mac {
            keys.platform
        } else {
            keys.control && !keys.alt
        };
        let select = keys.shift;
        let selection = self.selection();
        let mut key = event.keystroke.key.as_str();
        if self.marked.is_some() && key == "enter" {
            // It confirms what an input method writes, and does nothing else.
            return true;
        }
        if mac && keys.control && !keys.platform && !keys.alt {
            // Every text field of the system knows these.
            key = match key {
                "a" => "home",
                "e" => "end",
                "b" => "left",
                "f" => "right",
                "p" => "up",
                "n" => "down",
                "d" => "delete",
                "h" => "backspace",
                key => key,
            };
        }
        let key = match key {
            "left" if self.reads_left() => "right",
            "right" if self.reads_left() => "left",
            key => key,
        };
        match key {
            "left" | "right" if !select && !selection.is_empty() && !word && !jump => {
                let left = key == "left";
                self.move_head(
                    if left { selection.start } else { selection.end },
                    false,
                    cx,
                );
            }
            "left" => {
                let to = match (jump, word) {
                    (true, _) => self.caret_row().0,
                    (_, true) => self.word_before(self.head),
                    _ => self.before(self.head),
                };
                self.move_head(to, select, cx);
            }
            "right" if jump => self.move_to_row_end(select, cx),
            "right" => {
                let to = if word {
                    self.word_after(self.head)
                } else {
                    self.after(self.head)
                };
                self.move_head(to, select, cx);
            }
            "home" if command && !mac => self.move_head(0, select, cx),
            "end" if command && !mac => self.move_head(self.text.len(), select, cx),
            "up" | "down" if jump || (cfg!(not(target_os = "linux")) && !self.multiline) => {
                let end = if key == "up" { 0 } else { self.text.len() };
                self.move_head(end, select, cx);
            }
            "up" if self.multiline => self.vertical(false, select, cx),
            "down" if self.multiline => self.vertical(true, select, cx),
            "home" => self.move_head(self.caret_row().0, select, cx),
            "end" => self.move_to_row_end(select, cx),
            "backspace" => {
                let start = match (selection.is_empty(), jump, word) {
                    (false, ..) => selection.start,
                    (_, true, _) => self.caret_row().0,
                    (_, _, true) => self.word_before(self.head),
                    _ => self.before(self.head),
                };
                self.delete(start..selection.end, cx);
            }
            "delete" if keys.shift && !mac => self.cut(cx),
            "delete" => {
                let end = match (selection.is_empty(), word) {
                    (false, _) => selection.end,
                    (_, true) => self.word_after(self.head),
                    _ => self.after(self.head),
                };
                self.delete(selection.start..end, cx);
            }
            "enter" if self.multiline && !keys.platform && !keys.control => self.insert("\n", cx),
            "enter" if !self.multiline => cx.emit(FieldEvent::Submit),
            "a" if command => self.select_all(cx),
            "c" if command => self.copy(cx),
            "insert" if command && !mac => self.copy(cx),
            "x" if command => self.cut(cx),
            "v" if command => self.paste(cx),
            "insert" if keys.shift && !mac => self.paste(cx),
            "z" if command && keys.shift => self.redo(cx),
            "z" if command => self.undo(cx),
            "y" if keys.control && !keys.alt => self.redo(cx),
            _ => return false,
        }
        true
    }

    /// Whether the text at the caret is read from right to left.
    fn reads_left(&self) -> bool {
        let before = self.text[..self.head].chars().rev();
        let mut around = before.chain(self.text[self.head..].chars());
        !self.masked && around.find_map(from_right).unwrap_or(false)
    }

    fn cut(&mut self, cx: &mut Context<Self>) {
        self.copy(cx);
        if !self.masked {
            self.replace(self.selection(), "", cx);
        }
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.insert(&text, cx);
        }
    }

    /// Scrolls to the caret if it has moved since the last time.
    fn reveal_caret(&mut self, scroll: &ScrollHandle, window: &mut Window) {
        let now = (self.text.len(), self.selection());
        let Some(before) = self.revealed.replace(now.clone()) else {
            return;
        };
        let Some(layout) = self.layout.as_ref().filter(|_| before != now) else {
            return;
        };
        let metrics = layout.lines.metrics();
        let tall = caret_height(metrics.font_size).round();
        let row = self.row(layout) as f32;
        let inside = row * metrics.line_height + (metrics.line_height - tall) / 2.;
        let (view, mut offset) = (scroll.bounds(), scroll.offset());
        let top = f32::from(layout.bounds.top() - view.top() - offset.y) + inside;
        let scrolled = -f32::from(offset.y);
        let typed = before.0 != now.0;
        let shown = reveal(scrolled, view.size.height.into(), top, tall, typed);
        if shown != scrolled {
            offset.y = px(-shown);
            scroll.set_offset(offset);
            window.request_animation_frame();
        }
    }

    fn byte_at_utf16(&self, at: usize) -> usize {
        let mut units = 0;
        for (i, c) in self.text.char_indices() {
            if units >= at {
                return i;
            }
            units += c.len_utf16();
        }
        self.text.len()
    }

    fn to_utf16(&self, range: Range<usize>) -> Range<usize> {
        let units = |at: usize| self.text[..at].encode_utf16().count();
        units(range.start)..units(range.end)
    }

    fn range_from_utf16(&self, range: Range<usize>) -> Range<usize> {
        self.byte_at_utf16(range.start)..self.byte_at_utf16(range.end)
    }
}

/// How tall the caret is, as in Chrome.
fn caret_height(font_size: Pixels) -> f32 {
    f32::from(font_size) * 1.21
}

/// How far Chrome scrolls a `<textarea>` of `height`, from `scrolled`, for a caret that is `tall` and
/// at `top`. One that moved out of sight without any typing goes to the middle.
fn reveal(scrolled: f32, height: f32, top: f32, tall: f32, typed: bool) -> f32 {
    let hidden = top + tall <= scrolled || top >= scrolled + height;
    let shown = if hidden && !typed {
        top + (tall - height) / 2.
    } else {
        scrolled.max(top + tall - height).min(top)
    };
    shown.max(0.)
}

const BULLET: &str = "•";

impl FieldLayout {
    /// The row `at` is on. Where the text wraps in the middle of a word that is the next one,
    /// unless `upstream`.
    fn row_at(&self, at: usize, upstream: bool) -> usize {
        let before = |row: &Row| row.start < at || (row.start == at && !upstream);
        self.rows.partition_point(before).max(1) - 1
    }

    /// How far row `index` is from the left.
    fn indent(&self, index: usize) -> f32 {
        if self.centered {
            (f32::from(self.bounds.size.width) - self.rows[index].width).max(0.) / 2.
        } else {
            0.
        }
    }

    /// Where the character at `at` starts in row `index`.
    fn x(&self, index: usize, at: usize) -> f32 {
        self.indent(index) + self.lines.advance(&self.rows[index], at)
    }

    /// The offset nearest to `x` in row `index`.
    fn nearest(&self, index: usize, x: f32) -> usize {
        self.lines
            .nearest(&self.rows[index], x - self.indent(index))
    }
}

impl EntityInputHandler for Field {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(range);
        adjusted.replace(self.to_utf16(range.clone()));
        Some(self.text[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.to_utf16(self.selection()),
            reversed: self.head < self.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|range| self.to_utf16(range))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = None;
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .map(|range| self.range_from_utf16(range))
            .or(self.marked.clone())
            .unwrap_or(self.selection());
        self.replace(range, text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .map(|range| self.range_from_utf16(range))
            .or(self.marked.clone())
            .unwrap_or(self.selection());
        if let Some(written) = self.replace(range, text, cx) {
            self.marked = (!written.is_empty()).then_some(written);
        }
        if let (Some(selected), Some(marked)) = (selected, self.marked.clone()) {
            let start = self.to_utf16(0..marked.start).end;
            let selected = self.range_from_utf16(start + selected.start..start + selected.end);
            // Not all of it may have fitted in.
            self.anchor = selected.start.min(marked.end);
            self.head = selected.end.min(marked.end);
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let at = self.byte_at_utf16(range.start);
        let upstream = self.upstream && at == self.head;
        let at = self.shown_offset(at);
        let line = layout.row_at(at, upstream);
        let height = px(layout.lines.metrics().line_height);
        let origin =
            bounds.origin - self.scroll + point(px(layout.x(line, at)), height * line as f32);
        Some(Bounds::new(origin, size(px(1.), height)))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let (at, _) = self.under(point);
        Some(self.to_utf16(0..at).end)
    }

    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        !self.disabled
    }
}

/// Shows a [`Field`] in the text style around it, as wide as its parent. It draws no border or
/// background of its own.
pub fn field(state: &Entity<Field>) -> FieldElement {
    FieldElement {
        state: state.clone(),
        placeholder_color: None,
        caret_color: None,
        selection_color: None,
        tracking: 0.,
        snug: false,
        scroll: None,
        label: None,
        description: None,
        aria: None,
        style: StyleRefinement::default(),
    }
}

type Aria = Box<dyn FnOnce(&mut gpui::accesskit::Node)>;

/// A [`Field`] on the page, from [`field`]. It has no border or padding of its own: `Styled` gives
/// it those.
#[derive(IntoElement)]
pub struct FieldElement {
    state: Entity<Field>,
    placeholder_color: Option<Hsla>,
    caret_color: Option<Hsla>,
    selection_color: Option<Hsla>,
    tracking: f32,
    snug: bool,
    scroll: Option<ScrollHandle>,
    label: Option<SharedString>,
    description: Option<SharedString>,
    aria: Option<Aria>,
    style: StyleRefinement,
}

impl FieldElement {
    /// The muted foreground by default.
    pub fn placeholder_color(mut self, color: impl Into<Hsla>) -> Self {
        self.placeholder_color = Some(color.into());
        self
    }

    /// CSS `caret-color`. That of the text by default.
    pub fn caret_color(mut self, color: impl Into<Hsla>) -> Self {
        self.caret_color = Some(color.into());
        self
    }

    /// The background of the selected text: Tailwind's `selection:bg-*`.
    pub fn selection_color(mut self, color: impl Into<Hsla>) -> Self {
        self.selection_color = Some(color.into());
        self
    }

    /// CSS `letter-spacing` in em, as in [`crate::text::tracking`].
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    /// What the field is for, for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// More about it, such as what is wrong with the text.
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Whatever else assistive technology should know, such as `node.set_invalid(Invalid::True)`. It
    /// knows of a disabled field by itself. Only the last call counts.
    pub fn aria(mut self, change: impl FnOnce(&mut gpui::accesskit::Node) + 'static) -> Self {
        self.aria = Some(Box::new(change));
        self
    }

    /// Makes it the text field of a list of suggestions, `role="combobox"`. The list has to say which
    /// row is active with [`announcement`](crate::aria::announcement).
    // Only some components use it.
    #[cfg_attr(not(feature = "all"), allow(dead_code))]
    pub(crate) fn combobox(self, open: bool) -> Self {
        self.aria(move |node| {
            node.set_role(gpui::Role::EditableComboBox);
            node.set_expanded(open);
            node.set_has_popup(gpui::accesskit::HasPopup::Listbox);
        })
    }

    /// For an `<input>` that is as high as its line, not counting padding. Chromium puts the text
    /// half a pixel higher there than in a taller one, such as with Tailwind's `h-9`.
    pub fn snug(mut self) -> Self {
        self.snug = true;
        self
    }

    /// Scrolls to the caret when it moves, as a `<textarea>` does, for a field of several lines in an
    /// element that has `overflow_y_scroll` and tracks `scroll`.
    // shortcut: it shows a frame after the caret moved, because GPUI has laid the scrolling element
    // out by the time the caret's place is known; scroll inside `Field` if that is ever visible.
    pub fn keep_caret_in_view(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}

impl Styled for FieldElement {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FieldElement {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .placeholder_color
            .unwrap_or(cx.theme().muted_foreground);
        let field = self.state.read(cx);
        let (focus, disabled, multiline) = (field.focus.clone(), field.disabled, field.multiline);
        let (masked, aria) = (field.masked, self.aria);
        let placeholder = field.placeholder.clone();
        // What is typed into a password field is nobody's business.
        let value = (!field.masked).then(|| SharedString::from(field.text.clone()));
        let state = self.state.clone();
        let mut root = div()
            .id(("field", self.state.entity_id()))
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .track_focus(&focus.tab_index(0).tab_stop(!disabled))
            // What other GPUI text fields use, so that single-key shortcuts can tell someone types.
            .key_context("Input")
            .role(match (multiline, masked) {
                (true, _) => gpui::Role::MultilineTextInput,
                (_, true) => gpui::Role::PasswordInput,
                _ => gpui::Role::TextInput,
            })
            .when_some(self.label, |this, label| this.aria_label(label))
            .when_some(self.description, |this, text| this.aria_description(text))
            .when_some(value, |this, value| this.aria_value(value))
            .when(!placeholder.is_empty(), |this| {
                this.aria_placeholder(placeholder)
            })
            .aria(move |node| {
                if disabled {
                    node.set_disabled();
                }
                if let Some(aria) = aria {
                    aria(node);
                }
            })
            .on_key_down(move |event, _, cx| {
                if state.update(cx, |field, cx| field.key_down(event, cx)) {
                    cx.stop_propagation();
                }
            })
            .child(FieldText {
                state: self.state,
                placeholder_color: color,
                caret_color: self.caret_color,
                selection_color: self.selection_color,
                tracking: self.tracking,
                snug: self.snug || multiline,
                scroll: self.scroll,
            });
        root.style().refine(&self.style);
        root
    }
}

struct FieldText {
    state: Entity<Field>,
    placeholder_color: Hsla,
    caret_color: Option<Hsla>,
    selection_color: Option<Hsla>,
    tracking: f32,
    snug: bool,
    scroll: Option<ScrollHandle>,
}

/// The text and its rows at the width it was last measured with.
type Measured = Rc<std::cell::RefCell<(Look, Rc<Lines>, Rows)>>;

impl gpui::Element for FieldText {
    type RequestLayoutState = FieldMeasure;
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, FieldMeasure) {
        let field = self.state.read(cx);
        let (bullets, one_line);
        let shown = match (field.text.is_empty(), field.masked) {
            (true, _) => field.placeholder.as_ref(),
            (_, true) => {
                bullets = BULLET.repeat(field.text.graphemes(true).count());
                &bullets
            }
            _ if !field.multiline && field.text.contains('\n') => {
                one_line = field.text.replace('\n', " ");
                &one_line
            }
            _ => &field.text,
        };
        let style = window.text_style();
        let look = Look {
            style: gpui::TextStyle {
                color: Hsla::default(),
                ..style.clone()
            },
            rem: window.rem_size(),
            scale: window.scale_factor(),
            tracking: self.tracking,
        };
        let old = field.layout.as_ref().filter(|old| old.look == look);
        let old = old.map(|old| &old.lines);
        let lines = match old {
            Some(old) if old.text() == shown => old.clone(),
            _ => Rc::new(Lines::new(shown, old.map(Rc::as_ref), |part| {
                text(part.to_owned())
                    .tracking(self.tracking)
                    .shape(&style, window)
            })),
        };
        let line_height = lines.metrics().line_height;
        let multiline = field.multiline;
        let rows = lines.wrap(None);
        let measured = Rc::new(std::cell::RefCell::new((look, lines, rows)));
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        if !multiline {
            style.size.height = px(line_height).into();
            return (window.request_layout(style, [], cx), FieldMeasure(measured));
        }
        let id = window.request_measured_layout(style, {
            let measured = measured.clone();
            move |known, available, _, _| {
                let width = known.width.or(match available.width {
                    gpui::AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let (_, lines, rows) = &mut *measured.borrow_mut();
                *rows = lines.wrap(width.map(f32::from));
                let widest = || rows.iter().map(|row| row.width).fold(0., f32::max);
                size(
                    width.unwrap_or_else(|| px(widest())),
                    px(line_height * rows.len() as f32),
                )
            }
        });
        (id, FieldMeasure(measured))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut FieldMeasure,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let (look, lines, rows) = measured.0.borrow().clone();
        let centered = look.style.text_align == TextAlign::Center;
        self.state.update(cx, |field, _| {
            let layout = FieldLayout {
                centered,
                look,
                lines,
                rows,
                bounds,
            };
            // One line scrolls sideways to keep the caret in view.
            if !field.multiline {
                let x = if field.text.is_empty() {
                    px(0.)
                } else {
                    px(layout.x(0, field.shown_offset(field.head)))
                };
                let visible = bounds.size.width;
                let content = px(layout.rows[0].width);
                let mut scroll = field.scroll.x.min(x).max(x - visible);
                scroll = scroll.min((content - visible).max(px(0.))).max(px(0.));
                field.scroll.x = scroll;
            }
            field.layout = Some(layout);
            if let Some(scroll) = &self.scroll {
                field.reveal_caret(scroll, window);
            }
        });
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut FieldMeasure,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let field = self.state.read(cx);
        let (focus, disabled) = (field.focus.clone(), field.disabled);
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.state.clone()),
            cx,
        );
        if !disabled {
            window.set_cursor_style(CursorStyle::IBeam, hitbox);
        }
        self.listen(hitbox, window);

        let focused = focus.is_focused(window) && window.is_window_active();
        let selection_color = (self.selection_color).unwrap_or(alpha(cx.theme().accent, 0.3));
        let now = motion::now(cx);
        let field = self.state.read(cx);
        let Some(layout) = &field.layout else {
            return;
        };
        let empty = field.text.is_empty();
        let origin = bounds.origin - field.scroll;
        let metrics = layout.lines.metrics();
        let height = px(metrics.line_height);
        let mut style = window.text_style();
        let caret_color = self.caret_color.unwrap_or(style.color);
        if empty {
            style.color = self.placeholder_color;
        }
        let baseline = if self.snug {
            metrics.baseline
        } else {
            metrics.input_baseline
        };

        let shown =
            |range: Range<usize>| field.shown_offset(range.start)..field.shown_offset(range.end);
        let selection = shown(field.selection());
        let marked = field.marked.clone().map(shown);
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            // Most of a long text is out of sight.
            let seen = window.content_mask().bounds;
            let first = ((seen.top() - origin.y) / height).max(0.) as usize;
            let last = ((seen.bottom() - origin.y) / height).max(0.).ceil() as usize;
            for (i, row) in layout.rows.iter().enumerate().take(last).skip(first) {
                let top = origin + point(px(0.), height * i as f32);
                // From where to where part of the text is in this row.
                let spans = |part: &Range<usize>| {
                    let inside = !empty && part.start < row.end && part.end > row.start;
                    let part = part.start.max(row.start)..part.end.min(row.end);
                    let extents = inside.then(|| layout.lines.extents(row, part));
                    let extents = extents.into_iter().flatten();
                    extents.map(|(left, right)| (px(layout.indent(i) + left), px(right - left)))
                };
                if focused {
                    for (left, width) in spans(&selection) {
                        let area = Bounds::new(top + point(left, px(0.)), size(width, height));
                        window.paint_quad(fill(area, selection_color));
                    }
                }
                let left = top + point(px(layout.indent(i)), px(baseline));
                without_font_smoothing(|| {
                    for part in layout.lines.segments(row) {
                        let (start, end) = part.span();
                        let at = left + point(px(start), px(0.));
                        if at.x < seen.right() && left.x + px(end) > seen.left() {
                            paint_line(part.shaped, &part.line(), at, &style, window);
                        }
                    }
                });
                for (left, width) in marked.iter().flat_map(spans) {
                    let line = gpui::UnderlineStyle {
                        thickness: px(1.),
                        color: Some(style.color),
                        wavy: false,
                    };
                    let at = top + point(left, px(baseline + 2.));
                    window.paint_underline(at, width, &line);
                }
            }
        });

        let lit = focused && selection.is_empty() && !disabled && CARET_VISIBLE.get();
        let mut blink = None;
        if lit {
            // Lit for half a second at a time, as in Chromium.
            let since = (now - field.moved_at) as f32;
            if since % 1. < 0.5 {
                let (row, x) = if empty {
                    let middle = f32::from(bounds.size.width) / 2.;
                    (0, if layout.centered { middle } else { 0. })
                } else {
                    let row = field.row(layout);
                    (row, layout.x(row, selection.end))
                };
                let tall = caret_height(metrics.font_size);
                let inset = (f32::from(height) - tall) / 2.;
                let caret = Bounds::new(
                    point(
                        // At the end of text that fills the field it stands on its last pixel.
                        (origin.x + px(x)).min(bounds.right() - px(1.)),
                        origin.y + height * row as f32 + px(inset),
                    ),
                    size(px(1.), px(tall)),
                );
                window.paint_quad(fill(caret, caret_color));
            }
            let next = std::time::Duration::from_secs_f32(0.505 - since % 0.5);
            let timer = cx.background_executor().timer(next);
            let state = self.state.downgrade();
            blink = Some(window.spawn(cx, async move |cx| {
                timer.await;
                state.update(cx, |_, cx| cx.notify()).ok();
            }));
        }
        self.state.update(cx, |field, _| field.blink = blink);
    }
}

/// What a field keeps between measuring and painting.
pub struct FieldMeasure(Measured);

impl FieldText {
    fn listen(&self, hitbox: &Hitbox, window: &mut Window) {
        let (state, hitbox) = (self.state.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left || !hitbox.is_hovered(window) {
                return;
            }
            state.update(cx, |field, cx| field.press(event, window, cx));
        });
        let state = self.state.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase.bubble() && state.read(cx).pressed.is_some() {
                state.update(cx, |field, cx| match event.pressed_button {
                    Some(MouseButton::Left) => field.drag(event.position, cx),
                    // It was let go where the window doesn't hear of it.
                    _ => field.pressed = None,
                });
            }
        });
        let state = self.state.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
            if state.read(cx).pressed.is_some() {
                state.update(cx, |field, _| field.pressed = None);
            }
        });
    }
}

#[cfg(test)]
mod tests;
