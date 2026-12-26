use super::*;
use gpui::{Context, HeadlessAppContext, Render, WindowHandle};
use std::{sync::Arc, time::Duration};

#[test]
fn levels_stay_in_range() {
    assert_eq!(level(f32::NAN), 0.);
    assert_eq!(level(-1.), 0.);
    assert_eq!(level(7.), 1.);
    assert_eq!(audio_level(&[]), 0.);
    assert!((audio_level(&[0.1, -0.1, 0.1, -0.1]) - 0.3).abs() < 1e-6);
    assert_eq!(audio_level(&[1., -1.]), 1.);
}

#[test]
fn time_passes_only_while_it_moves() {
    let mut clock = Clock::default();
    assert_eq!(clock.step(5., Some(1.)), 0.);
    assert!((clock.step(5.016, Some(2.)) - 0.032).abs() < 1e-6);
    // A long gap counts as one slow frame.
    assert!((clock.step(9., Some(1.)) - 0.082).abs() < 1e-6);
    assert!((clock.step(9.1, None) - 0.082).abs() < 1e-6);
    assert!((clock.step(9.2, Some(1.)) - 0.082).abs() < 1e-6);
}

struct Stage {
    level: Entity<f32>,
    /// How far down the orb is.
    top: f32,
    paused: bool,
    speed: f32,
    renders: usize,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        let orb = VoiceOrb::new("orb")
            .activity(self.level.clone())
            .paused(self.paused)
            .speed(self.speed);
        div()
            .size_full()
            .overflow_hidden()
            .pt(px(self.top))
            .child(orb)
    }
}

/// A window with effects, without which the orb is only a message.
struct Rig {
    cx: HeadlessAppContext,
    window: WindowHandle<Stage>,
}

impl Rig {
    fn stage<R>(&mut self, read: impl FnOnce(&mut Stage, &mut Context<Stage>) -> R) -> R {
        let window = self.window;
        window
            .update(&mut self.cx, |stage, _, cx| read(stage, cx))
            .expect("an open window")
    }

    /// Lets frames pass, and says how many asked for another one.
    fn wait(&mut self, frames: usize) -> usize {
        (0..frames)
            .filter(|_| {
                self.cx.advance_clock(Duration::from_millis(16));
                let frame = |_, window: &mut Window, cx: &mut App| window.simulate_next_frame(cx);
                let asked = self.cx.update_window(self.window.into(), frame);
                asked.expect("an open window") > 0
            })
            .count()
    }

    /// Lets 60 frames pass, each with a new level, and says how often the view was rendered.
    fn talk(&mut self) -> usize {
        let before = self.stage(|stage, _| stage.renders);
        for frame in 0..60 {
            let level = self.stage(|stage, _| stage.level.clone());
            self.cx.update(|cx| {
                level.update(cx, |level, cx| {
                    *level = (frame % 7) as f32 / 7.;
                    cx.notify();
                })
            });
            self.wait(1);
        }
        self.stage(|stage, _| stage.renders) - before
    }

    /// Changes the stage and lets everything settle.
    fn change(&mut self, change: impl FnOnce(&mut Stage)) {
        self.stage(|stage, cx| {
            change(stage);
            cx.notify();
        });
        self.wait(240);
    }
}

#[test]
fn it_costs_nothing_out_of_sight_or_paused() {
    let mut cx = beui_enhance::headless_app(Arc::new(()));
    cx.update(crate::init);
    let window = cx.open_window(size(px(400.), px(400.)), |_, cx| {
        cx.new(|cx| Stage {
            level: cx.new(|_| 0.),
            top: 0.,
            paused: false,
            speed: 1.,
            renders: 0,
        })
    });
    let window = window.expect("a window");
    let mut rig = Rig { cx, window };
    rig.wait(2);
    assert_eq!(rig.wait(10), 10, "it breathes");
    // A new level costs at most one render next to the one that is due.
    let loud = rig.talk();
    assert!((60..=120).contains(&loud), "{loud}");

    rig.change(|stage| stage.top = 900.);
    assert_eq!((rig.wait(10), rig.talk()), (0, 0), "out of sight");
    rig.change(|stage| stage.top = 0.);
    assert_eq!(rig.wait(10), 10, "back in sight");
    rig.change(|stage| stage.paused = true);
    assert_eq!((rig.wait(10), rig.talk()), (0, 0), "paused");

    // Held still it moves with the voice only, also when it comes back into sight.
    rig.change(|stage| (stage.paused, stage.speed) = (false, 0.));
    assert_eq!(rig.wait(10), 0);
    assert!(rig.talk() >= 60);
    rig.change(|stage| stage.top = 900.);
    assert_eq!(rig.talk(), 0);
    rig.change(|stage| stage.top = 0.);
    assert!(rig.talk() >= 60);
}
