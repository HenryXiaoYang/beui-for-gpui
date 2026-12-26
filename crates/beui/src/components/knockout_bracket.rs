//! Fixtures: a knockout tournament as a [bracket](KnockoutBracket) or as a [wheel](KnockoutWheel).
//! Both take the same rounds.

mod bracket;
mod wheel;

use crate::prelude::*;
use gpui::ImageSource;

pub use bracket::{KnockoutBracket, KnockoutBracketLabels};
pub use wheel::{KnockoutWheel, KnockoutWheelLabels};

/// Who plays, with a logo, a flag, or their initials.
///
/// Pictures given by URL, which the flags are too, need an HTTP client in the app
/// (`cx.set_http_client`). Without one, or if a picture can't be loaded, the initials stand in.
#[derive(Clone)]
pub struct Team {
    name: SharedString,
    logo: Option<ImageSource>,
    code: Option<SharedString>,
}

impl Team {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            logo: None,
            code: None,
        }
    }

    /// Any square picture, from a URL, a file, an asset or memory. It wins over the
    /// [`code`](Self::code), and is drawn as it is, so it has to be readable on both themes.
    pub fn logo(mut self, logo: impl Into<ImageSource>) -> Self {
        self.logo = Some(logo.into());
        self
    }

    /// Shows a country's flag, loaded from flagcdn.com. `code` is its ISO 3166-1 alpha-2 code in
    /// lower case. England is `gb-eng`.
    pub fn code(mut self, code: impl Into<SharedString>) -> Self {
        self.code = Some(code.into());
        self
    }

    fn picture(&self) -> Option<ImageSource> {
        let flag = |code: &SharedString| format!("https://flagcdn.com/w80/{code}.png").into();
        self.logo.clone().or_else(|| self.code.as_ref().map(flag))
    }

    /// Of the first two words.
    fn initials(&self) -> String {
        let words = self.name.split_whitespace().take(2);
        let first = words.filter_map(|word| word.chars().next());
        first.flat_map(char::to_uppercase).collect()
    }
}

/// One of the two sides of a [`Match`].
#[derive(Clone, Default)]
pub struct MatchSide {
    team: Option<Team>,
    score: Option<f64>,
    penalties: Option<f64>,
}

impl MatchSide {
    pub fn new(team: Team) -> Self {
        Self {
            team: Some(team),
            ..Self::default()
        }
    }

    /// A place that isn't decided yet.
    pub fn tbd() -> Self {
        Self::default()
    }

    /// Goals or points. Leave it out for a match that hasn't been played.
    pub fn score(mut self, score: impl Into<f64>) -> Self {
        self.score = Some(score.into());
        self
    }

    /// Goals in the shootout. Set them on both sides.
    pub fn penalties(mut self, penalties: impl Into<f64>) -> Self {
        self.penalties = Some(penalties.into());
        self
    }

    fn name<'a>(&'a self, tbd: &'a SharedString) -> &'a SharedString {
        self.team.as_ref().map_or(tbd, |team| &team.name)
    }
}

/// Which side of a [`Match`] won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner {
    Home,
    Away,
}

/// How far a [`Match`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchStatus {
    Upcoming,
    Finished,
}

/// Two sides playing each other.
#[derive(Clone)]
pub struct Match {
    id: SharedString,
    home: MatchSide,
    away: MatchSide,
    date: Option<SharedString>,
    time: Option<SharedString>,
    status: Option<MatchStatus>,
    winner: Option<Winner>,
    badge: Option<SharedString>,
}

impl Match {
    /// `id` has to be unique in the tournament. `home` is the upper row of the bracket's card, and
    /// comes from the first of the two matches that lead here.
    pub fn new(id: impl Into<SharedString>, home: MatchSide, away: MatchSide) -> Self {
        Self {
            id: id.into(),
            home,
            away,
            date: None,
            time: None,
            status: None,
            winner: None,
            badge: None,
        }
    }

    /// The day, already formatted.
    pub fn date(mut self, date: impl Into<SharedString>) -> Self {
        self.date = Some(date.into());
        self
    }

    /// The time, already formatted, which comes after the date.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// Without one, a match is finished once it has a winner.
    pub fn status(mut self, status: MatchStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Marks this side, dims the other one, and takes it on in the wheel.
    pub fn winner(mut self, winner: Winner) -> Self {
        self.winner = Some(winner);
        self
    }

    /// Says how it ended in place of "FT", such as "AET" or "Forfeit".
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    fn finished(&self) -> bool {
        self.status.map_or(self.winner.is_some(), |status| {
            status == MatchStatus::Finished
        })
    }

    fn side(&self, side: Winner) -> &MatchSide {
        match side {
            Winner::Home => &self.home,
            Winner::Away => &self.away,
        }
    }

    fn winning_team(&self) -> Option<&Team> {
        self.side(self.winner?).team.as_ref()
    }
}

/// The matches that are played at the same stage, from the top of the bracket down.
#[derive(Clone)]
pub struct Round {
    name: SharedString,
    matches: Vec<Match>,
}

impl Round {
    pub fn new(name: impl Into<SharedString>, matches: impl IntoIterator<Item = Match>) -> Self {
        Self {
            name: name.into(),
            matches: matches.into_iter().collect(),
        }
    }
}

/// `template` with each `{key}` filled in. Values are not searched for further keys.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut filled = String::new();
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        filled.push_str(&rest[..at]);
        rest = &rest[at..];
        let known = values.iter().find_map(|(key, value)| {
            let after = rest[1..].strip_prefix(key)?.strip_prefix('}')?;
            Some((*value, after))
        });
        let (value, after) = known.unwrap_or(rest.split_at(1));
        filled.push_str(value);
        rest = after;
    }
    filled + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_are_of_two_words() {
        for (name, initials) in [
            ("Real Madrid", "RM"),
            ("  bosnia  and Herzegovina", "BA"),
            ("T1", "T"),
            ("\u{1f98a} fox", "\u{1f98a}F"),
            ("", ""),
        ] {
            assert_eq!(Team::new(name).initials(), initials);
        }
    }

    #[test]
    fn fills_templates_once() {
        let values = [("a", "{b}"), ("b", "2")];
        assert_eq!(fill("{a} and {b}, {c} {", &values), "{b} and 2, {c} {");
        assert_eq!(fill("é{b}é", &values), "é2é");
    }

    #[test]
    fn a_winner_finishes_a_match_unless_its_status_says_otherwise() {
        let game = Match::new("m", MatchSide::tbd(), MatchSide::tbd());
        assert!(!game.finished());
        assert!(game.clone().winner(Winner::Home).finished());
        assert!(game.clone().status(MatchStatus::Finished).finished());
        let game = game.winner(Winner::Away).status(MatchStatus::Upcoming);
        assert!(!game.finished());
    }
}
