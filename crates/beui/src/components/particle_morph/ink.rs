//! Turns a shape into dots, by drawing it in memory and looking where the ink is.

use super::crowd::Point;

/// Most dots drawn at once. A larger shape spaces its dots out instead.
const MAX_DOTS: usize = 5000;

/// How covered each pixel is, from 0 to 1.
pub(super) struct Ink {
    width: usize,
    height: usize,
    cover: Vec<f32>,
}

impl Ink {
    pub fn new(width: f32, height: f32) -> Self {
        let [width, height] = [width, height].map(|side| side.round().max(1.) as usize);
        Self {
            width,
            height,
            cover: vec![0.; width * height],
        }
    }

    /// Adds `amount` of ink to a pixel, which may be outside.
    pub fn add(&mut self, x: isize, y: isize, amount: f32) {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y))
            && x < self.width
            && y < self.height
        {
            let cover = &mut self.cover[y * self.width + x];
            *cover = (*cover + amount).min(1.);
        }
    }

    /// Fills outlines by SVG's nonzero rule. Open ones are closed.
    pub fn fill(&mut self, outlines: &[Vec<[f32; 2]>]) {
        /// Lines looked at per row of pixels. Along a line the coverage is exact.
        const LINES: usize = 16;
        let edges: Vec<([f32; 2], [f32; 2])> = outlines
            .iter()
            .flat_map(|line| {
                let ends = line.iter().skip(1).chain(line.first());
                line.iter().copied().zip(ends.copied())
            })
            .collect();
        let mut crossings = Vec::new();
        for row in 0..self.height * LINES {
            let y = (row as f32 + 0.5) / LINES as f32;
            crossings.clear();
            for &([x1, y1], [x2, y2]) in &edges {
                if (y1 <= y) != (y2 <= y) {
                    let x = x1 + (y - y1) / (y2 - y1) * (x2 - x1);
                    crossings.push((x, if y1 < y2 { 1 } else { -1 }));
                }
            }
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut winding = 0;
            for pair in crossings.windows(2) {
                winding += pair[0].1;
                if winding != 0 {
                    self.span(row / LINES, pair[0].0, pair[1].0, 1. / LINES as f32);
                }
            }
        }
    }

    /// Inks a row between two places.
    fn span(&mut self, row: usize, from: f32, to: f32, amount: f32) {
        let (from, to) = (from.max(0.), to.min(self.width as f32));
        let mut x = from;
        while x < to {
            let end = (x.floor() + 1.).min(to);
            self.add(x as isize, row as isize, (end - x) * amount);
            x = end;
        }
    }

    /// Draws lines with round caps and joins, which is all within half a `width` of them.
    pub fn stroke(&mut self, lines: &[Vec<[f32; 2]>], width: f32) {
        let mut nearest = vec![f32::MAX; self.cover.len()];
        let reach = width / 2. + 1.;
        for pair in lines.iter().flat_map(|line| line.windows(2)) {
            let [[x1, y1], [x2, y2]] = [pair[0], pair[1]];
            let (dx, dy) = (x2 - x1, y2 - y1);
            let square = dx * dx + dy * dy;
            let range = |a: f32, b: f32, limit: usize| {
                let start = (a.min(b) - reach).max(0.) as usize;
                let end = (a.max(b) + reach).max(0.).ceil() as usize;
                start..end.min(limit)
            };
            for y in range(y1, y2, self.height) {
                for x in range(x1, x2, self.width) {
                    let (px, py) = (x as f32 + 0.5 - x1, y as f32 + 0.5 - y1);
                    let along = match square {
                        0. => 0.,
                        _ => ((px * dx + py * dy) / square).clamp(0., 1.),
                    };
                    let distance = (px - dx * along).hypot(py - dy * along);
                    let at = &mut nearest[y * self.width + x];
                    *at = at.min(distance);
                }
            }
        }
        for (cover, distance) in self.cover.iter_mut().zip(nearest) {
            *cover = cover.max((width / 2. - distance + 0.5).clamp(0., 1.));
        }
    }

    /// Dot centres on a grid, wherever the ink covers about half of the cell.
    pub fn dots(&self, gap: f64) -> Vec<Point> {
        let mut pitch = gap.max(2.);
        let mut points = self.collect(pitch);
        while points.len() > MAX_DOTS {
            pitch *= (points.len() as f64 / MAX_DOTS as f64).sqrt() * 1.02;
            points = self.collect(pitch);
        }
        points
    }

    fn collect(&self, pitch: f64) -> Vec<Point> {
        let mut points = Vec::new();
        let (width, height) = (self.width as f64, self.height as f64);
        // The grid is centred, so that a symmetric shape gets symmetric dots.
        let mut y = height / 2. % pitch;
        while y < height {
            let mut x = width / 2. % pitch;
            while x < width {
                if self.around(x, y, pitch / 3.) > 9. * 115. / 255. {
                    points.push([x, y]);
                }
                x += pitch;
            }
            y += pitch;
        }
        points
    }

    /// The ink of nine pixels, `reach` apart.
    fn around(&self, x: f64, y: f64, reach: f64) -> f32 {
        let at = |x: f64, y: f64| {
            let inside = x >= 0. && y >= 0. && x < self.width as f64 && y < self.height as f64;
            if inside {
                self.cover[y as usize * self.width + x as usize]
            } else {
                0.
            }
        };
        let offsets = [-reach, 0., reach];
        offsets
            .iter()
            .flat_map(|dy| offsets.iter().map(move |dx| (dx, dy)))
            .map(|(dx, dy)| at(x + dx, y + dy))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(from: f32, to: f32) -> Vec<[f32; 2]> {
        vec![[from, from], [to, from], [to, to], [from, to]]
    }

    #[test]
    fn fills_with_exact_edges_and_the_nonzero_rule() {
        let mut ink = Ink::new(12., 12.);
        ink.fill(&[square(1.5, 9.), square(3., 5.)]);
        let at = |x: usize, y: usize| ink.cover[y * 12 + x];
        assert_eq!([at(0, 5), at(1, 5), at(4, 4), at(9, 5)], [0., 0.5, 1., 0.]);
        assert!((at(1, 1) - 0.25).abs() < 1e-5);

        let mut holed = Ink::new(12., 12.);
        let mut hole = square(3., 5.);
        hole.reverse();
        holed.fill(&[square(1., 9.), hole]);
        assert_eq!(holed.cover[4 * 12 + 4], 0.);
        assert_eq!(holed.cover[6 * 12 + 6], 1.);
    }

    #[test]
    fn strokes_with_round_ends() {
        let mut ink = Ink::new(20., 10.);
        ink.stroke(&[vec![[5., 5.], [15., 5.]]], 4.);
        let at = |x: usize, y: usize| ink.cover[y * 20 + x];
        assert_eq!(
            [at(10, 3), at(10, 6), at(10, 2), at(4, 5)],
            [1., 1., 0., 1.]
        );
        assert!(at(3, 3) < 0.6 && at(2, 5) < 0.1);
    }

    #[test]
    fn a_large_shape_spaces_its_dots_out() {
        let mut ink = Ink::new(600., 600.);
        ink.fill(&[square(0., 600.)]);
        let dots = ink.dots(4.);
        assert!((4000..=MAX_DOTS).contains(&dots.len()), "{}", dots.len());
        assert_eq!(Ink::new(0., 0.).dots(0.).len(), 0);
    }

    #[test]
    fn dots_are_symmetric() {
        let mut ink = Ink::new(41., 41.);
        ink.fill(&[square(8.5, 32.5)]);
        let dots = ink.dots(4.);
        assert_eq!(dots.len(), 45);
        for [x, y] in &dots {
            assert!(dots.contains(&[41. - x, *y]) && dots.contains(&[*x, 41. - y]));
        }
    }
}
