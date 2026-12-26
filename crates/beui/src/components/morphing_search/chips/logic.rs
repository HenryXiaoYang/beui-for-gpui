//! What the chip search lists, and where the parts of its bar go.

use super::Filter;
use crate::prelude::*;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// What was typed, offered as it is.
    Query,
    Recent,
    Suggestion,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub id: SharedString,
    pub label: SharedString,
    pub kind: Kind,
}

impl Row {
    fn new(kind: Kind, label: &SharedString) -> Self {
        let name = match kind {
            Kind::Query => "query",
            Kind::Recent => "recent",
            Kind::Suggestion => "suggestion",
        };
        Self {
            id: format!("{name}:{label}").into(),
            label: label.clone(),
            kind,
        }
    }
}

pub(super) fn same_term(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The rows for what is typed, already trimmed: recent searches while that is nothing, and else
/// the text itself followed by up to `max` matches that aren't chips yet.
pub(super) fn rows(
    query: &str,
    recents: &[SharedString],
    suggestions: &[SharedString],
    chips: &[SharedString],
    filter: Option<&Filter>,
    max: usize,
) -> Vec<Row> {
    if query.is_empty() {
        return recents
            .iter()
            .map(|term| Row::new(Kind::Recent, term))
            .collect();
    }
    let needle = query.to_lowercase();
    let contains = |term: &str| term.to_lowercase().contains(&needle);
    let mut seen: Vec<String> = chips.iter().map(|chip| chip.to_lowercase()).collect();
    seen.push(needle.clone());
    let mut rows = vec![Row::new(Kind::Query, &query.to_string().into())];
    let recents = recents.iter().map(|term| (Kind::Recent, term));
    let suggestions = suggestions.iter().map(|term| (Kind::Suggestion, term));
    for (kind, term) in recents.chain(suggestions) {
        let matches = match filter {
            Some(filter) if kind == Kind::Suggestion => filter(term, query),
            _ => contains(term),
        };
        let key = term.to_lowercase();
        if matches && !seen.contains(&key) {
            seen.push(key);
            rows.push(Row::new(kind, term));
        }
    }
    rows.truncate(max + 1);
    rows
}

/// Where `query` is in `text`, ignoring case.
pub(super) fn matched(text: &str, query: &str) -> Option<Range<usize>> {
    let needle = query.to_lowercase();
    if needle.is_empty() {
        return None;
    }
    text.char_indices().find_map(|(start, _)| {
        let mut left = needle.as_str();
        for (at, c) in text[start..].char_indices() {
            // A letter can become several in lower case.
            for lower in c.to_lowercase() {
                left = left.strip_prefix(lower)?;
                if left.is_empty() {
                    return Some(start..start + at + c.len_utf8());
                }
            }
        }
        None
    })
}

/// `border`, then `ps-4`.
const START: f32 = 17.;
const ICON: f32 = 20.;
const GAP: f32 = 8.;
/// The row of chips reaches this far over its gaps, for its ends to fade in.
const OVERHANG: f32 = 6.;
pub(super) const FADE: f32 = 12.;
pub(super) const CHIP_GAP: f32 = 6.;
const FIELD_MIN: f32 = 96.;

/// The bar's parts, from its left edge.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Bar {
    pub width: f32,
    pub chips_left: f32,
    pub chips_width: f32,
    /// How far the chips scroll.
    pub hidden: f32,
    pub field_left: f32,
    pub field_width: f32,
    pub actions_left: f32,
}

impl Bar {
    /// Lays the bar out as CSS does: around its content, or `open` over the whole `room`. `field`
    /// is how wide the field is at rest, and `actions` how wide the controls at the end are.
    pub(super) fn new(
        room: f32,
        chips: &[f32],
        field: f32,
        actions: Option<f32>,
        open: bool,
    ) -> Self {
        let field = field.max(FIELD_MIN);
        let overhang = if chips.is_empty() { 0. } else { OVERHANG };
        let content = if chips.is_empty() {
            0.
        } else {
            let gaps = (chips.len() - 1) as f32 * CHIP_GAP;
            chips.iter().sum::<f32>() + gaps + 2. * FADE
        };
        // Everything but the chips and the field, with `pe-2` next to controls and `pe-4` else.
        let end = actions.map_or(17., |actions| GAP + actions + 9.);
        let fixed = START + ICON + 2. * GAP - 2. * overhang + end;
        let free = (room - fixed).max(0.);
        let (chips_width, field_width) = if open {
            let chips = content.min((free - FIELD_MIN).max(0.));
            (chips, (free - chips).max(FIELD_MIN))
        } else if content + field <= free {
            (content, field)
        } else {
            // Both shrink in proportion to their size without padding, until the field is as narrow
            // as it gets.
            let inner = (content - 2. * FADE).max(0.);
            let missing = content + field - free;
            let field = (field - missing * field / (inner + field)).max(FIELD_MIN);
            ((free - field).max(0.), field)
        };
        let chips_left = START + ICON + GAP - overhang;
        let field_left = chips_left + chips_width - overhang + GAP;
        Self {
            width: if open {
                room
            } else {
                (fixed + chips_width + field_width).min(room)
            },
            chips_left,
            chips_width,
            hidden: (content - chips_width).max(0.),
            field_left,
            field_width,
            actions_left: field_left + field_width + GAP,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms(terms: &[&'static str]) -> Vec<SharedString> {
        terms.iter().map(|term| (*term).into()).collect()
    }

    fn labels(rows: &[Row]) -> Vec<(Kind, &str)> {
        rows.iter()
            .map(|row| (row.kind, row.label.as_ref()))
            .collect()
    }

    #[test]
    fn lists_recents_then_matches() {
        let recents = terms(&["Dashboards", "pricing"]);
        let suggestions = terms(&["dashboards", "dark mode", "Data tables", "settings"]);
        let chips = terms(&["Dark Mode"]);
        let list = |query, max| rows(query, &recents, &suggestions, &chips, None, max);
        let recent = [(Kind::Recent, "Dashboards"), (Kind::Recent, "pricing")];
        assert_eq!(labels(&list("", 6)), recent);
        let found = [
            (Kind::Query, "DA"),
            (Kind::Recent, "Dashboards"),
            (Kind::Suggestion, "Data tables"),
        ];
        assert_eq!(labels(&list("DA", 6)), found, "no chip and nothing twice");
        assert_eq!(labels(&list("DA", 1)), found[..2]);
        assert_eq!(labels(&list("settings", 6)), [(Kind::Query, "settings")]);

        let any: Filter = std::rc::Rc::new(|_, _| true);
        let all = rows("x", &recents, &suggestions, &chips, Some(&any), 9);
        assert_eq!(all.len(), 4, "a filter decides on suggestions only");
    }

    #[test]
    fn finds_the_match_in_any_case() {
        assert_eq!(matched("Pricing pages", "PAG"), Some(8..11));
        assert_eq!(matched("Ärger", "är"), Some(0..3));
        assert_eq!(matched("İstanbul", "stan"), Some(2..6));
        assert_eq!(matched("abc", ""), None);
        assert_eq!(matched("abc", "bd"), None);
    }

    #[test]
    fn lays_the_bar_out_like_css() {
        let rest = Bar::new(576., &[], 200., None, false);
        // 17 + 20 + 8 + 0 + 8 + 200 + 17
        assert_eq!(rest.width, 270.);
        assert_eq!(rest.field_left, 53.);

        let chips = Bar::new(576., &[100., 50.], 200., None, false);
        assert_eq!((chips.chips_left, chips.chips_width), (39., 180.));
        assert_eq!((chips.field_left, chips.width), (221., 438.));

        let open = Bar::new(576., &[100., 50.], 200., Some(40.), true);
        assert_eq!(open.width, 576.);
        assert_eq!(open.field_left + open.field_width, 576. - 57.);
        assert_eq!(open.hidden, 0.);

        for is_open in [true, false] {
            let full = Bar::new(400., &[150.; 4], 200., None, is_open);
            assert_eq!((full.width, full.field_width), (400., 96.));
            assert_eq!(full.field_left + 96., 400. - 17.);
            assert_eq!(full.hidden + full.chips_width, 642.);
        }
        assert_eq!(Bar::new(0., &[80.], 200., None, true).chips_width, 0.);
    }
}
