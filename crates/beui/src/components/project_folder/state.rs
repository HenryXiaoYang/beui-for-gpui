//! Whether the folder is open, whether its overlay shows, and the way between them.

use super::cards::Pose;
use gpui::SharedString;

#[derive(Default)]
pub(super) struct State {
    /// What an uncontrolled folder shows.
    pub open: bool,
    pub expanded: bool,
    /// Closed by the folder itself, and the cards aren't back yet.
    pub closing: bool,
    hovered: bool,
    focused: bool,
    /// It is focused in a way that opens it.
    held: bool,
    /// Focus is on its way back, which doesn't open the folder.
    pub restoring: bool,
    /// How often the overlay came up from nothing.
    pub overlays: usize,
    pub overlay: bool,
    /// How often the cards were put into the folder anew.
    pub mounts: usize,
    pub trip: Trip,
    /// Where each card shows, by its id.
    pub cards: Vec<(SharedString, Card)>,
}

/// One way of all cards between the folder and the overlay.
#[derive(Default)]
pub(super) struct Trip {
    pub count: usize,
    /// Into the overlay.
    pub out: bool,
    /// How far the fan was open when it began, once that is known.
    pub fan: Option<f32>,
    /// They have arrived, or never left.
    pub done: bool,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Card {
    /// Where it was when the trip began, and where it shows now.
    pub from: Option<Pose>,
    pub at: Option<Pose>,
    /// Its place in the overlay.
    pub place: Option<Pose>,
}

impl State {
    pub fn new(open: bool, expanded: bool) -> Self {
        Self {
            open,
            expanded,
            trip: Trip {
                out: expanded,
                done: true,
                ..Trip::default()
            },
            ..Self::default()
        }
    }

    /// Takes over whether the overlay is wanted. Returns whether it is there.
    pub fn show(&mut self, expanded: bool) -> bool {
        if expanded != self.trip.out {
            if !expanded && self.trip.done {
                // They were taken out of the folder.
                self.mounts += 1;
            }
            self.trip = Trip {
                count: self.trip.count + 1,
                out: expanded,
                fan: None,
                done: false,
            };
            for (_, card) in &mut self.cards {
                card.from = card.at;
            }
        }
        let overlay = expanded || self.closing;
        if overlay && !self.overlay {
            self.overlays += 1;
        }
        self.overlay = overlay;
        overlay
    }

    /// Notes what the pointer and the focus do. Returns whether the folder is to open or close.
    pub fn notice(&mut self, hovered: bool, focused: bool, expanded: bool) -> Option<bool> {
        let away = !expanded && !self.closing;
        let mut open = None;
        if hovered != self.hovered {
            self.hovered = hovered;
            if hovered || away {
                open = Some(hovered || self.held);
            }
        }
        if focused != self.focused {
            self.focused = focused;
            let restored = std::mem::take(&mut self.restoring);
            self.held = focused && !restored;
            if self.held || !focused && away {
                open = Some(self.held || self.hovered);
            }
        }
        open
    }

    pub fn card(&mut self, id: &SharedString) -> &mut Card {
        let at = match self.cards.iter().position(|(other, _)| other == id) {
            Some(at) => at,
            None => {
                self.cards.push((id.clone(), Card::default()));
                self.cards.len() - 1
            }
        };
        &mut self.cards[at].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_and_focus_hold_it_open_together() {
        let mut state = State::new(false, false);
        assert_eq!(state.notice(false, false, false), None);
        assert_eq!(state.notice(true, false, false), Some(true));
        assert_eq!(state.notice(true, true, false), Some(true));
        assert_eq!(
            state.notice(false, true, false),
            Some(true),
            "still focused"
        );
        assert_eq!(state.notice(false, true, false), None);
        assert_eq!(state.notice(false, false, false), Some(false));
        // The overlay takes both away and leaves it open.
        state.notice(true, true, false);
        assert_eq!(state.notice(false, false, true), None);
    }

    #[test]
    fn focus_that_is_given_back_does_not_open_it() {
        let mut state = State::new(false, false);
        state.restoring = true;
        assert_eq!(state.notice(false, true, false), None);
        assert_eq!(state.notice(false, false, false), Some(false));
        assert_eq!(state.notice(false, true, false), Some(true));
    }

    #[test]
    fn a_trip_begins_where_the_cards_show() {
        let id: SharedString = "a".into();
        let pose = |x| Pose {
            center: [x, 0.],
            ..Pose::default()
        };
        let mut state = State::new(false, false);
        state.card(&id).at = Some(pose(1.));
        assert!(!state.show(false));
        assert!(state.show(true));
        assert_eq!((state.trip.count, state.mounts, state.overlays), (1, 0, 1));
        assert_eq!(state.card(&id).from, Some(pose(1.)));
        // Back before they arrived: they never left the folder.
        state.card(&id).at = Some(pose(2.));
        state.closing = true;
        assert!(state.show(false));
        assert_eq!((state.trip.count, state.mounts), (2, 0));
        assert_eq!(state.card(&id).from, Some(pose(2.)));
        state.show(true);
        state.trip.done = true;
        state.show(false);
        assert_eq!((state.mounts, state.overlays), (1, 1));
        state.closing = false;
        assert!(!state.show(false));
    }
}
