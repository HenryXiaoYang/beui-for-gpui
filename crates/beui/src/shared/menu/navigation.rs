//! Arrow keys, Home, End and typeahead.

use gpui::{KeyDownEvent, SharedString};

/// Seconds after which typeahead starts a new word.
const TYPEAHEAD_RESET: f64 = 0.5;

/// Where a key moves the active one of `len` rows, wrapping around at the ends. `None` if it isn't
/// a movement key, or there is nowhere to go.
pub(crate) fn step(key: &str, active: Option<usize>, len: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    match (key, active) {
        ("down", None) | ("home", _) => Some(0),
        ("up", None) | ("end", _) => Some(last),
        ("down", Some(at)) => Some(if at >= last { 0 } else { at + 1 }),
        ("up", Some(at)) => Some(if at == 0 { last } else { at - 1 }),
        _ => None,
    }
}

/// The character a key types, if it is one and no shortcut.
pub(crate) fn typed(event: &KeyDownEvent) -> Option<&str> {
    let stroke = &event.keystroke;
    let modifiers = stroke.modifiers;
    if modifiers.control || modifiers.platform || modifiers.alt {
        return None;
    }
    let text = match stroke.key.as_str() {
        "space" => " ",
        key => stroke.key_char.as_deref().unwrap_or(key),
    };
    (text.chars().count() == 1).then_some(text)
}

/// Finds rows by the first letters of their text, as they are typed.
#[derive(Debug, Default)]
pub(crate) struct Typeahead {
    query: String,
    at: f64,
}

impl Typeahead {
    /// Like [`find`](Self::find), but for the options of a listbox: a word that is typed on stays
    /// on the row it already matches, letters are only taken as typed, and a space is none.
    pub(crate) fn find_option(
        &mut self,
        typed: &str,
        now: f64,
        texts: &[SharedString],
        active: Option<usize>,
    ) -> Option<usize> {
        if typed == " " {
            return None;
        }
        if now - self.at >= TYPEAHEAD_RESET {
            self.query.clear();
        }
        self.at = now;
        self.query.push_str(&typed.to_lowercase());
        let starts_word = self.query.chars().count() == 1;
        let from = active.unwrap_or(0) + usize::from(starts_word);
        (0..texts.len())
            .map(|i| (from + i) % texts.len())
            .find(|&i| texts[i].to_lowercase().starts_with(&self.query))
    }

    /// Adds `typed` at `now` seconds, and returns the row it leads to. A space that starts a word
    /// is not one: it presses the row instead.
    pub(crate) fn find(
        &mut self,
        typed: &str,
        now: f64,
        texts: &[SharedString],
        active: Option<usize>,
    ) -> Option<usize> {
        if now - self.at >= TYPEAHEAD_RESET {
            self.query.clear();
        }
        if typed == " " && self.query.is_empty() {
            return None;
        }
        self.at = now;
        self.query.push_str(&typed.to_lowercase());
        // Repeating a letter cycles through its matches.
        let first = self.query.chars().next()?;
        let repeated = self.query.chars().all(|c| c == first);
        let needle = if repeated {
            &self.query[..first.len_utf8()]
        } else {
            &self.query
        };
        let after = active.map_or(0, |at| at + 1);
        (0..texts.len())
            .map(|i| (after + i) % texts.len())
            .find(|&i| texts[i].trim().to_lowercase().starts_with(needle))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_wrap_and_start_at_the_near_end() {
        assert_eq!(step("down", None, 3), Some(0));
        assert_eq!(step("up", None, 3), Some(2));
        assert_eq!(step("down", Some(2), 3), Some(0));
        assert_eq!(step("up", Some(0), 3), Some(2));
        assert_eq!(step("end", Some(0), 3), Some(2));
        assert_eq!(step("down", None, 0), None);
        assert_eq!(step("left", Some(1), 3), None);
    }

    #[test]
    fn typeahead_cycles_a_letter_and_narrows_a_word() {
        let texts = ["Settings", "Share", " status bar", "Éclair"].map(SharedString::from);
        let mut typeahead = Typeahead::default();
        assert_eq!(typeahead.find("s", 10., &texts, None), Some(0));
        assert_eq!(typeahead.find("s", 10.1, &texts, Some(0)), Some(1));
        assert_eq!(typeahead.find("S", 10.2, &texts, Some(1)), Some(2));
        // A pause starts over, and more letters narrow it down.
        assert_eq!(typeahead.find("s", 11., &texts, None), Some(0));
        assert_eq!(typeahead.find("t", 11.1, &texts, Some(0)), Some(2));
        assert_eq!(typeahead.find("é", 12., &texts, None), Some(3));
        assert_eq!(typeahead.find("x", 13., &texts, None), None);
        assert_eq!(typeahead.find("x", 14., &[], None), None);
    }

    #[test]
    fn a_word_stays_on_the_option_it_matches() {
        let texts = ["Seven", "Six", "Seventy"].map(SharedString::from);
        let mut typeahead = Typeahead::default();
        assert_eq!(typeahead.find_option("s", 1., &texts, Some(1)), Some(2));
        assert_eq!(typeahead.find_option("e", 1.1, &texts, Some(2)), Some(2));
        assert_eq!(typeahead.find_option("x", 1.2, &texts, Some(2)), None);
        assert_eq!(typeahead.find_option("s", 2., &texts, Some(2)), Some(0));
        assert_eq!(typeahead.find_option(" ", 2.1, &texts, Some(0)), None);
        assert_eq!(typeahead.find_option("s", 3., &[], None), None);
    }

    #[test]
    fn a_space_only_continues_a_word() {
        let texts = ["Status bar", "Status line"].map(SharedString::from);
        let mut typeahead = Typeahead::default();
        assert_eq!(typeahead.find(" ", 1., &texts, None), None);
        for (i, c) in ["s", "t", "a", "t", "u", "s", " "].into_iter().enumerate() {
            assert!(
                typeahead
                    .find(c, 1. + i as f64 * 0.1, &texts, Some(1))
                    .is_some()
            );
        }
        assert_eq!(typeahead.find("l", 1.7, &texts, Some(0)), Some(1));
    }
}
