//! beUI's `path.ts`: lines and areas through points, with a gap where a value is missing.

use crate::vector::{SvgPath, SvgPathBuilder};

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

pub(crate) fn line_path(points: &[PathPoint], curve: XYCurve) -> SvgPath {
    let path = runs(points).fold(SvgPath::builder(), |path, run| {
        let (run, curve) = thinned(run, curve);
        segment(path, &run, curve)
    });
    path.build()
}

/// Every run closed down to `baseline`. A lone point has no area.
pub(crate) fn area_path(points: &[PathPoint], baseline: f32, curve: XYCurve) -> SvgPath {
    let mut path = SvgPath::builder();
    for run in runs(points) {
        let (run, curve) = thinned(run, curve);
        if let [first, _, ..] = run[..]
            && let Some(last) = run.last()
        {
            path = segment(path, &run, curve)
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
/// highest of them, joined by straight lines, and that is much faster to draw.
fn thinned(run: Vec<[f32; 2]>, curve: XYCurve) -> (Vec<[f32; 2]>, XYCurve) {
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return (run, curve);
    };
    if run.len() < 64 || (run.len() as f32) < (last[0] - first[0]).abs() * 2. {
        return (run, curve);
    }
    let mut out = vec![*first];
    for column in run.chunk_by(|a, b| a[0].floor() == b[0].floor()) {
        let mut ends = [column[0]; 2];
        for at in column {
            if at[1] < ends[0][1] {
                ends[0] = *at;
            }
            if at[1] > ends[1][1] {
                ends[1] = *at;
            }
        }
        ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
        out.extend(ends);
    }
    out.push(*last);
    out.dedup();
    (out, XYCurve::Linear)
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
        assert_eq!(area_path(&points[..2], 9., XYCurve::Linear).length(), 0.);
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
        let (thin, curve) = thinned(run.clone(), XYCurve::Monotone);
        assert!(thin.len() <= 1002, "{}", thin.len());
        assert_eq!(curve, XYCurve::Linear);
        assert_eq!((thin.first(), thin.last()), (run.first(), run.last()));
        assert!(thin.iter().any(|at| at[1] == 0.) && thin.iter().any(|at| at[1] == 99.));
        assert_eq!(thinned(run[..60].to_vec(), curve).0.len(), 60);
    }
}
