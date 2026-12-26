//! Which option is active.

use gpui::SharedString;

/// Where the keyboard or the pointer last moved to, and the query of the list it was in.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Cursor {
    pub value: SharedString,
    pub query: SharedString,
}

/// The place among `enabled` of the option the cursor is on. `None` once the query has changed or
/// the option has left, so that Enter doesn't pick a row nobody is looking at.
pub(super) fn live<T>(
    cursor: Option<&Cursor>,
    query: &str,
    enabled: &[(SharedString, T)],
) -> Option<usize> {
    let cursor = cursor.filter(|cursor| cursor.query == query)?;
    position(enabled, &cursor.value)
}

/// The place of the active option: the cursor's, or else the selected one's, or else the first.
pub(super) fn active<T>(
    cursor: Option<&Cursor>,
    query: &str,
    selected: Option<&SharedString>,
    enabled: &[(SharedString, T)],
) -> Option<usize> {
    live(cursor, query, enabled)
        .or_else(|| position(enabled, selected?))
        .or_else(|| (!enabled.is_empty()).then_some(0))
}

fn position<T>(enabled: &[(SharedString, T)], value: &str) -> Option<usize> {
    enabled.iter().position(|(enabled, _)| enabled == value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_to_the_selection_and_then_to_the_first() {
        let all = ["a", "b", "c"].map(|value| (SharedString::from(value), ()));
        let on = |value: &'static str, query: &'static str| Cursor {
            value: value.into(),
            query: query.into(),
        };
        let selected = SharedString::from("b");
        let at = |cursor: Option<&Cursor>, selected| active(cursor, "q", selected, &all);
        assert_eq!(at(Some(&on("c", "q")), Some(&selected)), Some(2));
        assert_eq!(
            at(Some(&on("c", "")), Some(&selected)),
            Some(1),
            "the query moved on"
        );
        assert_eq!(
            at(Some(&on("z", "q")), None),
            Some(0),
            "the option is gone or disabled"
        );
        assert_eq!(at(None, Some(&"z".into())), Some(0));
        assert_eq!(active::<()>(None, "", Some(&selected), &[]), None);
        assert_eq!(live(Some(&on("c", "")), "q", &all), None);
    }
}
