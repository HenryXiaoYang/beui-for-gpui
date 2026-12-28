//! beUI's `model.ts`. Lengths are in the units of its view box, which is [`WIDTH`] wide.

use crate::vector::{SvgPath, SvgPathBuilder};
use gpui::{Hsla, SharedString, rgb};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

pub(super) const WIDTH: f32 = 560.;
pub(super) const LEFT: f32 = 32.;
/// Room for the names at the end of the lines.
pub(super) const RIGHT: f32 = 100.;
const TOP: f32 = 28.;
const BOTTOM: f32 = 36.;
const ROW: f32 = 44.;
/// How far from the middle of a line the pointer still finds it.
pub(super) const REACH: f32 = 8.;

const COLORS: [u32; 6] = [0x0285f7, 0x0d9488, 0xf59e0b, 0x16a34a, 0xf43f5e, 0xa3a33a];

/// One line of a bump chart.
#[derive(Clone, Debug, PartialEq)]
pub struct BumpChartSeries {
    /// Tells it apart from the others. Keep it when the ranks change, and the line moves to them.
    pub id: SharedString,
    /// Shown at the end of the line, where more than 12 characters are cut to 11 and an ellipsis,
    /// in the legend and in the tooltips.
    pub name: SharedString,
    /// One for each period, from 1 for the best. `None` leaves a gap in the line.
    pub ranks: Vec<Option<u32>>,
    /// One of six colors in turn by default.
    pub color: Option<Hsla>,
}

impl BumpChartSeries {
    /// A line through `ranks`, one for each period of the chart in the same order, from 1 for the
    /// best. `None` and 0 leave a gap, ranks past the last period are ignored, and of series with
    /// the same `id` only the first shows.
    pub fn new<R: Into<Option<u32>>>(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        ranks: impl IntoIterator<Item = R>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            ranks: ranks.into_iter().map(Into::into).collect(),
            color: None,
        }
    }

    /// Colors the line, its dots and its name. By default it is one of six colors, by the place of
    /// the series in the chart.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}

pub(super) struct Row {
    pub id: SharedString,
    pub name: SharedString,
    pub ranks: Vec<Option<u32>>,
    pub color: Hsla,
}

/// A period by its name, and by how many before it have the same.
pub(super) type Period = (SharedString, usize);

pub(super) struct Rankings {
    pub rows: Vec<Row>,
    pub periods: Rc<[SharedString]>,
    pub keys: Rc<[Period]>,
    /// Every rank that occurs, from the best.
    pub ranks: Vec<u32>,
    pub height: f32,
}

impl Rankings {
    /// The first of repeated ids wins, and a rank of 0 is none.
    pub fn new(series: Vec<BumpChartSeries>, periods: Rc<[SharedString]>) -> Self {
        let mut seen = HashSet::new();
        let series = series
            .into_iter()
            .filter(|series| seen.insert(series.id.clone()));
        let row = |(index, mut series): (usize, BumpChartSeries)| {
            series.ranks.resize(periods.len(), None);
            let ranks = series.ranks.into_iter();
            Row {
                id: series.id,
                name: series.name,
                ranks: ranks.map(|rank| rank.filter(|rank| *rank > 0)).collect(),
                color: series
                    .color
                    .unwrap_or_else(|| rgb(COLORS[index % COLORS.len()]).into()),
            }
        };
        let rows: Vec<Row> = series.enumerate().map(row).collect();
        let mut ranks: Vec<u32> = (rows.iter())
            .flat_map(|row| row.ranks.iter().copied().flatten())
            .collect();
        ranks.sort_unstable();
        ranks.dedup();
        let mut names = HashMap::new();
        let key = |name: &SharedString| {
            let before = names.entry(name.clone()).or_insert(0);
            *before += 1;
            (name.clone(), *before - 1)
        };
        let mut this = Self {
            rows,
            keys: periods.iter().map(key).collect(),
            periods,
            ranks,
            height: 0.,
        };
        this.height = TOP + this.plot_height() + BOTTOM;
        this
    }

    fn last_rank(&self) -> u32 {
        self.ranks.last().copied().unwrap_or(1)
    }

    /// Ranks keep their distances, also skipped ones, until there are too many for that.
    fn plot_height(&self) -> f32 {
        (self.last_rank() - 1).clamp(1, 8) as f32 * ROW
    }

    pub fn x(&self, period: usize) -> f32 {
        let (left, right) = (LEFT, WIDTH - RIGHT);
        match self.periods.len() {
            0 | 1 => (left + right) / 2.,
            count => left + period as f32 / (count - 1) as f32 * (right - left),
        }
    }

    pub fn y(&self, rank: u32) -> f32 {
        match self.last_rank() {
            1 => TOP + self.plot_height() / 2.,
            last => {
                let along = f64::from(rank - 1) / f64::from(last - 1);
                TOP + along as f32 * self.plot_height()
            }
        }
    }
}

/// The two ends of every stretch without a gap from one period to the next.
fn steps(points: &[Option<[f32; 2]>]) -> impl Iterator<Item = [[f32; 2]; 2]> {
    points
        .windows(2)
        .filter_map(|pair| Some([pair[0]?, pair[1]?]))
}

/// The line through `points`, which leaves and reaches every rank level. Leaves out what is not
/// between the two ends of `seen`.
pub(super) fn path(points: &[Option<[f32; 2]>], scale: f32, seen: (f32, f32)) -> SvgPath {
    let at = |[x, y]: [f32; 2]| [x * scale, y * scale];
    let mut path: SvgPathBuilder = SvgPath::builder();
    let mut end = None;
    for [from, to] in steps(points) {
        if from[0].max(to[0]) < seen.0 || from[0].min(to[0]) > seen.1 {
            continue;
        }
        if end != Some(from) {
            let [x, y] = at(from);
            path = path.move_to(x, y);
        }
        let middle = (from[0] + to[0]) / 2.;
        path = path.cubic_to(at([middle, from[1]]), at([middle, to[1]]), at(to));
        end = Some(to);
    }
    path.build()
}

/// Whether `at` is on the line through `points`, or right next to it.
pub(super) fn touches(points: &[Option<[f32; 2]>], at: [f32; 2]) -> bool {
    const PARTS: usize = 24;
    let near = |[ax, ay]: [f32; 2], [bx, by]: [f32; 2]| {
        let (dx, dy) = (bx - ax, by - ay);
        let length = dx * dx + dy * dy;
        let along = if length > 0. {
            (((at[0] - ax) * dx + (at[1] - ay) * dy) / length).clamp(0., 1.)
        } else {
            0.
        };
        (ax + dx * along - at[0]).hypot(ay + dy * along - at[1]) <= REACH
    };
    steps(points)
        .filter(|[from, to]| at[0] >= from[0] - REACH && at[0] <= to[0] + REACH)
        .any(|[from, to]| {
            let point = |part: usize| {
                let t = part as f32 / PARTS as f32;
                let s = 1. - t;
                // Its handles are in the middle, level with the ends.
                let x = from[0] + (to[0] - from[0]) * (1.5 * s * t + t * t * t);
                let rise = t * t * (3. - 2. * t);
                [x, from[1] + (to[1] - from[1]) * rise]
            };
            (0..PARTS).any(|part| near(point(part), point(part + 1)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rankings(ranks: &[&[Option<u32>]], periods: usize) -> Rankings {
        let series = ranks.iter().enumerate().map(|(i, ranks)| {
            let id = i.to_string();
            BumpChartSeries::new(id.clone(), id, ranks.iter().copied())
        });
        let periods = (0..periods).map(|i| i.to_string().into()).collect();
        Rankings::new(series.collect(), periods)
    }

    #[test]
    fn ranks_keep_their_distances() {
        let chart = rankings(&[&[Some(1), Some(3)], &[Some(0), None, Some(9)]], 2);
        assert_eq!(chart.ranks, [1, 3]);
        assert_eq!(chart.height, 28. + 2. * 44. + 36.);
        assert_eq!((chart.y(1), chart.y(2), chart.y(3)), (28., 72., 116.));
        assert_eq!((chart.x(0), chart.x(1)), (32., 460.));
        // The rank past the last period is left out.
        assert_eq!(chart.rows[1].ranks, [None, None]);
        // Many ranks share the height of nine.
        assert_eq!(
            rankings(&[&[Some(4_000_000_000)]], 1).height,
            28. + 352. + 36.
        );
        let one = rankings(&[&[Some(1)]], 1);
        assert_eq!((one.x(0), one.y(1)), (246., 50.));
    }

    #[test]
    fn the_pointer_finds_the_line() {
        let points = [Some([0., 0.]), Some([100., 40.]), None, Some([300., 40.])];
        assert!(touches(&points, [50., 20.]));
        assert!(touches(&points, [5., 7.]) && !touches(&points, [5., 12.]));
        assert!(touches(&points, [95., 36.]) && !touches(&points, [30., 40.]));
        assert!(!touches(&points, [200., 40.]) && !touches(&points, [300., 40.]));
        assert!(path(&points, 2., (0., 300.)).length() > 200.);
        assert_eq!(path(&points[2..], 1., (0., 300.)).length(), 0.);
        assert_eq!(path(&points, 1., (120., 300.)).length(), 0.);
    }
}
