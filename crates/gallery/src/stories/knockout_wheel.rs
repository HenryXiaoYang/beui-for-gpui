use beui::{
    knockout_bracket::{KnockoutWheel, Match, MatchSide, Round, Team, Winner},
    prelude::*,
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    let side = |name: &'static str, code: &'static str| MatchSide::new(Team::new(name).code(code));
    let rounds = [
        Round::new(
            "Round of 32",
            [
                Match::new(
                    "w-r32-1",
                    side("Spain", "es").score(3),
                    side("Costa Rica", "cr").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-2",
                    side("Japan", "jp").score(2),
                    side("Serbia", "rs").score(1),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-3",
                    side("Netherlands", "nl").score(2),
                    side("Ecuador", "ec").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-4",
                    side("Ghana", "gh").score(2),
                    side("Portugal", "pt").score(3),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r32-5",
                    side("England", "gb-eng").score(4),
                    side("Wales", "gb-wls").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-6",
                    side("Canada", "ca").score(0),
                    side("Uruguay", "uy").score(2),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r32-7",
                    side("Croatia", "hr").score(1),
                    side("Denmark", "dk").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-8",
                    side("Brazil", "br").score(3),
                    side("Cameroon", "cm").score(1),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-9",
                    side("France", "fr").score(2),
                    side("Poland", "pl").score(1),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-10",
                    side("Senegal", "sn").score(0),
                    side("Morocco", "ma").score(1),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r32-11",
                    side("Belgium", "be").score(2),
                    side("Tunisia", "tn").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-12",
                    side("Switzerland", "ch").score(1),
                    side("Italy", "it").score(3),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r32-13",
                    side("Argentina", "ar").score(2),
                    side("Peru", "pe").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-14",
                    side("Qatar", "qa").score(0),
                    side("Mexico", "mx").score(1),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r32-15",
                    side("Germany", "de").score(4),
                    side("Sweden", "se").score(2),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r32-16",
                    side("Austria", "at").score(1),
                    side("Norway", "no").score(2),
                )
                .winner(Winner::Away),
            ],
        ),
        Round::new(
            "Round of 16",
            [
                Match::new(
                    "w-r16-1",
                    side("Spain", "es").score(2),
                    side("Japan", "jp").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r16-2",
                    side("Netherlands", "nl").score(1),
                    side("Portugal", "pt").score(3),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r16-3",
                    side("England", "gb-eng").score(2),
                    side("Uruguay", "uy").score(1),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r16-4",
                    side("Croatia", "hr").score(0),
                    side("Brazil", "br").score(1),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r16-5",
                    side("France", "fr").score(3),
                    side("Morocco", "ma").score(1),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r16-6",
                    side("Belgium", "be").score(1),
                    side("Italy", "it").score(2),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-r16-7",
                    side("Argentina", "ar").score(2),
                    side("Mexico", "mx").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-r16-8",
                    side("Germany", "de").score(1).penalties(4),
                    side("Norway", "no").score(1).penalties(2),
                )
                .winner(Winner::Home),
            ],
        ),
        Round::new(
            "Quarter-finals",
            [
                Match::new(
                    "w-qf-1",
                    side("Spain", "es").score(1),
                    side("Portugal", "pt").score(0),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-qf-2",
                    side("England", "gb-eng").score(2),
                    side("Brazil", "br").score(3),
                )
                .winner(Winner::Away),
                Match::new(
                    "w-qf-3",
                    side("France", "fr").score(2),
                    side("Italy", "it").score(1),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-qf-4",
                    side("Argentina", "ar").score(3),
                    side("Germany", "de").score(1),
                )
                .winner(Winner::Home),
            ],
        ),
        Round::new(
            "Semi-finals",
            [
                Match::new(
                    "w-sf-1",
                    side("Spain", "es").score(2),
                    side("Brazil", "br").score(1),
                )
                .winner(Winner::Home),
                Match::new(
                    "w-sf-2",
                    side("France", "fr").score(0).penalties(3),
                    side("Argentina", "ar").score(0).penalties(4),
                )
                .winner(Winner::Away),
            ],
        ),
        Round::new(
            "Final",
            [Match::new(
                "w-f-1",
                side("Spain", "es").score(2),
                side("Argentina", "ar").score(1),
            )
            .winner(Winner::Home)],
        ),
    ];
    div()
        .w_full()
        .py_8()
        .child(KnockoutWheel::new("wheel").rounds(rounds))
        .into_any_element()
}
