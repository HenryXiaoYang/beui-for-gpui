//! Runs the dots, from beUI's `use-dots.ts`: a render only sets targets, and the loop sleeps once
//! they rest.

use super::{
    BinRange, Selection,
    model::{Grid, Layout, Model, histogram_layout, timeline_layout},
    paint::Painted,
    simulation::{BrushBox, Scene, Simulation},
};
use std::rc::Rc;

/// Space above the pile, and below it in the way beUI counts.
pub(super) const PAD: f32 = 6.;

/// What a render asks for.
#[derive(Clone, PartialEq)]
pub(super) struct Pose {
    pub size: (f32, f32),
    pub released: bool,
    pub range: Option<BinRange>,
    pub hover: Option<usize>,
    pub brush: Option<BrushBox>,
}

struct Awake {
    /// When it was woken, or last moved.
    since: f64,
    moved: bool,
}

#[derive(Default)]
pub(super) struct Dots {
    pub sim: Simulation,
    model: Option<Rc<Model>>,
    pose: Option<Pose>,
    /// The pile, for a size.
    home: Option<((f32, f32), Rc<Layout>)>,
    started: bool,
    awake: Option<Awake>,
    /// Whether there is anything to show yet.
    pub shown: bool,
    /// How they were painted since they last moved. Anything else in the window can have them
    /// painted again and again.
    pub painted: Option<Painted>,
}

impl Dots {
    /// Moves on to `now`, in seconds. Returns whether it wants another frame.
    pub fn frame(
        &mut self,
        model: &Rc<Model>,
        pose: Pose,
        selection: &Selection,
        visible: bool,
        still: bool,
        now: f64,
    ) -> bool {
        let same = (self.model.as_ref()).is_some_and(|known| Rc::ptr_eq(known, model));
        if !same {
            *self = Self {
                sim: Simulation::new(model.dots.len()),
                model: Some(model.clone()),
                ..Default::default()
            };
        }
        let (width, height) = pose.size;
        if width <= 0. || height <= 0. {
            return false;
        }
        let before = self.pose.replace(pose.clone());
        let bin = |i: usize| model.dots[i].bin;
        let scene = Scene {
            mask: &selection.mask,
            bin: &bin,
            hover: pose.hover,
            has_range: pose.range.is_some(),
            brush: pose.brush,
            height,
        };

        if !self.started {
            if !visible {
                return false;
            }
            self.started = true;
            let home = self.home(model, pose.size);
            if still {
                self.sim.settle(home);
            } else {
                self.sim.rain(home, height);
            }
            // Released before the pile first came into view: go on to the timeline.
            if pose.released {
                let timeline = timeline(model, selection, pose.size);
                self.sim
                    .pour(timeline, true, &selection.mask, &selection.rank);
            }
            self.wake(now);
        } else if before.as_ref() != Some(&pose) {
            let resized = before
                .as_ref()
                .is_none_or(|before| before.size != pose.size);
            let turned = before.is_none_or(|before| before.released != pose.released);
            if resized || turned {
                let layout = if pose.released {
                    timeline(model, selection, pose.size)
                } else {
                    self.home(model, pose.size)
                };
                if resized {
                    self.sim.retarget(layout, pose.released);
                    self.sim.finish(&scene);
                    self.painted = None;
                } else {
                    let (mask, rank) = (&selection.mask, &selection.rank);
                    self.sim.pour(layout, pose.released, mask, rank);
                }
            }
            self.wake(now);
        }

        if still && self.awake.take().is_some() {
            self.sim.finish(&scene);
            (self.shown, self.painted) = (true, None);
        }
        if let Some(awake) = &mut self.awake
            && now > awake.since
        {
            // A dropped frame slows the motion down a little rather than skipping ahead.
            let dt = if awake.moved {
                (now - awake.since).min(1. / 30.) as f32
            } else {
                1. / 60.
            };
            (awake.since, awake.moved) = (now, true);
            if !self.sim.step(&scene, dt) {
                self.sim.finish(&scene);
                self.awake = None;
            }
            (self.shown, self.painted) = (true, None);
        }
        self.awake.is_some()
    }

    fn wake(&mut self, now: f64) {
        self.awake.get_or_insert(Awake {
            since: now,
            moved: false,
        });
    }

    fn home(&mut self, model: &Model, size: (f32, f32)) -> Rc<Layout> {
        match &self.home {
            Some((known, home)) if *known == size => home.clone(),
            _ => {
                let (width, height) = size;
                let home = histogram_layout(model, width, height - 1., pile_height(height));
                let home = Rc::new(home);
                self.home = Some((size, home.clone()));
                home
            }
        }
    }
}

fn pile_height(height: f32) -> f32 {
    (height - PAD * 2.).max(1.)
}

/// How the pile's columns are filled.
pub(super) fn pile_grid(model: &Model, (width, height): (f32, f32)) -> Grid {
    let column = width / model.bins.len() as f32;
    Grid::fit(column, pile_height(height), model.max_count, f32::INFINITY)
}

fn timeline(model: &Model, selection: &Selection, size: (f32, f32)) -> Rc<Layout> {
    let (width, height) = size;
    Rc::new(timeline_layout(
        model,
        &selection.mask,
        width,
        height - 1.,
        timeline_base(height),
        height * 0.34,
        pile_grid(model, size).pitch * 3.,
    ))
}

/// Where the years stand.
pub(super) fn timeline_base(height: f32) -> f32 {
    height * 0.5
}
