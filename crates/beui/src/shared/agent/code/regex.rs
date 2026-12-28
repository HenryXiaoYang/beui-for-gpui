//! The regular expressions TextMate grammars are written in: Oniguruma's syntax, as far as
//! `grammars.txt` uses it. Matching keeps its own stack, so no input can overflow the thread's.

use std::cell::Cell;

/// What matching one line may take, in steps of some 20ns each. After that nothing matches, so that
/// no input can hang the app, as Shiki's time limit has it.
pub const LINE_BUDGET: usize = 2_000_000;

#[derive(Clone, Debug)]
enum Item {
    Range(char, char),
    Word(bool),
    Digit(bool),
    Space(bool),
    Hex,
    Alpha,
    Alphanumeric,
    Upper,
    Set(Set),
}

/// A character class: any of `items`, and all of `and`, unless `negated`.
#[derive(Clone, Debug, Default)]
struct Set {
    items: Vec<Item>,
    and: Vec<Set>,
    negated: bool,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Item {
    fn has(&self, c: char) -> bool {
        match self {
            Self::Range(from, to) => (*from..=*to).contains(&c),
            Self::Word(yes) => is_word(c) == *yes,
            Self::Digit(yes) => c.is_ascii_digit() == *yes,
            Self::Space(yes) => c.is_whitespace() == *yes,
            Self::Hex => c.is_ascii_hexdigit(),
            Self::Alpha => c.is_alphabetic(),
            Self::Alphanumeric => c.is_alphanumeric(),
            Self::Upper => c.is_uppercase(),
            Self::Set(set) => set.has(c),
        }
    }
}

impl Set {
    fn has(&self, c: char) -> bool {
        let inside =
            self.items.iter().any(|item| item.has(c)) && self.and.iter().all(|other| other.has(c));
        inside != self.negated
    }
}

/// A [`Set`] with its answers for ASCII worked out.
#[derive(Clone, Debug)]
struct Class {
    ascii: u128,
    set: Set,
}

impl Class {
    fn new(set: Set) -> Self {
        let ascii = (0..128u8)
            .filter(|&c| set.has(char::from(c)))
            .fold(0, |bits, c| bits | 1 << c);
        Self { ascii, set }
    }

    fn has(&self, c: char) -> bool {
        if c.is_ascii() {
            self.ascii >> (c as u32) & 1 == 1
        } else {
            self.set.has(c)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Greedy,
    Lazy,
    Possessive,
}

#[derive(Clone, Debug)]
enum Node {
    Empty,
    One(Class),
    LineStart,
    LineEnd,
    TextStart,
    /// Where the last match ended: `\G`.
    Anchor,
    WordEdge(bool),
    Group(usize, Box<Node>),
    Backreference(usize),
    All(Vec<Node>),
    Any(Vec<Node>),
    Repeat(Box<Node>, usize, usize, Mode),
    Atomic(Box<Node>),
    Look {
        behind: bool,
        negated: bool,
        node: Box<Node>,
    },
}

struct Parser<'a> {
    rest: std::iter::Peekable<std::str::Chars<'a>>,
    groups: usize,
}

impl Parser<'_> {
    fn eat(&mut self, c: char) -> bool {
        self.rest.next_if_eq(&c).is_some()
    }

    fn any(&mut self) -> Option<Node> {
        let mut branches = vec![self.all()?];
        while self.eat('|') {
            branches.push(self.all()?);
        }
        Some(match branches.len() {
            1 => branches.remove(0),
            _ => Node::Any(branches),
        })
    }

    fn all(&mut self) -> Option<Node> {
        let mut nodes = Vec::new();
        while !matches!(self.rest.peek(), None | Some('|' | ')')) {
            let mut node = self.one()?;
            while let Some((min, max)) = self.count() {
                let mode = if self.eat('?') {
                    Mode::Lazy
                } else if self.eat('+') {
                    Mode::Possessive
                } else {
                    Mode::Greedy
                };
                node = Node::Repeat(Box::new(node), min, max, mode);
            }
            nodes.push(node);
        }
        Some(match nodes.len() {
            0 => Node::Empty,
            1 => nodes.remove(0),
            _ => Node::All(nodes),
        })
    }

    fn count(&mut self) -> Option<(usize, usize)> {
        let simple = match self.rest.peek()? {
            '*' => (0, usize::MAX),
            '+' => (1, usize::MAX),
            '?' => (0, 1),
            '{' => {
                // Anything but a count is a plain brace.
                let mut ahead = self.rest.clone();
                ahead.next();
                let inside: String = ahead.by_ref().take_while(|&c| c != '}').collect();
                let (min, max) = inside.split_once(',').unwrap_or((&inside, &inside));
                let min = if min.is_empty() { 0 } else { min.parse().ok()? };
                let max = if max.is_empty() {
                    usize::MAX
                } else {
                    max.parse().ok()?
                };
                self.rest = ahead;
                return Some((min, max));
            }
            _ => return None,
        };
        self.rest.next();
        Some(simple)
    }

    fn one(&mut self) -> Option<Node> {
        Some(match self.rest.next()? {
            '^' => Node::LineStart,
            '$' => Node::LineEnd,
            '.' => one(Set {
                items: vec![Item::Range('\n', '\n')],
                negated: true,
                ..Set::default()
            }),
            '[' => one(self.set()?),
            '(' => self.group()?,
            '\\' => match self.rest.next()? {
                'A' => Node::TextStart,
                'G' => Node::Anchor,
                'b' => Node::WordEdge(true),
                'B' => Node::WordEdge(false),
                c @ '1'..='9' => Node::Backreference(c.to_digit(10)? as usize),
                c => one(only(self.escape(c)?)),
            },
            c => one(only(Item::Range(c, c))),
        })
    }

    fn group(&mut self) -> Option<Node> {
        let node = if self.eat('?') {
            match self.rest.next()? {
                ':' => self.any()?,
                '>' => Node::Atomic(Box::new(self.any()?)),
                c @ ('=' | '!') => self.look(false, c)?,
                '<' => {
                    let c = self.rest.next()?;
                    self.look(true, c)?
                }
                _ => return None,
            }
        } else {
            self.groups += 1;
            let group = self.groups;
            Node::Group(group, Box::new(self.any()?))
        };
        self.eat(')').then_some(node)
    }

    fn look(&mut self, behind: bool, kind: char) -> Option<Node> {
        matches!(kind, '=' | '!').then_some(())?;
        let negated = kind == '!';
        let look = |node| Node::Look {
            behind,
            negated,
            node: Box::new(node),
        };
        Some(match self.any()? {
            // Each branch on its own, because one of a single width has only one place to start.
            Node::Any(branches) if behind => {
                let looks = branches.into_iter().map(look).collect();
                if negated {
                    Node::All(looks)
                } else {
                    Node::Atomic(Box::new(Node::Any(looks)))
                }
            }
            node => look(node),
        })
    }

    fn escape(&mut self, c: char) -> Option<Item> {
        let char = |c| Item::Range(c, c);
        Some(match c {
            'w' | 'W' => Item::Word(c == 'w'),
            'd' | 'D' => Item::Digit(c == 'd'),
            's' | 'S' => Item::Space(c == 's'),
            'h' => Item::Hex,
            'n' => char('\n'),
            'r' => char('\r'),
            't' => char('\t'),
            'p' => {
                let name: String = self.rest.by_ref().take_while(|&c| c != '}').collect();
                (name == "{upper").then_some(Item::Upper)?
            }
            c if c.is_ascii_alphanumeric() => return None,
            c => char(c),
        })
    }

    /// The rest of a class, after its opening bracket.
    fn set(&mut self) -> Option<Set> {
        let mut set = Set {
            negated: self.eat('^'),
            ..Set::default()
        };
        let mut first = true;
        loop {
            let item = match self.rest.next()? {
                ']' if !first => return Some(set),
                '[' if self.eat(':') => {
                    let name: String = self.rest.by_ref().take_while(|&c| c != ':').collect();
                    self.eat(']').then_some(())?;
                    match name.as_str() {
                        "alpha" => Item::Alpha,
                        "alnum" => Item::Alphanumeric,
                        "upper" => Item::Upper,
                        _ => return None,
                    }
                }
                '[' => Item::Set(self.set()?),
                '&' if self.eat('&') => {
                    // What follows, up to the closing bracket, has to hold too.
                    set.and.push(self.set()?);
                    return Some(set);
                }
                '\\' => {
                    let c = self.rest.next()?;
                    self.escape(c)?
                }
                c => Item::Range(c, c),
            };
            first = false;
            let item = match item {
                Item::Range(from, _) if self.rest.peek() == Some(&'-') => {
                    let mut ahead = self.rest.clone();
                    ahead.next();
                    if matches!(ahead.peek(), None | Some(']')) {
                        item
                    } else {
                        self.rest = ahead;
                        let c = self.rest.next()?;
                        let end = if c == '\\' {
                            let c = self.rest.next()?;
                            self.escape(c)?
                        } else {
                            Item::Range(c, c)
                        };
                        let Item::Range(to, _) = end else { return None };
                        Item::Range(from, to)
                    }
                }
                item => item,
            };
            set.items.push(item);
        }
    }
}

fn one(set: Set) -> Node {
    Node::One(Class::new(set))
}

fn only(item: Item) -> Set {
    Set {
        items: vec![item],
        ..Set::default()
    }
}

/// The fewest and most characters `node` matches.
fn width(node: &Node) -> (usize, usize) {
    match node {
        Node::One(_) => (1, 1),
        Node::Group(_, node) | Node::Atomic(node) => width(node),
        Node::Backreference(_) => (0, usize::MAX),
        Node::All(nodes) => nodes.iter().map(width).fold((0, 0), |a, b| {
            (a.0.saturating_add(b.0), a.1.saturating_add(b.1))
        }),
        Node::Any(nodes) => nodes
            .iter()
            .map(width)
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            .unwrap_or_default(),
        Node::Repeat(node, min, max, _) => {
            let one = width(node);
            (one.0.saturating_mul(*min), one.1.saturating_mul(*max))
        }
        _ => (0, 0),
    }
}

/// The ASCII characters a match can start with, or `None` when it can be empty.
fn first(node: &Node) -> Option<u128> {
    match node {
        Node::One(class) => Some(class.ascii),
        Node::Group(_, node) | Node::Atomic(node) => first(node),
        Node::Repeat(node, min, ..) if *min > 0 => first(node),
        Node::Any(nodes) => nodes
            .iter()
            .try_fold(0, |all, node| Some(all | first(node)?)),
        Node::All(nodes) => first_of(nodes),
        Node::Look {
            behind: false,
            negated: false,
            node,
        } => first(node),
        _ => None,
    }
}

/// The same for `nodes` one after the other.
fn first_of(nodes: &[Node]) -> Option<u128> {
    let mut before = 0;
    // What a lookahead wants, for when nothing after it says more.
    let mut ahead = None;
    for node in nodes {
        if let Node::Look {
            behind: false,
            negated: false,
            node,
        } = node
        {
            ahead = ahead.or(first(node).map(|set| before | set));
        } else if let Some(set) = first(node) {
            return Some(before | set);
        } else if width(node).1 > 0 {
            // It may be skipped, and what follows it then comes first.
            let Some(set) = optional_first(node) else {
                return ahead;
            };
            before |= set;
        }
    }
    ahead
}

/// What an optional repeat starts with when it isn't skipped.
fn optional_first(node: &Node) -> Option<u128> {
    match node {
        Node::Repeat(node, 0, ..) => first(node),
        Node::Group(_, node) | Node::Atomic(node) => optional_first(node),
        _ => None,
    }
}

/// Whether `set` of ASCII characters has `c`. Of others it isn't known, so they always may be.
fn allows(set: u128, c: char) -> bool {
    !c.is_ascii() || set >> (c as u32) & 1 == 1
}

#[derive(Debug)]
enum Step {
    One(Class),
    /// As many of one class as there are.
    Run {
        class: Class,
        min: usize,
        max: usize,
        mode: Mode,
        /// ASCII characters that what comes after it can start with, if that is known.
        follow: Option<u128>,
    },
    LineStart,
    LineEnd,
    TextStart,
    Anchor,
    WordEdge(bool),
    Save(usize),
    Backreference(usize),
    /// Goes on at the first, and at the second if that fails.
    Fork(usize, usize),
    Jump(usize),
    /// Leaves a loop whose last round matched nothing: the slot holds where that round began.
    Moved(usize),
    /// What follows it, up to a `Done`, once; then goes on at `next`.
    Atomic {
        next: usize,
        saves: bool,
    },
    Look {
        behind: Option<(usize, usize)>,
        negated: bool,
        next: usize,
        /// Whether there are slots to restore after it.
        saves: bool,
    },
    Done,
}

#[derive(Debug)]
pub struct Regex {
    steps: Vec<Step>,
    groups: usize,
    slots: usize,
    /// ASCII characters it can start with. Others always can.
    first: Option<u128>,
}

struct Compiler {
    steps: Vec<Step>,
    slots: usize,
}

impl Compiler {
    fn push(&mut self, step: Step) -> usize {
        self.steps.push(step);
        self.steps.len() - 1
    }

    /// Whether anything from `start` on writes to a slot.
    fn saves(&self, start: usize) -> bool {
        let mut steps = self.steps[start..].iter();
        steps.any(|step| matches!(step, Step::Save(_)))
    }

    /// `follow` is what comes after `node` can start with, if that is known.
    fn add(&mut self, node: &Node, follow: Option<u128>) {
        match node {
            Node::Empty => {}
            Node::One(class) => {
                self.push(Step::One(class.clone()));
            }
            Node::LineStart => {
                self.push(Step::LineStart);
            }
            Node::LineEnd => {
                self.push(Step::LineEnd);
            }
            Node::TextStart => {
                self.push(Step::TextStart);
            }
            Node::Anchor => {
                self.push(Step::Anchor);
            }
            Node::WordEdge(yes) => {
                self.push(Step::WordEdge(*yes));
            }
            Node::Group(group, node) => {
                self.push(Step::Save(group * 2));
                self.add(node, follow);
                self.push(Step::Save(group * 2 + 1));
            }
            Node::Backreference(group) => {
                self.push(Step::Backreference(*group));
            }
            Node::All(nodes) => {
                for (i, node) in nodes.iter().enumerate() {
                    let rest = &nodes[i + 1..];
                    let follow = if rest.is_empty() {
                        follow
                    } else {
                        first_of(rest)
                    };
                    self.add(node, follow);
                }
            }
            Node::Any(nodes) => {
                let mut ends = Vec::new();
                for (i, node) in nodes.iter().enumerate() {
                    if i + 1 == nodes.len() {
                        self.add(node, follow);
                        break;
                    }
                    let fork = self.push(Step::Fork(0, 0));
                    self.add(node, follow);
                    ends.push(self.push(Step::Jump(0)));
                    self.steps[fork] = Step::Fork(fork + 1, self.steps.len());
                }
                for end in ends {
                    self.steps[end] = Step::Jump(self.steps.len());
                }
            }
            Node::Repeat(node, min, max, mode) => self.repeat(node, *min, *max, *mode, follow),
            Node::Atomic(node) => {
                let start = self.push(Step::Done);
                self.add(node, None);
                self.push(Step::Done);
                self.steps[start] = Step::Atomic {
                    next: self.steps.len(),
                    saves: self.saves(start),
                };
            }
            Node::Look {
                behind,
                negated,
                node,
            } => {
                let start = self.push(Step::Done);
                self.add(node, None);
                self.push(Step::Done);
                self.steps[start] = Step::Look {
                    behind: behind.then(|| width(node)),
                    negated: *negated,
                    next: self.steps.len(),
                    saves: self.saves(start),
                };
            }
        }
    }

    fn repeat(&mut self, node: &Node, min: usize, max: usize, mode: Mode, follow: Option<u128>) {
        if let Node::One(class) = node {
            self.push(Step::Run {
                class: class.clone(),
                min,
                max,
                mode,
                follow,
            });
            return;
        }
        if mode == Mode::Possessive {
            let greedy = Node::Repeat(Box::new(node.clone()), min, max, Mode::Greedy);
            return self.add(&Node::Atomic(Box::new(greedy)), None);
        }
        let fork = |stay, leave| match mode {
            Mode::Lazy => Step::Fork(leave, stay),
            _ => Step::Fork(stay, leave),
        };
        for _ in 0..min {
            self.add(node, None);
        }
        if max == usize::MAX {
            let slot = self.slots;
            self.slots += 1;
            let start = self.push(Step::Done);
            self.push(Step::Save(slot));
            self.add(node, None);
            self.push(Step::Moved(slot));
            self.push(Step::Jump(start));
            self.steps[start] = fork(start + 1, self.steps.len());
        } else {
            let mut forks = Vec::new();
            for _ in min..max {
                forks.push(self.push(Step::Done));
                self.add(node, None);
            }
            for at in forks {
                self.steps[at] = fork(at + 1, self.steps.len());
            }
        }
    }
}

/// Where to go back to when a match fails.
enum Back {
    To {
        step: usize,
        at: usize,
    },
    /// Give up one character of a run, down to `min`.
    Shorter {
        step: usize,
        min: usize,
        at: usize,
    },
    /// Take one more character into a lazy run, up to `max`.
    Longer {
        step: usize,
        max: usize,
        at: usize,
    },
    Slot {
        slot: usize,
        was: usize,
    },
}

const UNSET: usize = usize::MAX;

/// What a match looks at besides the characters from its start on.
#[derive(Clone, Copy)]
pub struct Text<'a> {
    pub chars: &'a [char],
    /// Whether this is the first line, where `\A` holds.
    pub first_line: bool,
    /// Where `\G` holds.
    pub anchor: Option<usize>,
    /// Steps left of the [`LINE_BUDGET`].
    pub budget: &'a Cell<usize>,
}

impl Text<'_> {
    /// Pays for looking at `count` characters in a row, which is much quicker than as many steps.
    fn spend(&self, count: usize) {
        self.budget
            .set(self.budget.get().saturating_sub(count / 16));
    }
}

/// The whole match and each group, as ranges of characters.
pub type Groups = Vec<Option<(usize, usize)>>;

impl Regex {
    /// `None` when `source` uses something this doesn't know.
    pub fn new(source: &str) -> Option<Self> {
        let mut parser = Parser {
            rest: source.chars().peekable(),
            groups: 0,
        };
        let node = parser.any()?;
        if parser.rest.next().is_some() {
            return None;
        }
        let groups = parser.groups + 1;
        let mut compiler = Compiler {
            steps: Vec::new(),
            slots: groups * 2,
        };
        compiler.add(&node, None);
        compiler.push(Step::Done);
        Some(Self {
            steps: compiler.steps,
            groups,
            slots: compiler.slots,
            first: first(&node),
        })
    }

    /// Whether a match could start with `next`: a quick no for most places.
    pub fn can_start(&self, next: Option<char>) -> bool {
        match (self.first, next) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(first), Some(c)) => allows(first, c),
        }
    }

    /// Matches exactly at `at`.
    pub fn match_at(&self, text: Text, at: usize) -> Option<Groups> {
        let mut slots = vec![UNSET; self.slots];
        let end = self.run(text, 0, at, None, &mut slots)?;
        (slots[0], slots[1]) = (at, end);
        let group = |i: usize| {
            let (from, to) = (slots[i * 2], slots[i * 2 + 1]);
            (from != UNSET && to != UNSET && from <= to).then_some((from, to))
        };
        Some((0..self.groups).map(group).collect())
    }

    /// Runs from `step` to its `Done`, which counts only at `goal` if there is one.
    fn run(
        &self,
        text: Text,
        mut step: usize,
        mut at: usize,
        goal: Option<usize>,
        slots: &mut [usize],
    ) -> Option<usize> {
        let chars = text.chars;
        let mut back = Vec::new();
        loop {
            text.budget.set(text.budget.get().checked_sub(1)?);
            let mut next = step + 1;
            let matched = match &self.steps[step] {
                Step::Done if goal.is_none_or(|goal| goal == at) => return Some(at),
                Step::Done => false,
                Step::One(class) => {
                    at += 1;
                    chars.get(at - 1).is_some_and(|&c| class.has(c))
                }
                Step::Run {
                    class,
                    min,
                    max,
                    mode,
                    ..
                } => {
                    let most = if *mode == Mode::Lazy { *min } else { *max };
                    let count = chars[at.min(chars.len())..]
                        .iter()
                        .take(most)
                        .take_while(|&&c| class.has(c))
                        .count();
                    text.spend(count);
                    let start = at;
                    at += count;
                    if count >= *min {
                        match mode {
                            Mode::Greedy if count > *min => back.push(Back::Shorter {
                                step: next,
                                min: start + min,
                                at,
                            }),
                            Mode::Lazy if max > min => back.push(Back::Longer {
                                step,
                                max: start.saturating_add(*max),
                                at,
                            }),
                            _ => {}
                        }
                    }
                    count >= *min
                }
                Step::LineStart => at == 0 || (chars[at - 1] == '\n' && at < chars.len()),
                Step::LineEnd => chars.get(at).is_none_or(|&c| c == '\n'),
                Step::TextStart => text.first_line && at == 0,
                Step::Anchor => text.anchor == Some(at),
                Step::WordEdge(yes) => {
                    let before = at > 0 && is_word(chars[at - 1]);
                    let after = chars.get(at).is_some_and(|&c| is_word(c));
                    (before != after) == *yes
                }
                Step::Save(slot) => {
                    back.push(Back::Slot {
                        slot: *slot,
                        was: slots[*slot],
                    });
                    slots[*slot] = at;
                    true
                }
                Step::Backreference(group) => {
                    let range = slots.get(group * 2).zip(slots.get(group * 2 + 1));
                    let part = range.and_then(|(&from, &to)| chars.get(from..to));
                    match part {
                        Some(part) if chars[at..].starts_with(part) => {
                            at += part.len();
                            true
                        }
                        _ => false,
                    }
                }
                Step::Fork(first, second) => {
                    back.push(Back::To { step: *second, at });
                    next = *first;
                    true
                }
                Step::Jump(to) => {
                    next = *to;
                    true
                }
                // The jump back is next, and the loop's own fork would leave it from here anyway.
                Step::Moved(slot) => slots[*slot] != at,
                Step::Atomic { next: after, saves } => {
                    let before = saves.then(|| slots.to_vec());
                    next = *after;
                    let end = self.run(text, step + 1, at, None, slots);
                    at = end.unwrap_or(at);
                    if let Some(before) = before {
                        restore(&mut back, &before, slots, end.is_some());
                    }
                    end.is_some()
                }
                Step::Look {
                    behind,
                    negated,
                    next: after,
                    saves,
                } => {
                    let before = saves.then(|| slots.to_vec());
                    next = *after;
                    let found = match behind {
                        None => self.run(text, step + 1, at, None, slots).is_some(),
                        Some((min, max)) => (*min..=(*max).min(at)).any(|width| {
                            self.run(text, step + 1, at - width, Some(at), slots)
                                .is_some()
                        }),
                    };
                    if let Some(before) = before {
                        restore(&mut back, &before, slots, found && !negated);
                    }
                    found != *negated
                }
            };
            if matched {
                step = next;
                continue;
            }
            loop {
                match back.pop()? {
                    Back::Slot { slot, was } => slots[slot] = was,
                    Back::To { step: to, at: from } => {
                        (step, at) = (to, from);
                        break;
                    }
                    Back::Shorter {
                        step: to,
                        min,
                        at: from,
                    } => {
                        let Step::Run { follow, .. } = &self.steps[to - 1] else {
                            continue;
                        };
                        // Only to where what comes next could match.
                        let fits = |&at: &usize| follow.is_none_or(|set| allows(set, chars[at]));
                        let shorter = (min..from).rev().find(fits);
                        text.spend(from - shorter.unwrap_or(min));
                        let Some(shorter) = shorter else {
                            continue;
                        };
                        (step, at) = (to, shorter);
                        if at > min {
                            back.push(Back::Shorter { step, min, at });
                        }
                        break;
                    }
                    Back::Longer {
                        step: run,
                        max,
                        at: from,
                    } => {
                        let Step::Run { class, .. } = &self.steps[run] else {
                            continue;
                        };
                        if from < max && chars.get(from).is_some_and(|&c| class.has(c)) {
                            (step, at) = (run + 1, from + 1);
                            back.push(Back::Longer { step: run, max, at });
                            break;
                        }
                    }
                }
            }
        }
    }
}

/// After a nested run: keeps the groups it found but remembers how to undo them, or undoes them.
fn restore(back: &mut Vec<Back>, before: &[usize], slots: &mut [usize], keep: bool) {
    for (slot, &was) in before.iter().enumerate() {
        if slots[slot] != was {
            if keep {
                back.push(Back::Slot { slot, was });
            } else {
                slots[slot] = was;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(source: &str, text: &str) -> Option<Vec<Option<String>>> {
        let regex = Regex::new(source).expect("it parses");
        let chars: Vec<char> = text.chars().collect();
        let text = Text {
            chars: &chars,
            first_line: true,
            anchor: None,
            budget: &Cell::new(LINE_BUDGET),
        };
        (0..=chars.len())
            .filter(|&at| regex.can_start(chars.get(at).copied()))
            .find_map(|at| regex.match_at(text, at))
            .map(|groups| {
                let text = |(from, to): (usize, usize)| chars[from..to].iter().collect();
                groups.into_iter().map(|group| group.map(text)).collect()
            })
    }

    fn whole(source: &str, text: &str) -> Option<String> {
        find(source, text)?.remove(0)
    }

    #[test]
    fn it_backtracks_as_others_do() {
        for (source, text, expected) in [
            ("a+ab", "xaaab", Some("aaab")),
            ("a++ab", "aaab", None),
            ("(?>a+|b)ab", "aaab", None),
            ("a+?", "aaa", Some("a")),
            ("<.+?>", "<a><b>", Some("<a>")),
            ("(?:ab|a)(?:c|bcd)$", "abcd", Some("abcd")),
            ("(a*)*b", "aaac", None),
            ("(?:a|b){2,3}", "abab", Some("aba")),
            ("(?<=^|\\s)if\\b", "elif if", Some("if")),
            ("(?<!\\.\\.\\.)(?<!\\.)x", ".x...xax", Some("x")),
            (
                "([\"'])(?:\\\\.|(?!\\1).)*\\1",
                "a 'b\\'c' d",
                Some("'b\\'c'"),
            ),
            ("[[:alnum:]&&[^[:upper:]]]+", "ABcd1E", Some("cd1")),
            ("[^]\\[]+", "[ab]", Some("ab")),
            ("[-!#$*0?_]", "a-b", Some("-")),
            ("a(?=\\h{2}$)", "axaff", Some("a")),
            ("é+", "caféé", Some("éé")),
            ("x*", "", Some("")),
            ("{|}", "a}", Some("}")),
        ] {
            assert_eq!(
                whole(source, text).as_deref(),
                expected,
                "{source} in {text}"
            );
        }
    }

    #[test]
    fn groups_forget_what_was_given_up() {
        let groups = find("(?:(a)b|(a)c)(d)?", "ac").unwrap();
        assert_eq!(groups[1..], [None, Some("a".into()), None]);
        assert_eq!(find("(?=(a))a", "a").unwrap()[1].as_deref(), Some("a"));
        assert_eq!(find("(?!(b))a", "a").unwrap()[1], None);
    }

    #[test]
    fn hostile_input_neither_hangs_nor_overflows() {
        let long = "a".repeat(200_000);
        assert_eq!(whole("(?:a|b)*c", &long[..2000]), None);
        assert!(whole("(?:a|b)*", &long).is_some());
        assert_eq!(whole("^(?:a+)+$", &format!("{}b", &long[..40])), None);
    }
}
