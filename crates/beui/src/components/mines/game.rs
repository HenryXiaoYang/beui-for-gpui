//! The rules, without any drawing.

/// What was under a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinesTile {
    /// Nothing dangerous. It raises the multiplier.
    Gem,
    /// A mine, which ends the round.
    Mine,
}

/// The fair payout after `gems` safe picks on a board of `tiles` with `mines`: the inverse of the
/// chance of picking that many gems in a row. Always finite: at least one tile counts as safe, and
/// no more gems than there are.
///
/// ```
/// # use beui::mines::mines_multiplier;
/// assert_eq!(mines_multiplier(4, 2, 2), 6.);
/// ```
pub fn mines_multiplier(tiles: usize, mines: usize, gems: usize) -> f64 {
    let mines = mines.min(tiles.saturating_sub(1));
    let gems = gems.min(tiles - mines);
    (0..gems).fold(1., |multiplier, i| {
        multiplier * ((tiles - i) as f64 / (tiles - mines - i) as f64)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Idle,
    Playing,
    Busted,
    Cashed,
}

/// Seconds a revealed icon takes, and how much later each ring around the last pick starts.
pub(super) const ICON_SECONDS: f32 = 0.3;
pub(super) const RIPPLE_STEP: f32 = 0.025;
/// Seconds the pulse of a cash out takes on a gem, and how much later each next one starts.
pub(super) const PULSE_SECONDS: f32 = 0.35;
pub(super) const PULSE_STEP: f32 = 0.04;

#[derive(Clone, Debug)]
pub(super) struct Game {
    pub size: usize,
    pub phase: Phase,
    /// Empty until a round starts.
    mines: Vec<usize>,
    /// In the order they were picked.
    pub picked: Vec<usize>,
}

impl Game {
    pub fn new(size: usize) -> Self {
        Self {
            size,
            phase: Phase::Idle,
            mines: Vec::new(),
            picked: Vec::new(),
        }
    }

    /// Starts a round with `mines`, unless they leave nothing to find or to fear.
    pub fn start(&mut self, mut mines: Vec<usize>) -> bool {
        mines.sort_unstable();
        mines.dedup();
        mines.retain(|tile| *tile < self.tiles());
        if mines.is_empty() || mines.len() == self.tiles() {
            return false;
        }
        self.mines = mines;
        self.picked.clear();
        self.phase = Phase::Playing;
        true
    }

    pub fn tiles(&self) -> usize {
        self.size * self.size
    }

    pub fn is_mine(&self, tile: usize) -> bool {
        self.mines.contains(&tile)
    }

    pub fn mine_count(&self) -> usize {
        self.mines.len()
    }

    pub fn gems(&self) -> usize {
        (self.picked.iter())
            .filter(|tile| !self.is_mine(**tile))
            .count()
    }

    pub fn multiplier(&self) -> f64 {
        mines_multiplier(self.tiles(), self.mine_count(), self.gems())
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Busted | Phase::Cashed)
    }

    pub fn is_cleared(&self) -> bool {
        self.gems() == self.tiles() - self.mine_count()
    }

    /// Turns a tile over, if a round is on and it isn't yet.
    pub fn pick(&mut self, tile: usize) -> Option<MinesTile> {
        if self.phase != Phase::Playing || tile >= self.tiles() || self.picked.contains(&tile) {
            return None;
        }
        self.picked.push(tile);
        Some(if self.is_mine(tile) {
            self.phase = Phase::Busted;
            MinesTile::Mine
        } else {
            MinesTile::Gem
        })
    }

    /// Ends the round and returns what it pays, if there is a gem to be paid for.
    pub fn cash_out(&mut self) -> Option<f64> {
        if self.phase != Phase::Playing || self.gems() == 0 {
            return None;
        }
        self.phase = Phase::Cashed;
        Some(self.multiplier())
    }

    /// When a tile was picked, counted from 0.
    pub fn order(&self, tile: usize) -> Option<usize> {
        self.picked.iter().position(|picked| *picked == tile)
    }

    /// Rings between a tile and the last pick: 0 for that tile, 1 for its neighbours.
    pub fn ring(&self, tile: usize) -> usize {
        let from = self.picked.last().copied().unwrap_or(self.tiles() / 2);
        let (row, column) = (tile / self.size, tile % self.size);
        (row.abs_diff(from / self.size)).max(column.abs_diff(from % self.size))
    }

    /// How long the board takes to reveal the other tiles and to celebrate the picked ones.
    pub fn closing_seconds(&self, reduce: bool) -> f32 {
        (0..self.tiles())
            .map(|tile| match self.order(tile) {
                None => self.ring(tile) as f32 * RIPPLE_STEP + ICON_SECONDS,
                Some(order) if self.phase == Phase::Cashed && !reduce => {
                    order as f32 * PULSE_STEP + PULSE_SECONDS
                }
                Some(_) => 0.,
            })
            .fold(0., f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payouts_are_fair_and_finite() {
        assert_eq!(mines_multiplier(25, 3, 0), 1.);
        assert!((mines_multiplier(25, 3, 1) - 25. / 22.).abs() < 1e-12);
        assert!((mines_multiplier(25, 3, 22) - 2300.).abs() < 1e-6);
        assert_eq!(mines_multiplier(25, 3, 99), mines_multiplier(25, 3, 22));
        assert_eq!(mines_multiplier(4, 9, 1), 4.);
    }

    #[test]
    fn a_mine_ends_the_round() {
        let mut game = Game::new(2);
        assert_eq!(game.pick(0), None);
        for unplayable in [vec![], vec![4], vec![0, 1, 2, 3, 3]] {
            assert!(!game.start(unplayable));
        }
        assert!(game.start(vec![3, 9, 3]));
        assert_eq!(game.mine_count(), 1);
        assert_eq!(game.cash_out(), None);
        assert_eq!(game.pick(0), Some(MinesTile::Gem));
        assert_eq!(game.pick(0), None);
        assert_eq!(game.pick(9), None);
        assert_eq!(game.pick(3), Some(MinesTile::Mine));
        assert_eq!((game.phase, game.gems()), (Phase::Busted, 1));
        assert_eq!(game.cash_out(), None);
        // The ring around the mine, and no pulse.
        assert!((game.closing_seconds(false) - 0.325).abs() < 1e-6);
    }

    #[test]
    fn finding_every_gem_pays() {
        let mut game = Game::new(2);
        game.start(vec![1, 2]);
        game.pick(0);
        assert!(!game.is_cleared());
        game.pick(3);
        assert!(game.is_cleared());
        assert_eq!(game.cash_out(), Some(6.));
        assert_eq!(game.order(3), Some(1));
        assert!((game.closing_seconds(false) - 0.39).abs() < 1e-6);
    }
}
