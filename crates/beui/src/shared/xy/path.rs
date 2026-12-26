//! beUI's `path.ts`: lines and areas through points, with a gap where a value is missing.

use crate::vector::{Placement, Stroke, SvgPath, SvgPathBuilder};
use gpui::{Hsla, LineJoin, Window, linear_color_stop, linear_gradient};

/// How the points of a line are joined.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum XYCurve {
    /// Smooth, without peaks or troughs that the data doesn't have.
    #[default]
    Monotone,
    /// Straight from point to point.
    Linear,
    /// Level, with a jump halfway between two points.
    Step,
}

pub(crate) type PathPoint = Option<[f32; 2]>;

/// What fills the space below a line.
#[derive(Clone, Copy)]
pub(crate) struct Area {
    /// Where every run is closed. A lone point has no area.
    pub baseline: f32,
    /// How opaque the line's color is at the top. It fades out towards the bottom.
    pub strength: f32,
}

/// Paints a line with round ends, over its area.
pub(crate) fn paint_line(
    points: &[PathPoint],
    curve: XYCurve,
    width: f32,
    color: Hsla,
    area: Option<Area>,
    at: Placement,
    window: &mut Window,
) {
    let mut stroke = Stroke::round(width);
    let runs = runs(points).map(|run| match thinned(&run) {
        Some(run) => {
            // Round joins this close don't show, and take most of the time.
            stroke.join = LineJoin::Bevel;
            (run, XYCurve::Linear)
        }
        None => (run, curve),
    });
    let runs: Vec<_> = runs.collect();
    if let Some(Area { baseline, strength }) = area {
        let fade = linear_gradient(
            180.,
            linear_color_stop(color.opacity(strength), 0.),
            linear_color_stop(color.opacity(0.), 1.),
        );
        area_path(&runs, baseline).fill(at, fade, window);
    }
    let line = runs.iter().fold(SvgPath::builder(), |path, (run, curve)| {
        segment(path, run, *curve)
    });
    line.build().stroke(stroke, at, color, window);
}

pub(crate) fn line_path(points: &[PathPoint], curve: XYCurve) -> SvgPath {
    runs(points)
        .fold(SvgPath::builder(), |path, run| segment(path, &run, curve))
        .build()
}

type Run = (Vec<[f32; 2]>, XYCurve);

fn area_path(runs: &[Run], baseline: f32) -> SvgPath {
    let mut path = SvgPath::builder();
    for (run, curve) in runs {
        if let [first, .., last] = run[..] {
            path = segment(path, run, *curve)
                .line_to(last[0], baseline)
                .line_to(first[0], baseline)
                .close();
        }
    }
    path.build()
}

/// The points between gaps. A gap in the data is a gap in the line, never an interpolation.
fn runs(points: &[PathPoint]) -> impl Iterator<Item = Vec<[f32; 2]>> {
    points
        .split(Option::is_none)
        .filter(|run| !run.is_empty())
        .map(|run| run.iter().flatten().copied().collect())
}

/// A line with several points in each pixel column looks like one that only has the lowest and the
/// highest of them, joined by straight lines, and that is much faster to draw. `None` for a line
/// that has fewer.
fn thinned(run: &[[f32; 2]]) -> Option<Vec<[f32; 2]>> {
    let (first, last) = (run.first()?, run.last()?);
    if run.len() < 8 || (run.len() as f32) < (last[0] - first[0]).abs() * 2. {
        return None;
    }
    let mut out = vec![*first];
    for column in run.chunk_by(|a, b| a[0].floor() == b[0].floor()) {
        let (mut top, mut bottom) = (0, 0);
        for (index, at) in column.iter().enumerate() {
            if at[1] < column[top][1] {
                top = index;
            }
            if at[1] > column[bottom][1] {
                bottom = index;
            }
        }
        out.extend([column[top.min(bottom)], column[top.max(bottom)]]);
    }
    out.push(*last);
    out.dedup();
    Some(out)
}

fn segment(mut path: SvgPathBuilder, run: &[[f32; 2]], curve: XYCurve) -> SvgPathBuilder {
    path = path.move_to(run[0][0], run[0][1]);
    if let [[x, y]] = *run {
        // Nearly nothing, which round caps make a dot.
        return path.line_to(x + 0.01, y);
    }
    let tangents = match curve {
        XYCurve::Monotone if run.len() > 2 => tangents(run),
        _ => Vec::new(),
    };
    for (i, pair) in run.windows(2).enumerate() {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        path = match curve {
            XYCurve::Monotone if !tangents.is_empty() => {
                let dx = (bx - ax) / 3.;
                let from = [ax + dx, ay + dx * tangents[i]];
                let to = [bx - dx, by - dx * tangents[i + 1]];
                path.cubic_to(from, to, [bx, by])
            }
            XYCurve::Step if run.len() > 2 => {
                let middle = (ax + bx) / 2.;
                path.line_to(middle, ay).line_to(middle, by).line_to(bx, by)
            }
            _ => path.line_to(bx, by),
        };
    }
    path
}

/// Monotone cubic interpolation (Fritsch–Carlson).
fn tangents(run: &[[f32; 2]]) -> Vec<f32> {
    let slope = |i: usize| {
        let ([ax, ay], [bx, by]) = (run[i], run[i + 1]);
        if bx == ax { 0. } else { (by - ay) / (bx - ax) }
    };
    let sign = |value: f32| if value == 0. { 0. } else { value.signum() };
    let last = run.len() - 1;
    let mut out = vec![0.; run.len()];
    for i in 1..last {
        let (before, after) = (run[i][0] - run[i - 1][0], run[i + 1][0] - run[i][0]);
        let (s0, s1) = (slope(i - 1), slope(i));
        let mean = if before + after == 0. {
            0.
        } else {
            (s0 * after + s1 * before) / (before + after)
        };
        out[i] = (sign(s0) + sign(s1)) * s0.abs().min(s1.abs()).min(0.5 * mean.abs());
    }
    let end = |i: usize, neighbour: f32| {
        if run[i + 1][0] == run[i][0] {
            neighbour
        } else {
            1.5 * slope(i) - neighbour / 2.
        }
    };
    out[0] = end(0, out[1]);
    out[last] = end(last - 1, out[last - 1]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_splits_the_line() {
        let points = [Some([0., 1.]), None, Some([2., 1.]), Some([3., 4.]), None];
        let runs: Vec<_> = runs(&points).collect();
        assert_eq!(runs, [vec![[0., 1.]], vec![[2., 1.], [3., 4.]]]);
        assert!(line_path(&points, XYCurve::Step).length() > 3.);
        let area = |runs: &[Run]| area_path(runs, 9.).length();
        assert_eq!(area(&[(vec![[0., 1.]], XYCurve::Linear)]), 0.);
        assert_eq!(area(&[(vec![[2., 1.], [4., 1.]], XYCurve::Linear)]), 20.);
        assert_eq!(line_path(&[], XYCurve::Monotone).length(), 0.);
    }

    #[test]
    fn a_smooth_line_stays_within_its_points() {
        let run = [[0., 0.], [10., 10.], [20., 10.], [30., 0.], [40., 20.]];
        let tangents = tangents(&run);
        // Level where it turns and where it is flat.
        assert_eq!(tangents[1..4], [0., 0., 0.]);
        assert_eq!((tangents[0], tangents[4]), (1.5, 3.));
    }

    #[test]
    fn many_points_keep_their_extremes() {
        let run: Vec<[f32; 2]> = (0..10_000)
            .map(|i| [i as f32 * 0.05, (i * 7919 % 100) as f32])
            .collect();
        let thin = thinned(&run).unwrap();
        assert!(thin.len() <= 1002, "{}", thin.len());
        assert_eq!((thin.first(), thin.last()), (run.first(), run.last()));
        assert!(thin.is_sorted_by(|a, b| a[0] <= b[0]));
        // A single peak among many points stays where it is.
        let mut flat = vec![[0., 9.]; 10_000];
        for (i, at) in flat.iter_mut().enumerate() {
            at[0] = i as f32 * 0.05;
        }
        flat[5_003][1] = 1.;
        assert!(thinned(&flat).unwrap().contains(&flat[5_003]));
        // A few points, or as many as fit, are drawn as they are.
        assert!(thinned(&run[..7]).is_none());
        let wide: Vec<_> = (0..500).map(|i| [i as f32 * 0.6, 0.]).collect();
        assert!(thinned(&wide).is_none());
    }
}
