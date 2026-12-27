//! SVG paths, drawn with GPUI's path renderer.

use gpui::{
    App, Background, Bounds, Canvas, FillOptions, FillRule, Hsla, LineCap, LineJoin, PathBuilder,
    PathStyle, Pixels, Point, StrokeOptions, Styled as _, Window, point, px,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// One absolute drawing command. Arcs are cubics and lines stay lines.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Command {
    Move([f32; 2]),
    Line([f32; 2]),
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    Close,
}

/// SVG path data in its own coordinates. Cheap to clone.
#[derive(Clone, Debug, PartialEq)]
pub struct SvgPath(Rc<Vec<Command>>);

/// How a path's outline is drawn, in the path's own units like SVG's `stroke-*` attributes.
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    /// How thick the line is, half of it on either side of the path.
    pub width: f32,
    /// How open ends look. Cut off square by default.
    pub cap: LineCap,
    /// How corners look. Pointed by default.
    pub join: LineJoin,
    /// The part of the outline to draw, as fractions of its length: `motion`'s `pathOffset` and
    /// the end of `pathLength`. Applies to every subpath on its own.
    pub trim: (f32, f32),
    /// Dash and gap lengths, and where in the pattern to start.
    pub dash: Option<([f32; 2], f32)>,
}

impl Stroke {
    /// The whole outline as one solid line of this width.
    pub fn new(width: f32) -> Self {
        Self {
            width,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            trim: (0., 1.),
            dash: None,
        }
    }

    /// Round caps and joins, as Lucide draws.
    pub fn round(width: f32) -> Self {
        Self {
            cap: LineCap::Round,
            join: LineJoin::Round,
            ..Self::new(width)
        }
    }

    /// Draws only the part from `start` to `end`, from 0 to 1: `.trim(0., t)` has it draw itself.
    pub fn trim(mut self, start: f32, end: f32) -> Self {
        self.trim = (start.clamp(0., 1.), end.clamp(0., 1.));
        self
    }

    /// Draws dashes of a length with gaps between them. `offset` moves the pattern back along the
    /// path.
    pub fn dash(mut self, dash: f32, gap: f32, offset: f32) -> Self {
        self.dash = Some(([dash, gap], offset));
        self
    }
}

/// The gap between the dashes of a CSS border, which Chrome stretches or shrinks until they fit.
/// Around a `closed` outline there are as many gaps as dashes; an open line ends with a dash.
pub fn dash_gap(length: f32, [dash, gap]: [f32; 2], closed: bool) -> f32 {
    let available = if closed { length } else { length + gap };
    let few = (available / (dash + gap)).floor().max(1.);
    let gap_for = |dashes: f32| {
        let gaps = if closed { dashes } else { dashes - 1. };
        (length - dashes * dash) / gaps
    };
    let (wide, narrow) = (gap_for(few), gap_for(few + 1.));
    if narrow > 0. && (wide - gap).abs() >= (narrow - gap).abs() {
        narrow
    } else if wide.is_finite() {
        wide
    } else {
        // A line with room for one dash.
        gap
    }
}

/// `border border-dashed` with `rounded-*`: a 1px line just inside its bounds, which cover those of
/// its parent.
pub fn dashed_border(radius: f32, color: Hsla) -> Canvas<()> {
    drawing(move |bounds, window, _| {
        let (w, h) = (
            f32::from(bounds.size.width) - 1.,
            f32::from(bounds.size.height) - 1.,
        );
        let r = (radius - 0.5).min(w / 2.).min(h / 2.);
        if r < 0. {
            return;
        }
        let (right, bottom) = (0.5 + w, 0.5 + h);
        let outline = SvgPath::builder()
            .move_to(0.5 + r, 0.5)
            .line_to(right - r, 0.5)
            .arc_to(r, r, false, true, [right, 0.5 + r])
            .line_to(right, bottom - r)
            .arc_to(r, r, false, true, [right - r, bottom])
            .line_to(0.5 + r, bottom)
            .arc_to(r, r, false, true, [0.5, bottom - r])
            .line_to(0.5, 0.5 + r)
            .arc_to(r, r, false, true, [0.5 + r, 0.5])
            .build();
        const DASH: f32 = 3.;
        let stroke = Stroke::new(1.).dash(DASH, dash_gap(outline.length(), [DASH, 2.], true), 0.);
        outline.stroke(stroke, Placement::at(bounds.origin, 1.), color, window);
    })
    .absolute()
    .inset_0()
}

/// Places a path: its units become `scale` pixels, turned by `rotate` degrees, from `origin`.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    /// Where the point (0, 0) of the path goes, in window coordinates.
    pub origin: Point<Pixels>,
    /// How many pixels one of the path's units is.
    pub scale: f32,
    /// Degrees clockwise around `pivot`, which is in the path's units.
    pub rotate: f32,
    /// The point that stays where it is when the path is turned.
    pub pivot: [f32; 2],
}

impl Placement {
    /// Puts the path's point (0, 0) at `origin`, without turning it.
    pub fn at(origin: Point<Pixels>, scale: f32) -> Self {
        Self {
            origin,
            scale,
            rotate: 0.,
            pivot: [0., 0.],
        }
    }

    /// Fits a `width` by `height` view box into `bounds`, centred, like SVG's default
    /// `preserveAspectRatio`.
    pub fn fit(bounds: Bounds<Pixels>, width: f32, height: f32) -> Self {
        let scale =
            (f32::from(bounds.size.width) / width).min(f32::from(bounds.size.height) / height);
        let origin = bounds.center() - point(px(width * scale / 2.), px(height * scale / 2.));
        Self {
            pivot: [width / 2., height / 2.],
            ..Self::at(origin, scale)
        }
    }

    /// Turns it clockwise around the [`pivot`](Self::pivot), which [`fit`](Self::fit) puts in the
    /// middle of the view box.
    pub fn rotated(mut self, degrees: f32) -> Self {
        self.rotate = degrees;
        self
    }

    fn map(&self, [x, y]: [f32; 2]) -> Point<Pixels> {
        let [cx, cy] = self.pivot;
        let (sin, cos) = self.rotate.to_radians().sin_cos();
        let (dx, dy) = (x - cx, y - cy);
        let (x, y) = (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
        self.origin + point(px(x * self.scale), px(y * self.scale))
    }
}

impl SvgPath {
    /// Parses SVG path data. Results are cached, so call it while painting. Panics on malformed
    /// data, which is always a programming error in a constant; build data at runtime with
    /// [`SvgPath::builder`].
    pub fn parse(data: &'static str) -> Self {
        thread_local! {
            static CACHE: RefCell<HashMap<&'static str, SvgPath>> = RefCell::default();
        }
        CACHE.with_borrow_mut(|cache| {
            cache
                .entry(data)
                .or_insert_with(|| Self(Rc::new(parse(data))))
                .clone()
        })
    }

    /// An empty path to add to, in absolute coordinates.
    pub fn builder() -> SvgPathBuilder {
        SvgPathBuilder::default()
    }

    /// Fills it with SVG's default rule, `nonzero`. Call it while painting, as in [`drawing`].
    pub fn fill(&self, at: Placement, color: impl Into<Background>, window: &mut Window) {
        // SVG's default rule, unlike GPUI's.
        let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
            fill_rule: FillRule::NonZero,
        }));
        self.trace(at, &mut builder);
        paint(builder, color, window);
    }

    /// Draws its outline. Call it while painting, as in [`drawing`].
    pub fn stroke(
        &self,
        stroke: Stroke,
        at: Placement,
        color: impl Into<Background>,
        window: &mut Window,
    ) {
        let (start, end) = stroke.trim;
        if end <= start || stroke.width <= 0. {
            return;
        }
        let trimmed;
        let path = if (start, end) == (0., 1.) {
            self
        } else {
            trimmed = self.trimmed(start, end);
            &trimmed
        };
        let dashed;
        let path = match stroke.dash {
            Some((pattern, offset)) => {
                dashed = path.dashed(pattern, offset);
                &dashed
            }
            None => path,
        };
        let mut builder = PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
            line_width: stroke.width * at.scale,
            line_cap: stroke.cap,
            line_join: stroke.join,
            ..Default::default()
        }));
        path.trace(at, &mut builder);
        paint(builder, color, window);
    }

    /// The length of all subpaths together, in the path's units.
    pub fn length(&self) -> f32 {
        self.flatten().iter().map(|line| length(line)).sum()
    }

    /// The point at `fraction` of the first subpath's length, and its direction in degrees.
    pub fn point_at(&self, fraction: f32) -> Option<([f32; 2], f32)> {
        let lines = self.flatten();
        let line = lines.first()?;
        let mut left = length(line) * fraction.clamp(0., 1.);
        let mut last = None;
        for pair in line.windows(2) {
            let step = distance(pair[0], pair[1]);
            if step == 0. {
                continue;
            }
            let angle = (pair[1][1] - pair[0][1])
                .atan2(pair[1][0] - pair[0][0])
                .to_degrees();
            if left <= step {
                return Some((lerp(pair[0], pair[1], left / step), angle));
            }
            left -= step;
            last = Some((pair[1], angle));
        }
        last
    }

    fn trace(&self, at: Placement, builder: &mut PathBuilder) {
        for command in self.0.iter() {
            match *command {
                Command::Move(to) => builder.move_to(at.map(to)),
                Command::Line(to) => builder.line_to(at.map(to)),
                Command::Cubic(a, b, to) => {
                    builder.cubic_bezier_to(at.map(to), at.map(a), at.map(b))
                }
                Command::Close => builder.close(),
            }
        }
    }

    /// Each subpath as a polyline fine enough to measure and cut.
    pub(crate) fn flatten(&self) -> Vec<Vec<[f32; 2]>> {
        let mut lines: Vec<Vec<[f32; 2]>> = Vec::new();
        for command in self.0.iter() {
            match *command {
                Command::Move(to) => lines.push(vec![to]),
                Command::Line(to) => {
                    if let Some(line) = lines.last_mut() {
                        line.push(to);
                    }
                }
                Command::Cubic(a, b, to) => {
                    let Some(line) = lines.last_mut() else {
                        continue;
                    };
                    let Some(&from) = line.last() else { continue };
                    let reach = distance(from, a) + distance(a, b) + distance(b, to);
                    let steps = (reach * 2.).ceil().clamp(8., 128.) as usize;
                    line.extend((1..=steps).map(|i| {
                        let t = i as f32 / steps as f32;
                        let u = 1. - t;
                        std::array::from_fn(|k| {
                            u * u * u * from[k]
                                + 3. * u * u * t * a[k]
                                + 3. * u * t * t * b[k]
                                + t * t * t * to[k]
                        })
                    }));
                }
                Command::Close => {
                    if let Some(line) = lines.last_mut()
                        && line.first() != line.last()
                    {
                        line.push(line[0]);
                    }
                }
            }
        }
        lines
    }

    fn trimmed(&self, start: f32, end: f32) -> Self {
        let cut = self.flatten().into_iter().map(|line| {
            let total = length(&line);
            slice(&line, total * start, total * end)
        });
        Self::from_lines(cut)
    }

    fn dashed(&self, [dash, gap]: [f32; 2], offset: f32) -> Self {
        let period = dash + gap;
        if period <= 0. || gap <= 0. {
            return self.clone();
        }
        let mut dashes = Vec::new();
        for line in self.flatten() {
            let total = length(&line);
            let mut at = -offset.rem_euclid(period);
            while at < total {
                if at + dash > 0. {
                    dashes.push(slice(&line, at.max(0.), (at + dash).min(total)));
                }
                at += period;
            }
        }
        Self::from_lines(dashes)
    }

    fn from_lines(lines: impl IntoIterator<Item = Vec<[f32; 2]>>) -> Self {
        let mut commands = Vec::new();
        for line in lines {
            let mut points = line.into_iter();
            if let Some(first) = points.next() {
                commands.push(Command::Move(first));
                commands.extend(points.map(Command::Line));
            }
        }
        Self(Rc::new(commands))
    }
}

fn paint(builder: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    // Building only fails for non-finite points, when there is nothing sensible to draw.
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn length(line: &[[f32; 2]]) -> f32 {
    line.windows(2).map(|pair| distance(pair[0], pair[1])).sum()
}

fn slice(line: &[[f32; 2]], start: f32, end: f32) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    let mut at = 0.;
    for pair in line.windows(2) {
        let step = distance(pair[0], pair[1]);
        if step > 0. && at + step >= start && at <= end {
            if out.is_empty() {
                out.push(lerp(pair[0], pair[1], ((start - at) / step).max(0.)));
            }
            out.push(lerp(pair[0], pair[1], ((end - at) / step).min(1.)));
        }
        at += step;
    }
    out
}

/// Builds a path from computed points, for charts and waves.
#[derive(Default)]
pub struct SvgPathBuilder(Vec<Command>);

impl SvgPathBuilder {
    /// Starts a new part of the path here. A path begins with it.
    pub fn move_to(mut self, x: f32, y: f32) -> Self {
        self.0.push(Command::Move([x, y]));
        self
    }

    /// A straight line to here.
    pub fn line_to(mut self, x: f32, y: f32) -> Self {
        self.0.push(Command::Line([x, y]));
        self
    }

    /// A Bézier curve to `to`, with the control points `a` and `b`.
    pub fn cubic_to(mut self, a: [f32; 2], b: [f32; 2], to: [f32; 2]) -> Self {
        self.0.push(Command::Cubic(a, b, to));
        self
    }

    /// An SVG `A` command.
    pub fn arc_to(mut self, rx: f32, ry: f32, large: bool, sweep: bool, to: [f32; 2]) -> Self {
        let from = match self.0.last() {
            Some(Command::Move(p) | Command::Line(p) | Command::Cubic(_, _, p)) => *p,
            _ => to,
        };
        arc(from, [rx, ry], 0., large, sweep, to, &mut self.0);
        self
    }

    /// A whole box `[x, y, width, height]`, clockwise, whose corners are `rx` wide and `ry` high.
    /// They have to fit.
    #[cfg_attr(not(feature = "all"), allow(dead_code))]
    pub(crate) fn rounded_rect(self, [x, y, w, h]: [f32; 4], [rx, ry]: [f32; 2]) -> Self {
        self.move_to(x + rx, y)
            .line_to(x + w - rx, y)
            .arc_to(rx, ry, false, true, [x + w, y + ry])
            .line_to(x + w, y + h - ry)
            .arc_to(rx, ry, false, true, [x + w - rx, y + h])
            .line_to(x + rx, y + h)
            .arc_to(rx, ry, false, true, [x, y + h - ry])
            .line_to(x, y + ry)
            .arc_to(rx, ry, false, true, [x + rx, y])
            .close()
    }

    /// A line back to where this part of the path began.
    pub fn close(mut self) -> Self {
        self.0.push(Command::Close);
        self
    }

    /// The path, ready to fill, stroke and measure.
    pub fn build(self) -> SvgPath {
        SvgPath(Rc::new(self.0))
    }
}

/// Paints with the whole element as canvas, for charts and icons drawn from paths.
pub fn drawing(
    paint: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> gpui::Canvas<()> {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| paint(bounds, window, cx),
    )
}

fn parse(data: &str) -> Vec<Command> {
    let mut out = Vec::new();
    let mut scanner = Scanner {
        bytes: data.as_bytes(),
        at: 0,
    };
    let (mut current, mut start) = ([0f32; 2], [0f32; 2]);
    // The control point an `S` or `T` command reflects.
    let mut control: Option<(bool, [f32; 2])> = None;
    let mut letter = b'M';
    while scanner.more() {
        if let Some(next) = scanner.letter() {
            letter = next;
        }
        let relative = letter.is_ascii_lowercase();
        let base = if relative { current } else { [0.; 2] };
        let mut last_control = None;
        let mut xy = || {
            let (x, y) = (scanner.number(), scanner.number());
            [x + base[0], y + base[1]]
        };
        match letter.to_ascii_uppercase() {
            b'M' => {
                current = xy();
                start = current;
                out.push(Command::Move(current));
                // Further pairs after a move are lines.
                letter = if relative { b'l' } else { b'L' };
            }
            b'L' => {
                current = xy();
                out.push(Command::Line(current));
            }
            b'H' => {
                current[0] = scanner.number() + base[0];
                out.push(Command::Line(current));
            }
            b'V' => {
                current[1] = scanner.number() + base[1];
                out.push(Command::Line(current));
            }
            b'C' => {
                let (a, b, to) = (xy(), xy(), xy());
                out.push(Command::Cubic(a, b, to));
                last_control = Some((true, b));
                current = to;
            }
            b'S' => {
                let a = reflected(control, true, current);
                let (b, to) = (xy(), xy());
                out.push(Command::Cubic(a, b, to));
                last_control = Some((true, b));
                current = to;
            }
            b'Q' => {
                let (q, to) = (xy(), xy());
                out.push(quadratic(current, q, to));
                last_control = Some((false, q));
                current = to;
            }
            b'T' => {
                let q = reflected(control, false, current);
                let to = xy();
                out.push(quadratic(current, q, to));
                last_control = Some((false, q));
                current = to;
            }
            b'A' => {
                let radii = [scanner.number(), scanner.number()];
                let rotation = scanner.number();
                let (large, sweep) = (scanner.flag(), scanner.flag());
                let to = [scanner.number() + base[0], scanner.number() + base[1]];
                arc(current, radii, rotation, large, sweep, to, &mut out);
                current = to;
            }
            b'Z' => {
                out.push(Command::Close);
                current = start;
            }
            other => panic!("unknown SVG path command {:?} in {data:?}", other as char),
        }
        control = last_control;
    }
    out
}

fn reflected(control: Option<(bool, [f32; 2])>, cubic: bool, at: [f32; 2]) -> [f32; 2] {
    match control {
        Some((kind, c)) if kind == cubic => [2. * at[0] - c[0], 2. * at[1] - c[1]],
        _ => at,
    }
}

fn quadratic(from: [f32; 2], q: [f32; 2], to: [f32; 2]) -> Command {
    Command::Cubic(lerp(from, q, 2. / 3.), lerp(to, q, 2. / 3.), to)
}

/// The SVG specification's conversion of an endpoint arc, as one cubic per quarter turn.
fn arc(
    from: [f32; 2],
    [rx, ry]: [f32; 2],
    rotation: f32,
    large: bool,
    sweep: bool,
    to: [f32; 2],
    out: &mut Vec<Command>,
) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if from == to {
        return;
    }
    if rx == 0. || ry == 0. {
        out.push(Command::Line(to));
        return;
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (dx, dy) = ((from[0] - to[0]) / 2., (from[1] - to[1]) / 2.);
    let (x, y) = (cos * dx + sin * dy, cos * dy - sin * dx);
    let too_small = (x / rx).powi(2) + (y / ry).powi(2);
    if too_small > 1. {
        rx *= too_small.sqrt();
        ry *= too_small.sqrt();
    }
    let denominator = (rx * y).powi(2) + (ry * x).powi(2);
    let factor = (((rx * ry).powi(2) - denominator).max(0.) / denominator).sqrt();
    let factor = if large == sweep { -factor } else { factor };
    let (cx, cy) = (factor * rx * y / ry, -factor * ry * x / rx);
    let center = [
        cos * cx - sin * cy + (from[0] + to[0]) / 2.,
        sin * cx + cos * cy + (from[1] + to[1]) / 2.,
    ];
    let begin = ((y - cy) / ry).atan2((x - cx) / rx);
    let end = ((-y - cy) / ry).atan2((-x - cx) / rx);
    let full = 2. * std::f32::consts::PI;
    let mut sweep_angle = end - begin;
    if sweep && sweep_angle < 0. {
        sweep_angle += full;
    } else if !sweep && sweep_angle > 0. {
        sweep_angle -= full;
    }
    let parts = (sweep_angle.abs() / std::f32::consts::FRAC_PI_2 - 1e-3)
        .ceil()
        .max(1.);
    let step = sweep_angle / parts;
    let handle = 4. / 3. * (step / 4.).tan();
    let place = |x: f32, y: f32| {
        [
            center[0] + cos * rx * x - sin * ry * y,
            center[1] + sin * rx * x + cos * ry * y,
        ]
    };
    for i in 0..parts as usize {
        let (s0, c0) = (begin + step * i as f32).sin_cos();
        let (s1, c1) = (begin + step * (i + 1) as f32).sin_cos();
        let end = if i + 1 == parts as usize {
            to
        } else {
            place(c1, s1)
        };
        out.push(Command::Cubic(
            place(c0 - handle * s0, s0 + handle * c0),
            place(c1 + handle * s1, s1 - handle * c1),
            end,
        ));
    }
}

struct Scanner<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Scanner<'_> {
    fn skip(&mut self) {
        while self
            .bytes
            .get(self.at)
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b',')
        {
            self.at += 1;
        }
    }

    fn more(&mut self) -> bool {
        self.skip();
        self.at < self.bytes.len()
    }

    fn letter(&mut self) -> Option<u8> {
        let byte = *self.bytes.get(self.at)?;
        byte.is_ascii_alphabetic().then(|| {
            self.at += 1;
            byte
        })
    }

    fn number(&mut self) -> f32 {
        self.skip();
        let start = self.at;
        let mut seen_dot = false;
        while let Some(&byte) = self.bytes.get(self.at) {
            let previous = self.at.checked_sub(1).map(|i| self.bytes[i]);
            let exponent = matches!(previous, Some(b'e' | b'E')) && self.at > start;
            match byte {
                b'0'..=b'9' => {}
                b'+' | b'-' if self.at == start || exponent => {}
                b'.' if !seen_dot => seen_dot = true,
                b'e' | b'E' if self.at > start => {}
                _ => break,
            }
            self.at += 1;
        }
        std::str::from_utf8(&self.bytes[start..self.at])
            .ok()
            .and_then(|number| number.parse().ok())
            .unwrap_or_else(|| {
                panic!(
                    "expected a number at {start} in {:?}",
                    String::from_utf8_lossy(self.bytes)
                )
            })
    }

    /// Arc flags may be written without separators.
    fn flag(&mut self) -> bool {
        self.skip();
        let flag = self.bytes.get(self.at) == Some(&b'1');
        self.at += 1;
        flag
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f32; 2], b: [f32; 2]) {
        assert!(distance(a, b) < 0.02, "{a:?} != {b:?}");
    }

    #[test]
    fn relative_and_implicit_commands() {
        let path = parse("m12 5 7 7-7 7");
        assert_eq!(
            path,
            [
                Command::Move([12., 5.]),
                Command::Line([19., 12.]),
                Command::Line([12., 19.])
            ]
        );
    }

    #[test]
    fn packed_numbers_and_flags() {
        let path = parse("M1.5.5a1 1 0 01.5.5");
        assert_eq!(path[0], Command::Move([1.5, 0.5]));
        let Command::Cubic(_, _, end) = path[path.len() - 1] else {
            panic!("an arc is a curve")
        };
        close(end, [2., 1.]);
    }

    #[test]
    fn circles_measure_their_circumference() {
        let circle = SvgPath::parse("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z");
        assert!((circle.length() - 62.83).abs() < 0.1, "{}", circle.length());
        close(circle.point_at(0.5).unwrap().0, [22., 12.]);
    }

    #[test]
    fn trimming_keeps_the_middle() {
        let line = SvgPath::parse("M0 0H10V10");
        assert_eq!(
            line.trimmed(0.25, 0.75).flatten(),
            [vec![[5., 0.], [10., 0.], [10., 5.]]]
        );
    }

    #[test]
    fn dashes_of_a_border_fit() {
        for length in [40f32, 240., 503., 511.5] {
            for closed in [true, false] {
                let gap = dash_gap(length, [3., 2.], closed);
                let end = if closed { 0. } else { gap };
                let count = (length + end) / (3. + gap);
                assert!((count - count.round()).abs() < 1e-3, "{length}");
                assert!((gap - 2.).abs() < 0.5, "{length}: {gap}");
            }
        }
        assert_eq!(dash_gap(4., [3., 2.], false), 2.);
        assert_eq!(dash_gap(240., [4., 2.], false), 80. / 39.);
    }

    #[test]
    fn dashes_start_at_their_offset() {
        let line = SvgPath::parse("M0 0H10");
        assert_eq!(
            line.dashed([2., 3.], 1.).flatten(),
            [
                vec![[0., 0.], [1., 0.]],
                vec![[4., 0.], [6., 0.]],
                vec![[9., 0.], [10., 0.]]
            ]
        );
    }

    #[test]
    fn every_icon_parses() {
        for icon in crate::icon::lucide::ALL
            .iter()
            .flat_map(|paths| paths.iter())
        {
            assert!(!parse(icon).is_empty());
        }
    }
}
