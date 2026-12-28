//! Code with syntax colors.

mod grammar;
mod regex;

use super::CodeRows;
use crate::{
    prelude::*,
    text::{Span, Text},
};
use grammar::{Grammars, Ink, Part, State};
use std::{collections::VecDeque, ops::Range, rc::Rc};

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
    /// Whether it has its colors, or needs none.
    colored: bool,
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
    /// The time of the last frame, and the steps left for coloring in it.
    frame: f64,
    spare: usize,
}

thread_local! {
    static HIGHLIGHTER: std::cell::RefCell<Highlighter> = std::cell::RefCell::new(Highlighter {
        grammars: Grammars::load(),
        recent: VecDeque::new(),
        frame: f64::NEG_INFINITY,
        spare: 0,
    });
}

/// What coloring may take in one frame: about 5ms, for a hundred lines of code.
const FRAME_BUDGET: usize = 250_000;

/// `code` line by line. Cheap to call on every render: code seen before is remembered, and code
/// that changed is only gone over from the first line that differs.
pub(crate) fn highlight(code: &str, language: Language) -> Rc<Vec<CodeLine>> {
    HIGHLIGHTER.with_borrow_mut(|highlighter| {
        let spare = std::mem::replace(&mut highlighter.spare, usize::MAX);
        let lines = highlighter.highlight(code, language);
        highlighter.spare = spare;
        lines
    })
}

/// The same for the frame at `now`, in which no more is colored than there is time for. Lines past
/// that are plain until the next frames, which `code` that is not [`finished`] has to ask for.
pub(crate) fn highlight_some(code: &str, language: Language, now: f64) -> Rc<Vec<CodeLine>> {
    HIGHLIGHTER.with_borrow_mut(|highlighter| {
        if highlighter.frame != now {
            (highlighter.frame, highlighter.spare) = (now, FRAME_BUDGET);
        }
        highlighter.highlight(code, language)
    })
}

pub(crate) fn finished(lines: &[CodeLine]) -> bool {
    lines.last().is_none_or(|line| line.colored)
}

/// [`highlight_some`] for an element that shows `code` under the current id. It remembers it for as
/// long as it is there, because the highlighter forgets it once many others are.
pub(crate) fn use_highlighted(
    code: &str,
    language: Language,
    window: &mut Window,
    cx: &mut App,
) -> Rc<Vec<CodeLine>> {
    let now = motion::now(cx);
    let known = window.use_keyed_state("highlighted", cx, |_, _| (language, Rc::default()));
    let lines = known.update(cx, |known: &mut (Language, Rc<Vec<CodeLine>>), _| {
        let texts = known.1.iter().map(|line| line.text.as_ref());
        if known.0 != language || !finished(&known.1) || !texts.eq(code.split('\n')) {
            // Lets go of the old lines first, which are then not copied.
            *known = (language, Rc::default());
            known.1 = highlight_some(code, language, now);
        }
        known.1.clone()
    });
    if !finished(&lines) {
        window.request_animation_frame();
    }
    lines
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
            if same == count && length == count && finished(&document.lines) {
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
        let known = lines.len();
        lines.extend(code.split('\n').skip(known).map(|text| CodeLine {
            text: SharedString::from(text.to_owned()),
            parts: Rc::default(),
            after: None,
            columns: columns(text),
            colored: language == Language::Text,
        }));
        let start = lines.partition_point(|line| line.colored);
        let mut state = match lines[..start].last() {
            Some(line) => line.after.clone(),
            None => self.grammars.start(language),
        };
        for line in &mut lines[start..] {
            let Some(state) = state.as_mut().filter(|_| self.spare > 0) else {
                break;
            };
            let text = line.text.strip_suffix('\r').unwrap_or(&line.text);
            line.parts = self.grammars.line(text, state, &mut self.spare).into();
            line.after = Some(state.clone());
            line.colored = true;
            #[cfg(test)]
            tests::COLORED.set(tests::COLORED.get() + 1);
        }
        let lines = Rc::new(lines);
        // Code that waits for its colors must not push out what has some already.
        if lines[0].colored {
            self.recent.push_front(Document {
                language,
                lines: lines.clone(),
            });
            self.recent.truncate(REMEMBERED);
        }
        lines
    }
}

/// How wide browsers draw a tab in beUI, in characters.
const TAB: usize = 4;

/// A line of highlighted code. It inherits its font, size and the color of plain text.
pub(crate) fn code_line(line: &CodeLine, cx: &App) -> Text {
    code_part(line, 0..usize::MAX, cx)
}

/// The bytes of a [`code_line`] in `range`.
pub(crate) fn code_part(line: &CodeLine, range: Range<usize>, cx: &App) -> Text {
    let dark = cx.theme().dark;
    HIGHLIGHTER.with_borrow(|highlighter| {
        let color = |part: &Part| {
            let Ink { light, dark: night } = highlighter.grammars.inks[part.ink];
            if dark { night } else { light }
        };
        rich_text(spans(line, range, color))
    })
}

fn spans(line: &CodeLine, range: Range<usize>, color: impl Fn(&Part) -> Hsla) -> Vec<Span> {
    let mut chars = line.text.chars();
    let (mut column, mut at) = (0, 0);
    let mut take = |count: usize| {
        let mut taken = String::new();
        for c in chars.by_ref().take(count) {
            let width = if c == '\t' { TAB - column % TAB } else { 1 };
            column += width;
            let (c, count) = match c {
                '\t' => (' ', width),
                '\r' => continue,
                c => (c, 1),
            };
            for _ in 0..count {
                if range.contains(&at) {
                    taken.push(c);
                }
                at += c.len_utf8();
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut block = div()
            .id(self.id.clone())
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
            window.with_id(self.id, |window| {
                use_highlighted(code, self.language, window, cx)
            })
        };
        block.child(CodeRows::new("rows", lines).wrap(self.wrap))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    thread_local! {
        /// How many lines were colored so far.
        pub(crate) static COLORED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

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
        let spans = spans(&lines[0], 0..usize::MAX, |_| gpui::black());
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

    #[test]
    fn long_code_gets_its_colors_over_several_frames() {
        let code = "const a = (b: string) => b.length > 3 ? `${b}` : null;\n".repeat(500);
        let mut frame = 0.;
        let mut some = || {
            frame += 1.;
            highlight_some(&code, Language::Tsx, frame)
        };
        let first = some();
        assert_eq!(first.len(), 501);
        assert!(first[0].colored && !finished(&first));
        let mut frames = 1;
        let mut last = first;
        while !finished(&last) {
            last = some();
            frames += 1;
        }
        assert!(frames < 30, "{frames} frames");
        HIGHLIGHTER.with_borrow_mut(|h| h.recent.clear());
        let whole = highlight(&code, Language::Tsx);
        assert!(whole.iter().map(describe).eq(last.iter().map(describe)));
        // What is there already takes no more of a frame.
        assert!(finished(&highlight_some(&code, Language::Tsx, 1000.)));
    }

    /// Those after it have to wait for their colors, and are asked for in every frame as well.
    #[test]
    fn a_long_block_gets_its_colors_among_many_others() {
        let line = |n: usize| format!("const value{n} = call({n}, \"text\");\n");
        let long: String = (0..2000).map(line).collect();
        let others: Vec<_> = (0..60).map(|n| format!("let other = {n};")).collect();
        for frame in 1..200 {
            let lines = highlight_some(&long, Language::Tsx, frame as f64);
            for other in &others {
                highlight_some(other, Language::Tsx, frame as f64);
            }
            if finished(&lines) {
                assert!(frame > 2, "it is not long enough");
                return;
            }
        }
        panic!("it starts over in every frame");
    }
}
