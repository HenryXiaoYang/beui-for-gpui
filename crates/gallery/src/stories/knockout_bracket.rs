use beui::{
    knockout_bracket::{KnockoutBracket, Match, MatchSide, MatchStatus, Round, Team, Winner},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let side = |name: &'static str, code: &'static str| MatchSide::new(Team::new(name).code(code));
    let rounds = [
        Round::new(
            "Round of 32",
            [
                Match::new(
                    "r32-1",
                    side("South Africa", "za").score(0),
                    side("Canada", "ca").score(1),
                )
                .date("Mon, 29 Jun")
                .winner(Winner::Away),
                Match::new(
                    "r32-2",
                    side("Netherlands", "nl").score(1).penalties(2),
                    side("Morocco", "ma").score(1).penalties(3),
                )
                .date("Tue, 30 Jun")
                .winner(Winner::Away),
                Match::new(
                    "r32-3",
                    side("Germany", "de").score(1).penalties(3),
                    side("Paraguay", "py").score(1).penalties(4),
                )
                .date("Tue, 30 Jun")
                .winner(Winner::Away),
                Match::new(
                    "r32-4",
                    side("France", "fr").score(3),
                    side("Sweden", "se").score(0),
                )
                .date("Wed, 1 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-5",
                    side("Belgium", "be").score(3),
                    side("Senegal", "sn").score(2),
                )
                .date("Thu, 2 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-6",
                    side("USA", "us").score(2),
                    side("Bosnia and Herzegovina", "ba").score(0),
                )
                .date("Thu, 2 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-7",
                    side("Spain", "es").score(3),
                    side("Austria", "at").score(0),
                )
                .date("Fri, 3 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-8",
                    side("Portugal", "pt").score(2),
                    side("Croatia", "hr").score(1),
                )
                .date("Fri, 3 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-9",
                    side("Brazil", "br").score(2),
                    side("Japan", "jp").score(1),
                )
                .date("Mon, 29 Jun")
                .winner(Winner::Home),
                Match::new(
                    "r32-10",
                    side("Côte d'Ivoire", "ci").score(1),
                    side("Norway", "no").score(2),
                )
                .date("Tue, 30 Jun")
                .winner(Winner::Away),
                Match::new(
                    "r32-11",
                    side("Mexico", "mx").score(2),
                    side("Ecuador", "ec").score(0),
                )
                .date("Wed, 1 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-12",
                    side("England", "gb-eng").score(2),
                    side("DR Congo", "cd").score(1),
                )
                .date("Wed, 1 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-13",
                    side("Switzerland", "ch").score(2),
                    side("Algeria", "dz").score(0),
                )
                .date("Fri, 3 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-14",
                    side("Colombia", "co").score(1),
                    side("Ghana", "gh").score(0),
                )
                .date("Sat, 4 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r32-15",
                    side("Australia", "au").score(1).penalties(2),
                    side("Egypt", "eg").score(1).penalties(4),
                )
                .date("Fri, 3 Jul")
                .winner(Winner::Away),
                Match::new(
                    "r32-16",
                    side("Argentina", "ar").score(3),
                    side("Cabo Verde", "cv").score(2),
                )
                .date("Sat, 4 Jul")
                .winner(Winner::Home),
            ],
        ),
        Round::new(
            "Round of 16",
            [
                Match::new(
                    "r16-1",
                    side("Canada", "ca").score(0),
                    side("Morocco", "ma").score(3),
                )
                .date("Sat, 4 Jul")
                .winner(Winner::Away),
                Match::new(
                    "r16-2",
                    side("Paraguay", "py").score(0),
                    side("France", "fr").score(1),
                )
                .date("Sun, 5 Jul")
                .winner(Winner::Away),
                Match::new(
                    "r16-3",
                    side("USA", "us").score(1),
                    side("Belgium", "be").score(4),
                )
                .date("Mon, 6 Jul")
                .winner(Winner::Away),
                Match::new(
                    "r16-4",
                    side("Portugal", "pt").score(0),
                    side("Spain", "es").score(1),
                )
                .date("Mon, 6 Jul")
                .winner(Winner::Away),
                Match::new(
                    "r16-5",
                    side("Brazil", "br").score(1),
                    side("Norway", "no").score(2),
                )
                .date("Mon, 6 Jul")
                .winner(Winner::Away),
                Match::new(
                    "r16-6",
                    side("Mexico", "mx").score(2),
                    side("England", "gb-eng").score(3),
                )
                .date("Mon, 6 Jul")
                .winner(Winner::Away),
                Match::new(
                    "r16-7",
                    side("Switzerland", "ch").score(0).penalties(4),
                    side("Colombia", "co").score(0).penalties(3),
                )
                .date("Tue, 7 Jul")
                .winner(Winner::Home),
                Match::new(
                    "r16-8",
                    side("Argentina", "ar").score(3),
                    side("Egypt", "eg").score(2),
                )
                .date("Tue, 7 Jul")
                .winner(Winner::Home),
            ],
        ),
        Round::new(
            "Quarter-finals",
            [
                Match::new(
                    "qf-1",
                    side("France", "fr").score(2),
                    side("Morocco", "ma").score(0),
                )
                .date("Fri, 10 Jul")
                .time("4:00 am")
                .winner(Winner::Home),
                Match::new(
                    "qf-2",
                    side("Spain", "es").score(2),
                    side("Belgium", "be").score(1),
                )
                .date("Sat, 11 Jul")
                .time("3:00 am")
                .winner(Winner::Home),
                Match::new(
                    "qf-3",
                    side("Norway", "no").score(1),
                    side("England", "gb-eng").score(2),
                )
                .date("Today")
                .winner(Winner::Away),
                Match::new(
                    "qf-4",
                    side("Argentina", "ar").score(3),
                    side("Switzerland", "ch").score(1),
                )
                .date("Today")
                .winner(Winner::Home),
            ],
        ),
        Round::new(
            "Semi-finals",
            [
                Match::new("sf-1", side("France", "fr"), side("Spain", "es"))
                    .date("Wed, 15 Jul")
                    .time("4:00 am")
                    .status(MatchStatus::Upcoming),
                Match::new("sf-2", side("England", "gb-eng"), side("Argentina", "ar"))
                    .date("Thu, 16 Jul")
                    .time("3:00 am")
                    .status(MatchStatus::Upcoming),
            ],
        ),
        Round::new(
            "Final",
            [Match::new("f-1", MatchSide::tbd(), MatchSide::tbd())
                .date("Mon, 20 Jul")
                .time("3:00 am")
                .status(MatchStatus::Upcoming)],
        ),
    ];
    let third = Match::new("tp-1", MatchSide::tbd(), MatchSide::tbd())
        .date("Sun, 19 Jul")
        .time("3:00 am")
        .status(MatchStatus::Upcoming);
    div()
        .w_full()
        .py_8()
        .child(
            KnockoutBracket::new("bracket")
                .rounds(rounds)
                .third_place(third),
        )
        .into_any_element()
}
