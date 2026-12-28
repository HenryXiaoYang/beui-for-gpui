//! Code with syntax colors.

mod grammar;
mod regex;

use super::CodeRows;
use crate::{
    prelude::*,
    text::{Span, Text},
};
use grammar::{Grammars, Ink, Part, State};
use std::{collections::VecDeque, rc::Rc};

/// What a piece of code is written in, for its colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeLanguage {
    /// Shell commands.
    #[default]
    Bash,
    /// A patch, whose added and removed lines have their own colors.
    Diff,
    /// JSON.
    Json,
    /// No colors.
    Text,
    /// TypeScript with JSX, also for plain JavaScript.
    Tsx,
    /// TypeScript.
    Typescript,
}

use CodeLanguage as Language;

/// One line and the colors of its parts.
#[derive(Clone)]
pub(crate) struct CodeLine {
    text: SharedString,
    parts: Rc<[Part]>,
    /// `None` in plain text.
    after: Option<State>,
    columns: usize,
}

impl CodeLine {
    pub(crate) fn text(&self) -> &SharedString {
        &self.text
    }

    /// How many columns it takes, with room for characters of double width.
    pub(crate) fn columns(&self) -> usize {
        self.columns
    }
}

fn columns(text: &str) -> usize {
    let columns = |c: char| match c {
        '\t' => TAB,
        c if c.is_ascii() => 1,
        _ => 2,
    };
    text.chars().map(columns).sum()
}

struct Document {
    language: Language,
    lines: Rc<Vec<CodeLine>>,
}

/// As many versions of code as beUI remembers.
const REMEMBERED: usize = 50;

struct Highlighter {
    grammars: Grammars,
    /// The most recently used first.
    recent: VecDeque<Document>,
}

thread_local! {
    static HIGHLIGHTER: std::cell::RefCell<Highlighter> = std::cell::RefCell::new(Highlighter {
        grammars: Grammars::load(),
        recent: VecDeque::new(),
    });
}

/// `code` line by line. Cheap to call on every render: code seen before is remembered, and code
/// that changed is only gone over from the first line that differs.
pub(crate) fn highlight(code: &str, language: Language) -> Rc<Vec<CodeLine>> {
    HIGHLIGHTER.with_borrow_mut(|highlighter| highlighter.highlight(code, language))
}

impl Highlighter {
    fn highlight(&mut self, code: &str, language: Language) -> Rc<Vec<CodeLine>> {
        let same = |document: &Document| {
            let known = document.lines.iter().map(|line| line.text.as_ref());
            let same = known.zip(code.split('\n')).take_while(|(a, b)| a == b);
            same.count()
        };
        let count = code.split('\n').count();
        let best = self
            .recent
            .iter()
            .enumerate()
            .filter(|(_, document)| document.language == language)
            .map(|(i, document)| (same(document), i))
            .max_by_key(|&(same, i)| (same, std::cmp::Reverse(i)));
        let mut lines = Vec::new();
        if let Some((same, i)) = best
            && let Some(document) = self.recent.get(i)
        {
            let length = document.lines.len();
            if same == count && length == count {
                let lines = document.lines.clone();
                if i > 0
                    && let Some(document) = self.recent.remove(i)
                {
                    self.recent.push_front(document);
                }
                return lines;
            }
            // Code that is still being written replaces its last version.
            let grown = |last: &CodeLine| {
                let now = code.split('\n').nth(same);
                now.is_some_and(|now| now.starts_with(last.text.as_ref()))
            };
            let rest = &document.lines[same..];
            if rest.is_empty() || (rest.len() == 1 && grown(&rest[0])) {
                if let Some(document) = self.recent.remove(i) {
                    lines = Rc::unwrap_or_clone(document.lines);
                    lines.truncate(same);
                }
            } else {
                lines = document.lines[..same].to_vec();
            }
        }
        let mut state = match lines.last() {
            Some(line) => line.after.clone(),
            None => self.grammars.start(language),
        };
        for text in code.split('\n').skip(lines.len()) {
            let parts = match &mut state {
                Some(state) => self
                    .grammars
                    .line(text.strip_suffix('\r').unwrap_or(text), state),
                None => Vec::new(),
            };
            lines.push(CodeLine {
                text: SharedString::from(text.to_owned()),
                parts: parts.into(),
                after: state.clone(),
                columns: columns(text),
            });
        }
        let lines = Rc::new(lines);
        self.recent.push_front(Document {
            language,
            lines: lines.clone(),
        });
        self.recent.truncate(REMEMBERED);
        lines
    }
}

/// How wide browsers draw a tab in beUI, in characters.
const TAB: usize = 4;

/// A line of highlighted code. It inherits its font, size and the color of plain text.
pub(crate) fn code_line(line: &CodeLine, cx: &App) -> Text {
    let dark = cx.theme().dark;
    HIGHLIGHTER.with_borrow(|highlighter| {
        let color = |part: &Part| {
            let Ink { light, dark: night } = highlighter.grammars.inks[part.ink];
            if dark { night } else { light }
        };
        rich_text(spans(line, color))
    })
}

fn spans(line: &CodeLine, color: impl Fn(&Part) -> Hsla) -> Vec<Span> {
    let mut chars = line.text.chars();
    let mut column = 0;
    let mut take = |count: usize| {
        let mut taken = String::new();
        for c in chars.by_ref().take(count) {
            let width = if c == '\t' { TAB - column % TAB } else { 1 };
            column += width;
            if c == '\t' {
                taken.extend(std::iter::repeat_n(' ', width));
            } else if c != '\r' {
                taken.push(c);
            }
        }
        taken
    };
    let mut start = 0;
    let mut spans = Vec::new();
    for part in line.parts.iter() {
        spans.push(span(take(part.end - start)).color(color(part)));
        start = part.end;
    }
    spans.push(span(take(usize::MAX)));
    spans
}

/// A block of highlighted code, of which only what is in view is laid out. It scrolls sideways unless it [`wrap`](Self::wrap)s.
#[derive(IntoElement)]
pub(crate) struct AgentCode {
    id: ElementId,
    code: SharedString,
    language: Language,
    wrap: bool,
    style: StyleRefinement,
}

impl AgentCode {
    pub(crate) fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            language: Language::default(),
            wrap: false,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn language(mut self, language: Language) -> Self {
        self.language = language;
        self
    }

    /// `whitespace-pre-wrap break-words`.
    pub(crate) fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    pub(crate) fn nowrap(mut self) -> Self {
        self.wrap = false;
        self
    }
}

impl Styled for AgentCode {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AgentCode {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut block = div()
            .id(self.id)
            .mono()
            .type_px(12., 20.)
            .text_color(alpha(cx.theme().foreground, 0.85))
            .when(!self.wrap, |this| this.overflow_x_scroll());
        block.style().refine(&self.style);
        // Browsers draw no line after the last break.
        let code = self.code.strip_suffix('\n').unwrap_or(&self.code);
        let lines = if self.code.is_empty() {
            Rc::default()
        } else {
            highlight(code, self.language)
        };
        block.child(CodeRows::new("rows", lines).wrap(self.wrap))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn describe(line: &CodeLine) -> String {
        let parts = line.parts.iter();
        let parts: Vec<_> = parts.map(|p| format!("{} {}", p.end, p.ink)).collect();
        parts.join(",")
    }

    /// Compares with what Shiki makes of the same code. See samples.mjs.
    fn check(samples: &str) {
        let mut lines = samples.split('\n');
        while let Some(header) = lines.next().filter(|line| !line.is_empty()) {
            let mut words = header.split(' ').skip(1);
            let language = match words.next().unwrap() {
                "bash" => Language::Bash,
                "diff" => Language::Diff,
                "json" => Language::Json,
                "tsx" => Language::Tsx,
                _ => Language::Typescript,
            };
            let count: usize = words.next().unwrap().parse().unwrap();
            let (code, expected): (Vec<_>, Vec<_>) = (0..count)
                .map(|_| (lines.next().unwrap(), lines.next().unwrap()))
                .unzip();
            let found = highlight(&code.join("\n"), language);
            assert_eq!(found.len(), count);
            for ((line, code), expected) in found.iter().zip(code).zip(expected) {
                assert_eq!(describe(line), expected, "{language:?}: {code}");
            }
        }
    }

    #[test]
    fn colors_match_shiki() {
        check(include_str!("code/samples.txt"));
        if let Ok(path) = std::env::var("BEUI_SAMPLES") {
            check(&std::fs::read_to_string(path).unwrap());
        }
    }

    #[test]
    fn streamed_code_ends_up_the_same_and_is_remembered_once() {
        let code = "const a = `x\n${b}`; // é\nif (a) {\n\n  return 'c';\n}";
        for (end, _) in code.char_indices() {
            highlight(&code[..end], Language::Tsx);
        }
        let streamed = highlight(code, Language::Tsx);
        let versions = HIGHLIGHTER.with_borrow_mut(|h| {
            let versions = h.recent.len();
            h.recent.clear();
            versions
        });
        assert!(versions <= 2, "{versions} versions");
        let whole = highlight(code, Language::Tsx);
        for (a, b) in streamed.iter().zip(whole.iter()) {
            assert_eq!(describe(a), describe(b));
        }
        assert!(Rc::ptr_eq(&whole, &highlight(code, Language::Tsx)));
    }

    #[test]
    fn tabs_reach_the_next_stop() {
        let lines = highlight("\ta\tb\r", Language::Text);
        let spans = spans(&lines[0], |_| gpui::black());
        assert_eq!(spans, [span("    a   b")]);
    }

    #[test]
    fn code_after_a_thousand_spaces_has_its_colors() {
        let code = "const a = 1;";
        let line = format!("{}{code}", " ".repeat(1000));
        let inks = |line: &CodeLine| line.parts.iter().map(|part| part.ink).collect::<Vec<_>>();
        let indented = highlight(&line, Language::Typescript);
        let plain = highlight(code, Language::Typescript);
        assert!(inks(&plain[0]).len() > 3);
        assert!(inks(&indented[0]).ends_with(&inks(&plain[0])));
    }
}
