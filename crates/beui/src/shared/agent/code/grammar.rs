//! Colors code with the TextMate grammars and themes that beUI loads into Shiki, following
//! vscode-textmate rule for rule.

use super::{
    CodeLanguage as Language,
    regex::{Groups, LINE_BUDGET, Regex, Text},
};
use gpui::{Hsla, rgb};
use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
};

/// A color of the code, in light and in dark mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    pub light: Hsla,
    pub dark: Hsla,
}

/// `end` is a character index into the line; a part starts where the one before it ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub end: usize,
    pub ink: usize,
}

type RuleId = usize;

/// A color, for scopes inside all of these others, innermost first.
struct Style {
    ink: usize,
    parents: Vec<&'static str>,
}

struct Scope {
    name: &'static str,
    styles: Vec<Style>,
}

struct Capture {
    group: usize,
    scopes: Vec<usize>,
    /// The rule that goes over what was captured once more.
    inner: Option<RuleId>,
}

enum Rule {
    Include {
        patterns: Vec<RuleId>,
    },
    Match {
        scopes: Vec<usize>,
        regex: usize,
        captures: Vec<Capture>,
    },
    Block {
        scopes: Vec<usize>,
        content_scopes: Vec<usize>,
        begin: usize,
        begin_captures: Vec<Capture>,
        end: usize,
        end_captures: Vec<Capture>,
        end_last: bool,
        patterns: Vec<RuleId>,
    },
}

struct Pattern {
    source: &'static str,
    /// Compiled when it is first tried. `None` if it can't be, which the tests rule out.
    regex: OnceCell<Option<Regex>>,
}

impl Pattern {
    fn get(&self) -> Option<&Regex> {
        self.regex.get_or_init(|| Regex::new(self.source)).as_ref()
    }

    /// Whether the end of a block repeats what its start matched, as in a here document.
    fn refers_back(&self) -> bool {
        let bytes = self.source.as_bytes();
        bytes
            .windows(2)
            .any(|pair| pair[0] == b'\\' && pair[1].is_ascii_digit())
    }
}

pub struct Grammars {
    pub inks: Vec<Ink>,
    scopes: Vec<Scope>,
    patterns: Vec<Pattern>,
    rules: Vec<Rule>,
    /// The rules each rule tries, with their patterns, once its includes are followed.
    tried: Vec<OnceCell<Vec<(RuleId, usize)>>>,
    roots: Vec<(&'static str, RuleId)>,
}

/// The scopes around some code and the color they give it.
#[derive(Clone)]
struct Path(Option<Rc<PathNode>>);

struct PathNode {
    scope: usize,
    ink: usize,
    parent: Path,
}

impl Path {
    fn ink(&self) -> usize {
        self.0.as_ref().map_or(0, |node| node.ink)
    }
}

struct Frame {
    rule: RuleId,
    /// Where on the current line it was entered and `\G` was before that; from an earlier line,
    /// `None`.
    entered: Option<usize>,
    anchor: Option<usize>,
    took_line_end: bool,
    end: Option<Rc<Regex>>,
    path: Path,
    content_path: Path,
}

/// What a line leaves open for the next one.
#[derive(Clone)]
pub struct State {
    frames: Vec<Rc<Frame>>,
    first_line: bool,
}

struct Found {
    /// `None` for the end of the current block.
    rule: Option<RuleId>,
    groups: Groups,
}

impl Found {
    fn whole(&self) -> (usize, usize) {
        self.groups[0].unwrap_or_default()
    }
}

#[derive(Default)]
struct Parts(Vec<Part>);

impl Parts {
    fn add(&mut self, path: &Path, end: usize) {
        let ink = path.ink();
        match self.0.last_mut() {
            Some(last) if last.end >= end => {}
            Some(last) if last.ink == ink => last.end = end,
            None if end == 0 => {}
            _ => self.0.push(Part { end, ink }),
        }
    }
}

impl Grammars {
    pub fn load() -> Self {
        let numbers = |list: &'static str| -> Vec<usize> {
            list.split(' ').filter_map(|n| n.parse().ok()).collect()
        };
        let captures = |list: &'static str| -> Vec<Capture> {
            list.split(',')
                .filter_map(|capture| {
                    let mut fields = capture.split(':');
                    Some(Capture {
                        group: fields.next()?.parse().ok()?,
                        scopes: numbers(fields.next()?),
                        inner: fields.next()?.parse().ok(),
                    })
                })
                .collect()
        };
        let color = |hex: &str| -> Hsla {
            rgb(u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or_default()).into()
        };
        let mut all = Self {
            inks: Vec::new(),
            scopes: Vec::new(),
            patterns: Vec::new(),
            rules: Vec::new(),
            tried: Vec::new(),
            roots: Vec::new(),
        };
        for line in include_str!("grammars.txt").lines() {
            let mut fields = line.split('\t');
            let kind = fields.next().unwrap_or_default();
            let mut field = || fields.next().unwrap_or_default();
            let number = |field: &str| field.parse().unwrap_or_default();
            match kind {
                "c" => all.inks.push(Ink {
                    light: color(field()),
                    dark: color(field()),
                }),
                "s" => all.scopes.push(Scope {
                    name: field(),
                    styles: field()
                        .split(',')
                        .filter_map(|style| {
                            let mut words = style.split(' ');
                            Some(Style {
                                ink: words.next()?.parse().ok()?,
                                parents: words.collect(),
                            })
                        })
                        .collect(),
                }),
                "r" => all.patterns.push(Pattern {
                    source: field(),
                    regex: OnceCell::new(),
                }),
                "i" => all.rules.push(Rule::Include {
                    patterns: numbers(field()),
                }),
                "m" => all.rules.push(Rule::Match {
                    scopes: numbers(field()),
                    regex: number(field()),
                    captures: captures(field()),
                }),
                "b" | "l" => all.rules.push(Rule::Block {
                    scopes: numbers(field()),
                    content_scopes: numbers(field()),
                    begin: number(field()),
                    begin_captures: captures(field()),
                    end: number(field()),
                    end_captures: captures(field()),
                    end_last: kind == "l",
                    patterns: numbers(field()),
                }),
                "g" => all.roots.push((field(), number(field()))),
                _ => {}
            }
        }
        all.tried = all.rules.iter().map(|_| OnceCell::new()).collect();
        all
    }

    /// The state before the first line, or `None` for plain text.
    pub fn start(&self, language: Language) -> Option<State> {
        let name = match language {
            Language::Bash => "shellscript",
            Language::Diff => "diff",
            Language::Json => "json",
            Language::Text => return None,
            Language::Tsx => "tsx",
            Language::Typescript => "typescript",
        };
        let (_, rule) = self.roots.iter().find(|(root, _)| *root == name)?;
        let frame = Frame {
            rule: *rule,
            entered: None,
            anchor: None,
            took_line_end: false,
            end: None,
            path: Path(None),
            content_path: Path(None),
        };
        Some(State {
            frames: vec![Rc::new(frame)],
            first_line: true,
        })
    }

    /// Colors one line, given without its line break, and moves `state` past it. Takes the steps
    /// that needs from `spare`.
    pub fn line(&self, line: &str, state: &mut State, spare: &mut usize) -> Vec<Part> {
        // Shiki doesn't show empty lines to the grammar.
        if line.is_empty() {
            return Vec::new();
        }
        let mut chars: Vec<char> = line.chars().collect();
        chars.push('\n');
        // Positions of the line before mean nothing here.
        for frame in &mut state.frames {
            if frame.entered.is_some() || frame.anchor.is_some() {
                *frame = Rc::new(Frame {
                    entered: None,
                    anchor: None,
                    end: frame.end.clone(),
                    path: frame.path.clone(),
                    content_path: frame.content_path.clone(),
                    ..**frame
                });
            }
        }
        let anchor = state
            .frames
            .last()
            .is_some_and(|frame| frame.took_line_end)
            .then_some(0);
        let text = Text {
            chars: &chars,
            first_line: std::mem::take(&mut state.first_line),
            anchor,
            budget: &Cell::new(LINE_BUDGET),
        };
        let mut parts = Parts::default();
        self.scan(text, 0, &mut state.frames, &mut parts);
        *spare = spare.saturating_sub(LINE_BUDGET - text.budget.get());
        let mut parts = parts.0;
        let length = chars.len() - 1;
        if let Some(last) = parts.last_mut() {
            last.end = last.end.min(length);
        }
        if parts.len() > 1 && parts[parts.len() - 2].end >= length {
            parts.pop();
        }
        parts
    }

    fn scan(&self, mut text: Text, mut at: usize, frames: &mut Vec<Rc<Frame>>, parts: &mut Parts) {
        let length = text.chars.len();
        while let Some(top) = frames.last().cloned() {
            let Some(found) = self.find(text, at, &top) else {
                parts.add(&top.content_path, length);
                return;
            };
            let (start, end) = found.whole();
            let advanced = end > at;
            parts.add(&top.content_path, start);
            match found.rule {
                None => {
                    if let Rule::Block { end_captures, .. } = &self.rules[top.rule] {
                        self.captures(text, &top.path, end_captures, &found.groups, parts);
                    }
                    parts.add(&top.path, end);
                    if !advanced && top.entered == Some(at) {
                        // It was entered and left without moving, and would be for ever.
                        parts.add(&top.path, length);
                        return;
                    }
                    frames.pop();
                    text.anchor = top.anchor;
                }
                Some(id) => match &self.rules[id] {
                    Rule::Match {
                        scopes, captures, ..
                    } => {
                        let path = self.push(&top.content_path, scopes);
                        self.captures(text, &path, captures, &found.groups, parts);
                        parts.add(&path, end);
                        if !advanced {
                            if frames.len() > 1 {
                                frames.pop();
                            }
                            if let Some(top) = frames.last() {
                                parts.add(&top.content_path, length);
                            }
                            return;
                        }
                    }
                    Rule::Block {
                        scopes,
                        content_scopes,
                        begin_captures,
                        end: end_pattern,
                        ..
                    } => {
                        let path = self.push(&top.content_path, scopes);
                        self.captures(text, &path, begin_captures, &found.groups, parts);
                        parts.add(&path, end);
                        let same = |frame: &Rc<Frame>| frame.rule == id;
                        let here = |frame: &&Rc<Frame>| frame.entered == Some(at);
                        if !advanced && frames.iter().rev().take_while(here).any(same) {
                            parts.add(&top.content_path, length);
                            return;
                        }
                        let pattern = &self.patterns[*end_pattern];
                        frames.push(Rc::new(Frame {
                            rule: id,
                            entered: Some(at),
                            anchor: text.anchor,
                            took_line_end: end == length,
                            end: pattern
                                .refers_back()
                                .then(|| resolve(pattern.source, text.chars, &found.groups))
                                .and_then(|source| Regex::new(&source).map(Rc::new)),
                            content_path: self.push(&path, content_scopes),
                            path,
                        }));
                        text.anchor = Some(end);
                    }
                    Rule::Include { .. } => return,
                },
            }
            if advanced {
                at = end;
                text.first_line = false;
            }
        }
    }

    /// The first match from `at` on. Of those that start at the same place the first rule wins.
    fn find(&self, text: Text, at: usize, frame: &Frame) -> Option<Found> {
        let mut text = text;
        text.anchor = text.anchor.filter(|&anchor| anchor == at);
        let tried = self.tried(frame.rule);
        let (end, end_last) = match &self.rules[frame.rule] {
            Rule::Block { end, end_last, .. } => {
                let own = frame.end.as_deref();
                (own.or_else(|| self.patterns[*end].get()), *end_last)
            }
            _ => (None, false),
        };
        for start in at..=text.chars.len() {
            let next = text.chars.get(start).copied();
            let attempt = |regex: Option<&Regex>, rule| {
                let regex = regex.filter(|regex| regex.can_start(next))?;
                let groups = regex.match_at(text, start)?;
                Some(Found { rule, groups })
            };
            let rules = || {
                tried
                    .iter()
                    .find_map(|&(rule, pattern)| attempt(self.patterns[pattern].get(), Some(rule)))
            };
            let found = if end_last {
                rules().or_else(|| attempt(end, None))
            } else {
                attempt(end, None).or_else(rules)
            };
            if found.is_some() {
                return found;
            }
        }
        None
    }

    fn tried(&self, rule: RuleId) -> &[(RuleId, usize)] {
        self.tried[rule].get_or_init(|| {
            let mut all = Vec::new();
            match &self.rules[rule] {
                Rule::Include { patterns } | Rule::Block { patterns, .. } => {
                    for &pattern in patterns {
                        self.collect(pattern, &mut Vec::new(), &mut all);
                    }
                }
                Rule::Match { .. } => {}
            }
            all
        })
    }

    fn collect(&self, id: RuleId, inside: &mut Vec<RuleId>, all: &mut Vec<(RuleId, usize)>) {
        match &self.rules[id] {
            Rule::Match { regex, .. } => all.push((id, *regex)),
            Rule::Block { begin, .. } => all.push((id, *begin)),
            Rule::Include { patterns } => {
                if inside.contains(&id) {
                    return;
                }
                inside.push(id);
                for &pattern in patterns {
                    self.collect(pattern, inside, all);
                }
                inside.pop();
            }
        }
    }

    fn captures(
        &self,
        text: Text,
        path: &Path,
        captures: &[Capture],
        groups: &Groups,
        parts: &mut Parts,
    ) {
        let whole_end = groups[0].map_or(0, |(_, end)| end);
        let mut open: Vec<(Path, usize)> = Vec::new();
        for capture in captures {
            let Some((start, end)) = groups.get(capture.group).copied().flatten() else {
                continue;
            };
            if start == end {
                continue;
            }
            if start > whole_end {
                break;
            }
            while let Some((path, end)) = open.pop_if(|(_, end)| *end <= start) {
                parts.add(&path, end);
            }
            parts.add(open.last().map_or(path, |(path, _)| path), start);
            if let Some(inner) = capture.inner {
                let path = self.push(path, &capture.scopes);
                let mut frames = vec![Rc::new(Frame {
                    rule: inner,
                    entered: Some(start),
                    anchor: None,
                    took_line_end: false,
                    end: None,
                    content_path: path.clone(),
                    path,
                })];
                let text = Text {
                    chars: &text.chars[..end],
                    first_line: text.first_line && start == 0,
                    anchor: None,
                    ..text
                };
                self.scan(text, start, &mut frames, parts);
            } else if !capture.scopes.is_empty() {
                let around = open.last().map_or(path, |(path, _)| path);
                let path = self.push(around, &capture.scopes);
                open.push((path, end));
            }
        }
        while let Some((path, end)) = open.pop() {
            parts.add(&path, end);
        }
    }

    fn push(&self, path: &Path, scopes: &[usize]) -> Path {
        let mut path = path.clone();
        for &scope in scopes {
            let styles = &self.scopes[scope].styles;
            let style = styles.iter().find(|style| self.is_inside(&path, style));
            path = Path(Some(Rc::new(PathNode {
                scope,
                ink: style.map_or(path.ink(), |style| style.ink),
                parent: path,
            })));
        }
        path
    }

    fn is_inside(&self, path: &Path, style: &Style) -> bool {
        let mut path = path;
        style.parents.iter().all(|parent| {
            while let Some(node) = &path.0 {
                path = &node.parent;
                let rest = self.scopes[node.scope].name.strip_prefix(parent);
                if rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('.')) {
                    return true;
                }
            }
            false
        })
    }
}

/// `source` with `\1` and so on replaced by what those groups matched.
fn resolve(source: &str, line: &[char], groups: &Groups) -> String {
    let mut resolved = String::new();
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        let escaped = if c == '\\' { chars.next() } else { None };
        let Some(escaped) = escaped else {
            resolved.push(c);
            continue;
        };
        let Some(group) = escaped.to_digit(10) else {
            resolved.extend([c, escaped]);
            continue;
        };
        let range = groups.get(group as usize).copied().flatten();
        for &c in range.map_or(&[][..], |(from, to)| &line[from..to]) {
            if !c.is_alphanumeric() && c != '_' {
                resolved.push('\\');
            }
            resolved.push(c);
        }
    }
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_compiles() {
        let grammars = Grammars::load();
        for pattern in &grammars.patterns {
            assert!(pattern.get().is_some(), "{}", pattern.source);
        }
        assert_eq!(grammars.inks.len(), 12);
        assert_eq!(grammars.roots.len(), 5);
    }
}
