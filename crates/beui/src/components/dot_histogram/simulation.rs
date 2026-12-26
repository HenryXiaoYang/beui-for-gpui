//! The dots in motion, from beUI's `simulation.ts`.

use super::model::Layout;
use std::rc::Rc;

/// Stable per-dot noise from 0 to 1, so the stream and the rain look the same every time.
pub(super) fn noise(n: f64) -> f32 {
    let s = (n * 12.9898).sin() * 43758.5453;
    (s - s.floor()) as f32
}

// Rates are per second: a dot covers most of its remaining distance in about 5 / rate.
/// How fast a guide closes on its target: across, and up or down.
const POUR_OUT: [f32; 2] = [6.5, 10.];
const POUR_BACK: [f32; 2] = [10., 7.];
const REST_RATE: f32 = 9.;
/// How fast a dot follows its guide. Following an eased guide gives a soft start and stop.
const FOLLOW_RATE: f32 = 18.;
const COLOR_RATE: f32 = 14.;
const BOX_RATE: f32 = 26.;
/// Upward speed a dot picks up as the brush reaches it, in pixels per second.
const HOP: f32 = 260.;

/// Seconds between the first and last dot leaving.
const OUT_SPREAD: f32 = 0.65;
const BACK_SPREAD: f32 = 0.35;
const RAIN_SPREAD: f32 = 0.75;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct BrushBox {
    pub left: f32,
    pub right: f32,
    pub top: f32,
}

/// A position and its speed.
#[derive(Clone, Copy, Default)]
struct Axis {
    at: f32,
    speed: f32,
}

impl Axis {
    fn still(at: f32) -> Self {
        Self { at, speed: 0. }
    }

    /// An exact step of a critically damped spring, stable at any frame rate. Returns how far off
    /// the target it was.
    fn follow(&mut self, target: f32, rate: f32, dt: f32, decay: f32) -> f32 {
        let d = self.at - target;
        let k = (self.speed + rate * d) * dt;
        self.at = target + (d + k) * decay;
        self.speed = (self.speed - rate * k) * decay;
        d
    }
}

/// A dot as a critically damped spring. Position and speed both carry over when its target
/// changes, so a flight can be turned around at any moment without a jolt.
#[derive(Clone, Default)]
pub(super) struct Particle {
    x: Axis,
    y: Axis,
    pub r: f32,
    /// The guide it follows.
    guide: [Axis; 2],
    /// Where the guide was heading until `wait` runs out.
    from: [f32; 3],
    wait: f32,
    rank: f32,
    /// It belongs to the timeline, or is on its way home from it.
    stream: bool,
    /// Eased from 0 to 1: selected, hovered, and the distance still to travel.
    pub heat: f32,
    pub lit: f32,
    pub travel: f32,
}

impl Particle {
    pub fn center(&self) -> [f32; 2] {
        [self.x.at, self.y.at]
    }

    pub fn streams(&self) -> bool {
        self.stream
    }
}

/// What the dots react to.
pub(super) struct Scene<'a> {
    pub mask: &'a [bool],
    /// The column of a dot.
    pub bin: &'a dyn Fn(usize) -> usize,
    pub hover: Option<usize>,
    pub has_range: bool,
    pub brush: Option<BrushBox>,
    pub height: f32,
}

#[derive(Default)]
pub(super) struct Simulation {
    pub dots: Vec<Particle>,
    target: Rc<Layout>,
    pub away: bool,
    pub dim: f32,
    pub axis: f32,
    pub brush: BrushBox,
    pub brush_alpha: f32,
    time: f32,
}

impl Simulation {
    pub fn new(count: usize) -> Self {
        Self {
            dots: vec![Particle::default(); count],
            ..Default::default()
        }
    }

    /// Puts every dot at `layout` with no motion.
    pub fn settle(&mut self, layout: Rc<Layout>) {
        for (dot, [x, y, r]) in self.dots.iter_mut().zip(layout.iter()) {
            (dot.x, dot.y, dot.r) = (Axis::still(*x), Axis::still(*y), *r);
            dot.guide = [dot.x, dot.y];
            (dot.wait, dot.travel) = (0., 0.);
        }
        self.target = layout;
    }

    /// Drops every dot in from above the plot, bottom rows first.
    pub fn rain(&mut self, layout: Rc<Layout>, height: f32) {
        self.settle(layout.clone());
        for (i, (dot, to)) in self.dots.iter_mut().zip(layout.iter()).enumerate() {
            let i = i as f64;
            let depth = 1. - to[1] / height;
            dot.x.at += (noise(i + 5.) - 0.5) * 36.;
            dot.y.at = -12. - noise(i + 7.) * height * 0.35;
            dot.guide = [dot.x, dot.y];
            dot.from = [dot.x.at, dot.y.at, dot.r];
            dot.wait = (depth * 0.6 + noise(i + 11.) * 0.4) * RAIN_SPREAD;
        }
    }

    /// Sends dots to `layout`. Outbound the oldest leave first; on the way home the newest do.
    pub fn pour(&mut self, layout: Rc<Layout>, away: bool, mask: &[bool], rank: &[f32]) {
        let current = std::mem::replace(&mut self.target, layout);
        for (i, dot) in self.dots.iter_mut().enumerate() {
            if dot.wait <= 0. {
                dot.from = current[i];
            }
            let jitter = noise(i as f64 + 3.);
            if away && mask[i] {
                dot.stream = true;
                dot.rank = rank[i];
                dot.wait = rank[i] * OUT_SPREAD + jitter * 0.12;
            } else if dot.stream {
                dot.wait = (1. - dot.rank) * BACK_SPREAD + jitter * 0.08;
            } else {
                dot.wait = 0.;
            }
        }
        self.away = away;
    }

    /// Goes on by `dt` seconds. Returns false once everything has come to rest.
    pub fn step(&mut self, scene: &Scene, dt: f32) -> bool {
        self.time += dt;
        let time = self.time;
        let decay = |rate: f32| (-rate * dt).exp();
        let (follow, rest) = (decay(FOLLOW_RATE), decay(REST_RATE));
        let rates = if self.away { POUR_OUT } else { POUR_BACK };
        let decays = rates.map(decay);
        let color = 1. - decay(COLOR_RATE);
        let swell = scene.height * 0.075;
        let mut active = false;

        for (i, dot) in self.dots.iter_mut().enumerate() {
            let n = i as f64;
            let heat = if scene.mask[i] { 1. } else { 0. };
            if heat > 0. && dot.heat < 0.02 && !self.away && !dot.stream {
                dot.y.speed -= HOP * (0.35 + noise(n + 13.) * 0.65);
            }
            dot.heat += (heat - dot.heat) * color;
            if heat > 0. {
                dot.heat = dot.heat.max(0.02);
            }
            let lit = if scene.hover == Some((scene.bin)(i)) {
                1.
            } else {
                0.
            };
            dot.lit += (lit - dot.lit) * color;
            active |= (heat - dot.heat).abs() > 0.01 || (lit - dot.lit).abs() > 0.01;

            let waiting = dot.wait > 0.;
            if waiting {
                dot.wait -= dt;
                active = true;
            }
            let [tx, ty, tr] = if waiting { dot.from } else { self.target[i] };
            let stream = dot.stream;

            // The two axes close at different rates, which bends the route: up then across, and
            // back across then down.
            let ([rate_x, rate_y], [decay_x, decay_y]) = if stream {
                (rates, decays)
            } else {
                ([REST_RATE; 2], [rest; 2])
            };
            let [guide_x, guide_y] = &mut dot.guide;
            guide_x.follow(tx, rate_x, dt, decay_x);
            guide_y.follow(ty, rate_y, dt, decay_y);
            let (left, above) = (guide_x.at - tx, guide_y.at - ty);

            // A slow shared current: neighbours drift together, and it fades to nothing on arrival.
            let (mut x, mut y) = (guide_x.at, guide_y.at);
            let travel = if stream {
                (left.hypot(above) / (scene.height * 0.4)).min(1.)
            } else {
                0.
            };
            dot.travel += (travel - dot.travel) * color;
            if stream {
                let reach = dot.travel * swell;
                x += reach * ((y * 0.022 + time * 2.4).sin() + (noise(n + 9.) - 0.5) * 1.1);
                y += reach * ((x * 0.016 - time * 2.).cos() - 0.7 + (noise(n + 17.) - 0.5) * 1.5);
            }
            let off_x = dot.x.follow(x, FOLLOW_RATE, dt, follow);
            let off_y = dot.y.follow(y, FOLLOW_RATE, dt, follow);
            dot.r += (tr - dot.r) * (1. - rest);

            if left.abs() + above.abs() + off_x.abs() + off_y.abs() > 0.08
                || dot.x.speed.abs() + dot.y.speed.abs() > 1.
                || dot.travel > 0.004
            {
                active = true;
            } else if !waiting && !self.away {
                dot.stream = false;
            }
        }

        let mut ease = |value: &mut f32, goal: f32, rate: f32| {
            *value = goal + (*value - goal) * (-rate * dt).exp();
            active |= (*value - goal).abs() > 0.004;
        };
        ease(&mut self.dim, if scene.has_range { 1. } else { 0. }, 10.);
        let (axis, rate) = if self.away { (1., 5.) } else { (0., 12.) };
        ease(&mut self.axis, axis, rate);
        if let Some(goal) = scene.brush {
            if self.brush_alpha < 0.02 {
                self.brush = goal;
            }
            ease(&mut self.brush.left, goal.left, BOX_RATE);
            ease(&mut self.brush.right, goal.right, BOX_RATE);
            ease(&mut self.brush.top, goal.top, BOX_RATE);
        }
        let shown = if scene.brush.is_some() { 1. } else { 0. };
        ease(&mut self.brush_alpha, shown, 22.);
        active
    }

    /// Jumps to the end, for reduced motion and resizes. Colors land with it.
    pub fn finish(&mut self, scene: &Scene) {
        self.settle(self.target.clone());
        for (i, dot) in self.dots.iter_mut().enumerate() {
            dot.heat = if scene.mask[i] { 1. } else { 0. };
            dot.lit = if scene.hover == Some((scene.bin)(i)) {
                1.
            } else {
                0.
            };
            dot.stream &= self.away;
        }
        self.dim = if scene.has_range { 1. } else { 0. };
        self.axis = if self.away { 1. } else { 0. };
        self.brush = scene.brush.unwrap_or(self.brush);
        self.brush_alpha = if scene.brush.is_some() { 1. } else { 0. };
    }

    /// Changes where it is heading without setting off, for a [`finish`](Self::finish).
    pub fn retarget(&mut self, layout: Rc<Layout>, away: bool) {
        self.target = layout;
        self.away = away;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: [f32; 3] = [10., 90., 2.];
    const YEAR: [f32; 3] = [80., 20., 3.];

    fn scene(mask: &[bool]) -> Scene<'_> {
        Scene {
            mask,
            bin: &|i| i,
            hover: None,
            has_range: mask.contains(&true),
            brush: None,
            height: 100.,
        }
    }

    fn run(sim: &mut Simulation, mask: &[bool]) -> usize {
        (1..=600)
            .find(|_| !sim.step(&scene(mask), 0.016))
            .expect("the dots never came to rest")
    }

    #[test]
    fn dots_rain_down_pour_out_and_come_home() {
        let home = Rc::new(vec![HOME, [20., 90., 2.]]);
        let away = Rc::new(vec![YEAR, [20., 95., 2.]]);
        let mut sim = Simulation::new(2);
        sim.rain(home.clone(), 100.);
        assert!(sim.dots.iter().all(|dot| dot.center()[1] < 0.));
        run(&mut sim, &[false, false]);
        let near = |dot: &Particle, [x, y, _]: [f32; 3]| {
            let [at_x, at_y] = dot.center();
            assert!((at_x - x).abs() + (at_y - y).abs() < 0.1, "{at_x}, {at_y}");
        };
        near(&sim.dots[0], HOME);

        let mask = [true, false];
        sim.pour(away, true, &mask, &[0., 0.]);
        // Turned around halfway, it doesn't jump.
        for _ in 0..12 {
            sim.step(&scene(&mask), 0.016);
        }
        let before = sim.dots[0].center();
        sim.pour(home, false, &mask, &[0., 0.]);
        sim.step(&scene(&mask), 0.001);
        let after = sim.dots[0].center();
        assert!((before[0] - after[0]).abs() + (before[1] - after[1]).abs() < 1.);
        run(&mut sim, &mask);
        near(&sim.dots[0], HOME);
        assert!(!sim.dots[0].streams());
        assert!(sim.dots[0].heat > 0.98 && sim.dots[1].heat < 0.02);
    }

    /// Computed by beUI's `noise` in JavaScript.
    #[test]
    fn noise_matches_javascript() {
        for (n, expected) in NOISE {
            assert!((noise(n) - expected).abs() < 1e-5, "{n}: {}", noise(n));
        }
    }

    const NOISE: [(f64, f32); 3] = [(0.5, 0.272594), (17., 0.434196), (7003., 0.659395)];
}
