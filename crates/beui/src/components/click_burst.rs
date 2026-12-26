//! Click burst.

use crate::{
    env,
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{ClickEvent, Point, deferred};
use std::{f32::consts::TAU, rc::Rc};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Wraps anything that can be clicked and throws a small burst of stars and dots from each click.
/// What it wraps keeps its own behaviour. With reduced motion nothing is drawn.
///
/// It can't tell when what it wraps is disabled: pass that to [`disabled`](Self::disabled) too.
///
/// ```
/// # use beui::{click_burst::ClickBurst, prelude::*};
/// ClickBurst::new("save").child(div().id("button").on_click(|_, _, _| {}).child(text("Save")));
/// ```
#[derive(IntoElement)]
pub struct ClickBurst {
    id: ElementId,
    disabled: bool,
    origin: BurstOrigin,
    count: usize,
    spread: f32,
    colors: Vec<Hsla>,
    on_click: Option<OnClick>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

/// Where a [`ClickBurst`] starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BurstOrigin {
    /// Where it was clicked, or the centre when that was done with the keyboard.
    #[default]
    Pointer,
    /// The centre of what is wrapped.
    Center,
}

impl ClickBurst {
    /// Draws nothing by itself; add the button or anything else that is clicked as a child. Its
    /// bursts are kept under `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            disabled: false,
            origin: BurstOrigin::default(),
            count: 12,
            spread: 34.,
            colors: Vec::new(),
            on_click: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Stops clicks from bursting, for example while they uncheck a task instead of checking it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Where bursts start, [`BurstOrigin::Pointer`] by default.
    pub fn origin(mut self, origin: BurstOrigin) -> Self {
        self.origin = origin;
        self
    }

    /// How many pieces fly out, 12 by default.
    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    /// How far the pieces fly in pixels, 34 by default.
    pub fn spread(mut self, spread: impl Into<Pixels>) -> Self {
        self.spread = f32::from(spread.into());
        self
    }

    /// The pieces' colors, in turn. Green, amber, sky and the theme's primary color by default.
    pub fn colors(mut self, colors: impl IntoIterator<Item = impl Into<Hsla>>) -> Self {
        self.colors = colors.into_iter().map(Into::into).collect();
        self
    }

    /// Called on each click, whether it bursts or not.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for ClickBurst {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ClickBurst {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const FLY_SECONDS: f32 = 0.6;
/// When a burst's slowest piece has finished.
const LIFE_SECONDS: f32 = 0.76;
/// A four-point star with concave sides, in a 24 unit box.
const STAR: &str = "M12 0C12.6 7.4 16.6 11.4 24 12C16.6 12.6 12.6 16.6 12 24C11.4 16.6 7.4 12.6 0 12C7.4 11.4 11.4 7.4 12 0Z";
const DOT: &str = "M0 12a12 12 0 1 0 24 0a12 12 0 1 0-24 0Z";

#[derive(Clone, Debug)]
struct Piece {
    /// Where it flies to.
    x: f32,
    y: f32,
    star: bool,
    size: f32,
    /// Degrees.
    spin: f32,
    color: Hsla,
    delay: f32,
}

fn pieces(
    count: usize,
    spread: f32,
    colors: &[Hsla],
    mut random: impl FnMut() -> f32,
) -> Vec<Piece> {
    (0..count)
        .map(|index| {
            // Even angles with a little jitter, so that it is round but not mechanical.
            let angle = index as f32 / count as f32 * TAU + (random() - 0.5) * 0.5;
            let distance = spread * (0.55 + random() * 0.55);
            let star = index % 3 != 2;
            Piece {
                x: angle.cos() * distance,
                y: angle.sin() * distance,
                star,
                size: if star {
                    7. + random() * 4.
                } else {
                    3. + random() * 1.5
                },
                spin: (random() - 0.5) * 160.,
                color: colors[index % colors.len()],
                delay: random() * 0.06,
            }
        })
        .collect()
}

#[derive(Clone)]
struct Burst {
    id: usize,
    at: Point<Pixels>,
    pieces: Rc<[Piece]>,
}

#[derive(Default)]
struct State {
    next: usize,
    bursts: Vec<Burst>,
    /// Whether Enter or Space went down in here.
    pressed: bool,
}

impl RenderOnce for ClickBurst {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State::default());
            let bounds = bounds_tracker("bounds", window, cx);
            let bursts = state.read(cx).bursts.clone();
            let flying: Vec<_> = bursts
                .into_iter()
                .filter_map(|burst| {
                    let run_for = Some(LIFE_SECONDS);
                    let seconds = motion::elapsed(("burst", burst.id), (), run_for, window, cx);
                    (seconds < LIFE_SECONDS).then_some((burst, seconds))
                })
                .collect();
            state.update(cx, |state, _| {
                state.bursts = flying.iter().map(|(burst, _)| burst.clone()).collect();
            });

            let colors = if self.colors.is_empty() {
                let [green, amber, sky] = [0x10b981, 0xf59e0b, 0x38bdf8].map(|c| rgb(c).into());
                vec![green, amber, sky, cx.theme().primary]
            } else {
                self.colors
            };
            let (count, spread, origin) = (self.count, self.spread, self.origin);
            let bursting = !self.disabled && !motion::reduced_motion(cx);
            let (fired, area) = (state.clone(), bounds.clone());
            let fire = Rc::new(move |at: Option<Point<Pixels>>, cx: &mut App| {
                let Some(area) = area.get(cx).filter(|_| bursting) else {
                    return;
                };
                let at = at.filter(|_| origin == BurstOrigin::Pointer);
                let at = at.unwrap_or_else(|| area.center()) - area.origin;
                let pieces = pieces(count, spread, &colors, || env::random(cx)).into();
                fired.update(cx, |state, cx| {
                    let id = state.next;
                    state.next += 1;
                    state.bursts.push(Burst { id, at, pieces });
                    cx.notify();
                });
            });
            let (keyboard, down) = (fire.clone(), state.clone());
            let on_click = self.on_click.map(Rc::new);
            let on_key = on_click.clone();
            let area = bounds.clone();
            let activates = |keystroke: &gpui::Keystroke| {
                matches!(keystroke.key.as_str(), "enter" | "space")
                    && !keystroke.modifiers.modified()
            };
            let mut wrapper = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .on_click(move |event, window, cx| {
                    if let Some(on_click) = &on_click {
                        on_click(event, window, cx);
                    }
                    fire(Some(event.position()), cx);
                })
                // What it wraps has the focus, so its clicks from the keyboard don't come here.
                .on_key_down(move |event, _, cx| {
                    let pressed = activates(&event.keystroke);
                    down.update(cx, |state, _| state.pressed = pressed);
                })
                .on_key_up(move |event, window, cx| {
                    let pressed = state.update(cx, |state, _| std::mem::take(&mut state.pressed));
                    if !pressed || !activates(&event.keystroke) {
                        return;
                    }
                    if let Some(on_click) = &on_key {
                        let button = match event.keystroke.key.as_str() {
                            "enter" => gpui::KeyboardButton::Enter,
                            _ => gpui::KeyboardButton::Space,
                        };
                        let bounds = area.get(cx).unwrap_or_default();
                        let click = gpui::KeyboardClickEvent { button, bounds };
                        on_click(&ClickEvent::Keyboard(click), window, cx);
                    }
                    keyboard(None, cx);
                })
                .child(bounds.probe())
                .children(self.children);
            wrapper.style().refine(&self.style);
            wrapper.when(!flying.is_empty(), |this| {
                let burst = drawing(move |bounds, window, _| {
                    for (burst, seconds) in &flying {
                        paint(bounds.origin + burst.at, &burst.pieces, *seconds, window);
                    }
                });
                // Above what comes after it too, as a positioned element is in CSS.
                this.child(deferred(burst.cover()))
            })
        })
    }
}

fn paint(origin: Point<Pixels>, pieces: &[Piece], seconds: f32, window: &mut Window) {
    for piece in pieces {
        let t = ((seconds - piece.delay) / FLY_SECONDS).clamp(0., 1.);
        let out = Ease::OUT.at(t);
        let opacity = motion::keyframes(&[0., 1., 0.], &[], Ease::LINEAR, Ease::OUT.at(t));
        if opacity <= 0. {
            continue;
        }
        let scale = motion::keyframes(&[0.4, 1., 0.5], &[], Ease::OUT, t);
        let radius = piece.size * scale / 2.;
        let corner = point(px(piece.x * out - radius), px(piece.y * out - radius));
        let at = Placement {
            pivot: [12., 12.],
            ..Placement::at(origin + corner, radius / 12.).rotated(piece.spin * out)
        };
        let shape = SvgPath::parse(if piece.star { STAR } else { DOT });
        shape.fill(at, alpha(piece.color, opacity), window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, FocusHandle, Modifiers, Render, TestAppContext, VisualTestContext};
    use std::cell::RefCell;

    struct Stage {
        focus: FocusHandle,
        enabled: bool,
        /// Whether each click came from the keyboard: what is wrapped, and the wrapper.
        heard: Rc<RefCell<[Vec<bool>; 2]>>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let listen = |at: usize| {
                let heard = self.heard.clone();
                move |event: &ClickEvent, _: &mut Window, _: &mut App| {
                    let keyboard = matches!(event, ClickEvent::Keyboard(_));
                    heard.borrow_mut()[at].push(keyboard);
                }
            };
            let button = div()
                .id("button")
                .size_10()
                .track_focus(&self.focus)
                .on_click(listen(0));
            ClickBurst::new("burst")
                .disabled(!self.enabled)
                .on_click(listen(1))
                .child(button)
        }
    }

    fn enter(cx: &mut VisualTestContext) {
        cx.simulate_keystrokes("enter");
        let keystroke = gpui::Keystroke::parse("enter").unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
    }

    #[gpui::test]
    fn it_hears_every_click_once(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let heard = Rc::new(RefCell::default());
        let (stage, cx) = cx.add_window_view(|_, cx| Stage {
            focus: cx.focus_handle(),
            enabled: true,
            heard: heard.clone(),
        });
        for enabled in [true, false] {
            stage.update(cx, |stage, cx| {
                stage.enabled = enabled;
                cx.notify();
            });
            cx.run_until_parked();
            for _ in 0..3 {
                cx.simulate_click(point(px(20.), px(20.)), Modifiers::default());
            }
            let focus = stage.read_with(cx, |stage, _| stage.focus.clone());
            cx.update(|window, cx| window.focus(&focus, cx));
            enter(cx);
            // A key that went down elsewhere is no click.
            let keystroke = gpui::Keystroke::parse("enter").unwrap();
            cx.simulate_event(gpui::KeyUpEvent { keystroke });
            let clicks = std::mem::take(&mut *heard.borrow_mut());
            assert_eq!(clicks, [0, 1].map(|_| vec![false, false, false, true]));
        }
    }

    #[test]
    fn pieces_go_all_around_and_stay_within_reach() {
        let colors = [gpui::red(), gpui::blue()];
        for chance in [0., 0.5, 0.999] {
            let pieces = pieces(12, 40., &colors, || chance);
            assert_eq!(pieces.iter().filter(|piece| piece.star).count(), 8);
            assert_eq!(pieces[3].color, colors[1]);
            for (index, piece) in pieces.iter().enumerate() {
                let distance = piece.x.hypot(piece.y);
                assert!((21.9..=44.1).contains(&distance), "{distance}");
                let off = piece.y.atan2(piece.x) - index as f32 / 12. * TAU;
                assert!((off + 0.26).rem_euclid(TAU) <= 0.52, "{off}");
            }
        }
    }

    #[test]
    fn no_pieces() {
        assert!(pieces(0, 40., &[gpui::red()], || 0.5).is_empty());
    }
}
