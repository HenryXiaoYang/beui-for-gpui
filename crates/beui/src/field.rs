//! Editable text: what `<input>` and `<textarea>` are to beUI's own components.

use crate::{
    prelude::*,
    text::{Line, Shaped, paint_line},
};
use beui_enhance::without_font_smoothing;
use gpui::{
    Bounds, ClipboardItem, Context, CursorStyle, ElementInputHandler, Entity, EntityInputHandler,
    EventEmitter, FocusHandle, Focusable, GlobalElementId, Hitbox, HitboxBehavior,
    InspectorElementId, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Point, Style, Subscription, TextAlign, UTF16Selection, fill, relative,
};
use std::{cell::Cell, ops::Range, panic::Location, rc::Rc};
use unicode_segmentation::UnicodeSegmentation as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldEvent {
    /// The user changed the text.
    Change,
    /// Enter was pressed in a field of one line.
    Submit,
    Focus,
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
    /// Text an input method is still composing.
    marked: Option<Range<usize>>,
    placeholder: SharedString,
    multiline: bool,
    masked: bool,
    disabled: bool,
    max_length: Option<usize>,
    accepts: Option<fn(char) -> bool>,
    undo: Vec<(String, usize, usize)>,
    redo: Vec<(String, usize, usize)>,
    /// Whether the last edit typed one character, which the next one may join as one undo step.
    typing: bool,
    selecting: bool,
    layout: Option<FieldLayout>,
    scroll: Point<Pixels>,
    /// The caret stays lit while it moves and blinks from then on.
    moved_at: f64,
    _subscriptions: [Subscription; 2],
}

struct FieldLayout {
    /// Whether lines stand in the middle, as under `text-center`.
    centered: bool,
    shaped: Shaped,
    lines: Vec<Line>,
    bounds: Bounds<Pixels>,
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
            marked: None,
            placeholder: SharedString::default(),
            multiline: false,
            masked: false,
            disabled: false,
            max_length: None,
            accepts: None,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: false,
            selecting: false,
            layout: None,
            scroll: Point::default(),
            moved_at: 0.,
            _subscriptions: subscriptions,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self.anchor = self.text.len();
        self.head = self.text.len();
        self
    }

    /// Wraps and takes line breaks, like a `<textarea>`. Its height follows its content.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }

    /// Shows bullets, like a password input.
    pub fn masked(mut self) -> Self {
        self.masked = true;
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

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text without a [`FieldEvent::Change`], and puts the caret at its end.
    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        let text = text.into();
        if text == self.text {
            return;
        }
        self.text = text;
        self.anchor = self.text.len();
        self.head = self.anchor;
        self.marked = None;
        self.undo.clear();
        self.redo.clear();
        cx.notify();
    }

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

    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        if self.masked != masked {
            self.masked = masked;
            cx.notify();
        }
    }

    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            cx.notify();
        }
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Selected byte range of the text.
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.anchor = 0;
        self.move_head(self.text.len(), true, cx);
    }

    /// Puts the caret at byte `at`, which is moved back to a character's start.
    pub fn move_to(&mut self, at: usize, cx: &mut Context<Self>) {
        self.move_head(self.text.floor_char_boundary(at), false, cx);
    }

    /// Replaces the selection, as typing does.
    pub fn insert(&mut self, text: &str, cx: &mut Context<Self>) {
        self.replace(self.selection(), text, cx);
    }

    fn move_head(&mut self, to: usize, select: bool, cx: &mut Context<Self>) {
        self.head = to.min(self.text.len());
        if !select {
            self.anchor = self.head;
        }
        self.typing = false;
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

    fn replace(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let new = self.cleaned(text, &range);
        if new.is_empty() && (range.is_empty() || !text.is_empty()) {
            return;
        }
        let typed =
            range.is_empty() && new.chars().count() == 1 && !new.contains(char::is_whitespace);
        if !(typed && self.typing) {
            self.undo.push((self.text.clone(), self.anchor, self.head));
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.text.replace_range(range.clone(), &new);
        self.marked = None;
        self.move_head(range.start + new.len(), false, cx);
        self.typing = typed;
        cx.emit(FieldEvent::Change);
    }

    fn time_travel(&mut self, back: bool, cx: &mut Context<Self>) {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        let Some((text, anchor, head)) = from.pop() else {
            return;
        };
        to.push((
            std::mem::replace(&mut self.text, text),
            self.anchor,
            self.head,
        ));
        (self.anchor, self.head) = (anchor, head);
        self.typing = false;
        cx.emit(FieldEvent::Change);
        cx.notify();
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
        self.text[at..]
            .split_word_bound_indices()
            .find(|(_, word)| !word.trim().is_empty())
            .map_or(self.text.len(), |(i, word)| at + i + word.len())
    }

    /// The line `at` is on, and its first and last offsets.
    fn line_of(&self, at: usize) -> (usize, usize, usize) {
        let Some(layout) = &self.layout else {
            return (0, 0, self.text.len());
        };
        let index = layout.line_at(self.shown_offset(at));
        let line = layout.lines[index];
        let start = layout.offset(line.start);
        let mut end = layout.offset(line.end);
        // The space or line break a line wraps at belongs to it, but the caret stops before it.
        if index + 1 < layout.lines.len() && end > start {
            end = layout.shaped.clusters[line.end - 1].start;
        }
        (index, self.real_offset(start), self.real_offset(end))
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
        let (index, ..) = self.line_of(self.head);
        let target = self.layout.as_ref().and_then(|layout| {
            let next = if down {
                index + 1
            } else {
                index.checked_sub(1)?
            };
            layout.lines.get(next)?;
            let x = layout.x(index, self.shown_offset(self.head));
            Some(self.real_offset(layout.index_at(next, x)))
        });
        let end = if down { self.text.len() } else { 0 };
        self.move_head(target.unwrap_or(end), select, cx);
    }

    /// What a press of the left button does: the caret goes to the pointer, two clicks take the word
    /// and three take everything. The text listens by itself. This is for a box around it whose
    /// padding belongs to the field too.
    pub fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        window.focus(&self.focus, cx);
        let at = self.index_at(event.position);
        match event.click_count {
            1 => {
                self.move_head(at, event.modifiers.shift, cx);
                self.selecting = true;
            }
            2 => {
                let words = self.text.split_word_bound_indices();
                let word = words.map(|(i, word)| i..i + word.len());
                let word = word
                    .clone()
                    .find(|word| word.contains(&at))
                    .or_else(|| word.clone().next_back());
                if let Some(word) = word {
                    self.anchor = word.start;
                    self.move_head(word.end, true, cx);
                }
            }
            _ => self.select_all(cx),
        }
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        let Some(layout) = &self.layout else {
            return 0;
        };
        let local = position - layout.bounds.origin + self.scroll;
        let line = (f32::from(local.y) / layout.shaped.line_height).max(0.) as usize;
        let line = line.min(layout.lines.len() - 1);
        self.real_offset(layout.index_at(line, f32::from(local.x)))
    }

    fn copy(&self, cx: &mut App) {
        let range = self.selection();
        if !range.is_empty() && !self.masked {
            cx.write_to_clipboard(ClipboardItem::new_string(self.text[range].to_string()));
        }
    }

    /// Whether the key meant something here.
    fn key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let keys = event.keystroke.modifiers;
        let (word, jump) = if cfg!(target_os = "macos") {
            (keys.alt, keys.platform)
        } else {
            (keys.control, false)
        };
        let command = if cfg!(target_os = "macos") {
            keys.platform
        } else {
            keys.control
        };
        let select = keys.shift;
        let selection = self.selection();
        match event.keystroke.key.as_str() {
            "left" | "right" if !select && !selection.is_empty() && !word && !jump => {
                let left = event.keystroke.key == "left";
                self.move_head(
                    if left { selection.start } else { selection.end },
                    false,
                    cx,
                );
            }
            "left" => {
                let to = match (jump, word) {
                    (true, _) => self.line_of(self.head).1,
                    (_, true) => self.word_before(self.head),
                    _ => self.before(self.head),
                };
                self.move_head(to, select, cx);
            }
            "right" => {
                let to = match (jump, word) {
                    (true, _) => self.line_of(self.head).2,
                    (_, true) => self.word_after(self.head),
                    _ => self.after(self.head),
                };
                self.move_head(to, select, cx);
            }
            "up" | "down" if jump || (cfg!(target_os = "macos") && !self.multiline) => {
                let end = if event.keystroke.key == "up" {
                    0
                } else {
                    self.text.len()
                };
                self.move_head(end, select, cx);
            }
            "up" if self.multiline => self.vertical(false, select, cx),
            "down" if self.multiline => self.vertical(true, select, cx),
            "home" => self.move_head(self.line_of(self.head).1, select, cx),
            "end" => self.move_head(self.line_of(self.head).2, select, cx),
            "backspace" => {
                let start = match (selection.is_empty(), jump, word) {
                    (false, ..) => selection.start,
                    (_, true, _) => self.line_of(self.head).1,
                    (_, _, true) => self.word_before(self.head),
                    _ => self.before(self.head),
                };
                self.replace(start..selection.end, "", cx);
            }
            "delete" => {
                let end = match (selection.is_empty(), word) {
                    (false, _) => selection.end,
                    (_, true) => self.word_after(self.head),
                    _ => self.after(self.head),
                };
                self.replace(selection.start..end, "", cx);
            }
            "enter" if self.multiline && !keys.platform && !keys.control => self.insert("\n", cx),
            "enter" if !self.multiline => cx.emit(FieldEvent::Submit),
            "a" if command => self.select_all(cx),
            "c" if command => self.copy(cx),
            "x" if command => {
                self.copy(cx);
                if !self.masked {
                    self.replace(selection, "", cx);
                }
            }
            "v" if command => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.insert(&text, cx);
                }
            }
            "z" if command => self.time_travel(!keys.shift, cx),
            "y" if keys.control => self.time_travel(false, cx),
            _ => return false,
        }
        true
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

const BULLET: &str = "•";

impl FieldLayout {
    /// The offset in the shown text where cluster `index` starts.
    fn offset(&self, index: usize) -> usize {
        let clusters = &self.shaped.clusters;
        clusters
            .get(index)
            .map(|cluster| cluster.start)
            .or_else(|| clusters.last().map(|cluster| cluster.end))
            .unwrap_or(0)
    }

    fn line_at(&self, at: usize) -> usize {
        self.lines
            .iter()
            .rposition(|line| self.offset(line.start) <= at)
            .unwrap_or(0)
    }

    /// The caret's position in line `index` before offset `at`.
    /// How far line `index` is from the left.
    fn indent(&self, index: usize) -> f32 {
        if self.centered {
            (f32::from(self.bounds.size.width) - self.lines[index].width).max(0.) / 2.
        } else {
            0.
        }
    }

    /// Where the character at `at` starts.
    fn x(&self, index: usize, at: usize) -> f32 {
        self.indent(index) + self.advance(index, at)
    }

    fn advance(&self, index: usize, at: usize) -> f32 {
        let line = self.lines[index];
        let clusters = &self.shaped.clusters[line.start..line.end];
        let Some(first) = clusters.first() else {
            return 0.;
        };
        let x = match clusters.iter().find(|cluster| cluster.start >= at) {
            Some(cluster) => cluster.x,
            None => clusters[clusters.len() - 1].right,
        };
        x - first.x
    }

    /// The offset nearest to `x` in line `index`.
    fn index_at(&self, index: usize, x: f32) -> usize {
        let line = self.lines[index];
        let x = x - self.indent(index);
        let clusters = &self.shaped.clusters[line.start..line.end];
        let left = clusters.first().map_or(0., |first| first.x);
        let wrapped = index + 1 < self.lines.len();
        for (i, cluster) in clusters.iter().enumerate() {
            let last_of_wrapped = wrapped && i + 1 == clusters.len();
            if last_of_wrapped || x < (cluster.x + cluster.right) / 2. - left {
                return cluster.start;
            }
        }
        self.offset(line.end)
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
        self.replace(range.clone(), text, cx);
        let end = self.head;
        self.marked = (end > range.start).then_some(range.start..end);
        if let (Some(selected), Some(marked)) = (selected, self.marked.clone()) {
            let start = self.to_utf16(0..marked.start).end;
            let selected = self.range_from_utf16(start + selected.start..start + selected.end);
            (self.anchor, self.head) = (selected.start, selected.end);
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
        let at = self.shown_offset(self.byte_at_utf16(range.start));
        let line = layout.line_at(at);
        let height = px(layout.shaped.line_height);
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
        let at = self.index_at(point);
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
        tracking: 0.,
        snug: false,
        label: None,
        description: None,
        style: StyleRefinement::default(),
    }
}

#[derive(IntoElement)]
pub struct FieldElement {
    state: Entity<Field>,
    placeholder_color: Option<Hsla>,
    tracking: f32,
    snug: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    style: StyleRefinement,
}

impl FieldElement {
    /// The muted foreground by default.
    pub fn placeholder_color(mut self, color: impl Into<Hsla>) -> Self {
        self.placeholder_color = Some(color.into());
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

    /// For an `<input>` that is as high as its line, not counting padding. Chromium puts the text
    /// half a pixel higher there than in a taller one, such as with Tailwind's `h-9`.
    pub fn snug(mut self) -> Self {
        self.snug = true;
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
            .role(if multiline {
                gpui::Role::MultilineTextInput
            } else {
                gpui::Role::TextInput
            })
            .when_some(self.label, |this, label| this.aria_label(label))
            .when_some(self.description, |this, text| this.aria_description(text))
            .when_some(value, |this, value| this.aria_value(value))
            .when(!placeholder.is_empty(), |this| {
                this.aria_placeholder(placeholder)
            })
            .on_key_down(move |event, _, cx| {
                if state.update(cx, |field, cx| field.key_down(event, cx)) {
                    cx.stop_propagation();
                }
            })
            .child(FieldText {
                state: self.state,
                placeholder_color: color,
                tracking: self.tracking,
                snug: self.snug || multiline,
            });
        root.style().refine(&self.style);
        root
    }
}

struct FieldText {
    state: Entity<Field>,
    placeholder_color: Hsla,
    tracking: f32,
    snug: bool,
}

type Measured = Rc<std::cell::RefCell<Option<(Shaped, Vec<Line>)>>>;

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
        let empty = field.text.is_empty();
        let shown = match (empty, field.masked) {
            (true, _) => field.placeholder.clone(),
            (_, true) => BULLET.repeat(field.text.graphemes(true).count()).into(),
            _ => field.text.clone().into(),
        };
        let trailing_break = !empty && field.text.ends_with('\n');
        let multiline = field.multiline;
        // Only lines that wrap are broken, so this is for the multi-line kind.
        let shaped = text(shown)
            .tracking(self.tracking)
            .break_words()
            .shape(&window.text_style(), window);
        let line_height = shaped.line_height;
        let measured: Measured = Rc::new(std::cell::RefCell::new(None));
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let wrap = move |shaped: &Shaped, width: Option<f32>| {
            let mut lines = shaped.wrap(width, None);
            if trailing_break {
                let end = shaped.clusters.len();
                lines.push(Line {
                    start: end,
                    end,
                    width: 0.,
                    ellipsis: false,
                });
            }
            lines
        };
        if !multiline {
            style.size.height = px(line_height).into();
            let lines = wrap(&shaped, None);
            *measured.borrow_mut() = Some((shaped, lines));
            return (window.request_layout(style, [], cx), FieldMeasure(measured));
        }
        *measured.borrow_mut() = Some((shaped, Vec::new()));
        let id = window.request_measured_layout(style, {
            let measured = measured.clone();
            move |known, available, _, _| {
                let width = known.width.or(match available.width {
                    gpui::AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let mut measured = measured.borrow_mut();
                let Some((shaped, lines)) = measured.as_mut() else {
                    return Default::default();
                };
                *lines = wrap(shaped, width.map(f32::from));
                let widest = lines.iter().map(|line| line.width).fold(0., f32::max);
                size(
                    width.unwrap_or(px(widest)),
                    px(line_height * lines.len() as f32),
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
        let Some((shaped, lines)) = measured.0.take() else {
            return hitbox;
        };
        let centered = window.text_style().text_align == TextAlign::Center;
        self.state.update(cx, |field, _| {
            let layout = FieldLayout {
                centered,
                shaped,
                lines,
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
                let content = px(layout.lines[0].width);
                let mut scroll = field.scroll.x.min(x).max(x - visible);
                scroll = scroll.min((content - visible).max(px(0.))).max(px(0.));
                field.scroll.x = scroll;
            }
            field.layout = Some(layout);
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
        let selection_color = alpha(cx.theme().accent, 0.3);
        let now = motion::now(cx);
        let field = self.state.read(cx);
        let Some(layout) = &field.layout else {
            return;
        };
        let empty = field.text.is_empty();
        let origin = bounds.origin - field.scroll;
        let height = px(layout.shaped.line_height);
        let mut style = window.text_style();
        let caret_color = style.color;
        if empty {
            style.color = self.placeholder_color;
        }

        let selection = field.selection();
        let (from, to) = (
            field.shown_offset(selection.start),
            field.shown_offset(selection.end),
        );
        window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
            for (i, line) in layout.lines.iter().enumerate() {
                let top = origin + point(px(0.), height * i as f32);
                let (start, end) = (layout.offset(line.start), layout.offset(line.end));
                if focused && !empty && from < end && to > start {
                    let left = layout.x(i, from.max(start));
                    let right = layout.x(i, to.min(end));
                    let area = Bounds::new(
                        top + point(px(left), px(0.)),
                        size(px(right - left), height),
                    );
                    window.paint_quad(fill(area, selection_color));
                }
                let baseline = if self.snug {
                    layout.shaped.baseline
                } else {
                    layout.shaped.input_baseline
                };
                let baseline = top + point(px(layout.indent(i)), px(baseline));
                without_font_smoothing(|| {
                    paint_line(&layout.shaped, line, baseline, &style, window)
                });
            }
        });

        if !focused || !selection.is_empty() || field.disabled || !CARET_VISIBLE.get() {
            return;
        }
        // Lit for half a second at a time, as in Chromium.
        let since = (now - field.moved_at) as f32;
        if since % 1. < 0.5 {
            let at = field.shown_offset(field.head);
            let (line, x) = if empty {
                let middle = f32::from(bounds.size.width) / 2.;
                (0, if layout.centered { middle } else { 0. })
            } else {
                let line = layout.line_at(at);
                (line, layout.x(line, at))
            };
            let tall = f32::from(layout.shaped.font_size) * 1.21;
            let inset = (f32::from(height) - tall) / 2.;
            let caret = Bounds::new(
                point(
                    // At the end of text that fills the field it stands on its last pixel.
                    (origin.x + px(x)).min(bounds.right() - px(1.)),
                    origin.y + height * line as f32 + px(inset),
                ),
                size(px(1.), px(tall)),
            );
            window.paint_quad(fill(caret, caret_color));
        }
        let next = 0.5 - since % 0.5;
        let state = self.state.downgrade();
        let timer = cx
            .background_executor()
            .timer(std::time::Duration::from_secs_f32(next + 0.005));
        window
            .spawn(cx, async move |cx| {
                timer.await;
                state.update(cx, |_, cx| cx.notify()).ok();
            })
            .detach();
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
            if phase.bubble() && state.read(cx).selecting {
                state.update(cx, |field, cx| {
                    let at = field.index_at(event.position);
                    field.move_head(at, true, cx);
                });
            }
        });
        let state = self.state.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
            if state.read(cx).selecting {
                state.update(cx, |field, _| field.selecting = false);
            }
        });
    }
}
