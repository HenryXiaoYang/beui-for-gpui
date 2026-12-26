use super::{Button, ButtonSize, ButtonVariant};
use crate::{interaction::focus_visible, prelude::*, shader};
use gpui::{ClickEvent, FocusHandle};

/// The rim's gradient and the reflection that sweeps over it, inside a pill.
///
/// `uniforms[0]` is how far the gradient has drifted and how far the reflection has swept, both as
/// fractions of their own widths.
const CHROME: &str = "
fn pill(p: vec2<f32>, size: vec2<f32>) -> f32 {
    let r = min(size.x, size.y) * 0.5;
    let d = abs(p - size * 0.5) - size * 0.5 + r;
    return clamp(0.5 - (length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r) / px, 0.0, 1.0);
}

fn erf(x: f32) -> f32 {
    let a = abs(x);
    let r = 1.0 + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    let r2 = r * r;
    return sign(x) * (1.0 - 1.0 / (r2 * r2));
}

const SIGMA: f32 = 3.0;

// A Gaussian over a step and over a ramp that both start at 0.
fn step_blurred(x: f32) -> f32 {
    return 0.5 + 0.5 * erf(x / (SIGMA * 1.41421356));
}

fn ramp_blurred(x: f32) -> f32 {
    return x * step_blurred(x) + SIGMA * 0.39894228 * exp(-0.5 * x * x / (SIGMA * SIGMA));
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    var stops = array<vec2<f32>, 9>(
        vec2<f32>(0.0, 17.0), vec2<f32>(0.14, 115.0), vec2<f32>(0.26, 250.0),
        vec2<f32>(0.38, 82.0), vec2<f32>(0.5, 10.0), vec2<f32>(0.64, 163.0),
        vec2<f32>(0.75, 255.0), vec2<f32>(0.87, 64.0), vec2<f32>(1.0, 17.0),
    );
    let box = vec2<f32>(size.x * 1.36, size.y);
    let q = p - vec2<f32>(size.x * -0.18 + box.x * uniforms[0].x, 0.0);
    // 105 degrees.
    let toward = vec2<f32>(0.96592583, 0.25881905);
    let t = clamp(dot(q - box * 0.5, toward) / dot(box, toward) + 0.5, 0.0, 1.0);
    var level = stops[0].y;
    for (var i = 1; i < 9; i++) {
        let a = stops[i - 1];
        let b = stops[i];
        level = mix(level, b.y, clamp((t - a.x) / (b.x - a.x), 0.0, 1.0));
    }
    let metal = pill(q, box);
    var color = vec4<f32>(vec3<f32>(level / 255.0) * metal, metal);

    // White screened over anything is white painted over it.
    let width = size.x * 0.52;
    let left = size.x * -0.58 + width * uniforms[0].y;
    let x = p.x - left + (p.y - size.y * 0.5) * 0.21255656;
    let peak = width * 0.48;
    let rise = 1.0 / peak;
    let fall = 1.0 / (width - peak);
    let across = rise * ramp_blurred(x) - (rise + fall) * ramp_blurred(x - peak) + fall * ramp_blurred(x - width);
    let down = step_blurred(p.y) - step_blurred(p.y - size.y);
    let shine = clamp(across * down, 0.0, 1.0) * 0.25;
    color = vec4<f32>(shine) + color * (1.0 - shine);
    return color * pill(p, size);
}";

/// Seconds for the rim to drift there and back.
const DRIFT: f32 = 8.;
const SWEEP: Transition = Transition::tween(0.9, Ease::OUT);

/// A [`Button`] with a rim of drifting chrome, which a reflection crosses on hover.
///
/// ```
/// # use beui::{button::MetallicButton, prelude::*};
/// MetallicButton::new("continue").label("Continue").child(lucide::ARROW_UP_RIGHT);
/// ```
#[derive(IntoElement)]
pub struct MetallicButton {
    button: Button,
    children: Vec<AnyElement>,
    paused: bool,
}

impl MetallicButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            button: Button::new(id).variant(ButtonVariant::Ghost),
            children: Vec::new(),
            paused: false,
        }
    }

    /// Adds a text child, and names the button for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.button.aria_label.get_or_insert(label.clone());
        self.child(text(label).nowrap())
    }

    /// Stops the reflections and keeps the rim.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }
}

forward!(MetallicButton:
    aria_label(label: impl Into<SharedString>),
    size(size: ButtonSize),
    press_scale(scale: f32),
    sound(),
    disabled(disabled: bool),
    track_focus(focus: &FocusHandle),
    on_click(handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static),
);

impl ParentElement for MetallicButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for MetallicButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl RenderOnce for MetallicButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            mut button,
            children,
            paused,
        } = self;
        window.with_id(button.id.clone(), |window| {
            let pointer = pointer("over", window, cx);
            let hovered = pointer.hovered && !button.disabled;
            let still = paused || motion::reduced_motion(cx);
            let drift = if still {
                0.
            } else {
                let cycle = motion::elapsed("drift", (), None, window, cx) / DRIFT;
                motion::keyframes(&[0., 0.13, 0.], &[], Ease::IN_OUT, cycle.fract())
            };
            let (swept, transition) = if hovered && !still {
                (3.1, SWEEP)
            } else {
                (0., Transition::NONE)
            };
            let sweep = animated("sweep", swept, transition, window, cx);
            let face = if hovered {
                alpha(theme.muted, 0.4)
            } else {
                theme.background
            };
            let face = animated("face", face, Transition::CSS, window, cx);
            let focus = match button.focus.take() {
                Some(focus) => focus,
                None => window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone(),
            };
            let focused = focus_visible("focus-visible", &focus, window, cx);
            let rings = focused
                .then(|| [ring(2., gpui::white()), ring(4., theme.ring)])
                .into_iter()
                .flatten();
            let glow = shadow(0., 8., 22., 0., gpui::black().opacity(0.16));

            let mut style = StyleRefinement::default()
                .relative()
                .bg(gpui::transparent_black())
                .text_color(theme.foreground);
            gpui::Refineable::refine(&mut style, &button.style);
            button.style = style;
            button.track_focus(&focus).children([
                box_shadow(px(9999.), rings.chain([glow])).into_any_element(),
                shader(CHROME)
                    .uniforms([[drift, sweep, 0., 0.]])
                    .cover()
                    .into_any_element(),
                div()
                    .absolute()
                    .inset(px(2.))
                    .rounded_full()
                    .bg(face)
                    .child(box_shadow(
                        px(9999.),
                        [
                            shadow(0., 1., 0., 0., gpui::white().opacity(0.28)).inset(),
                            shadow(0., -1., 0., 0., gpui::black().opacity(0.16)).inset(),
                        ],
                    ))
                    .into_any_element(),
                pointer.track(div().id("over")).cover().into_any_element(),
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .children(children)
                    .into_any_element(),
            ])
        })
    }
}
