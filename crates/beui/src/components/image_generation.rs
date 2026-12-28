//! Image Generation.

mod dither;

use crate::{
    Filter, Transform, in_sight::in_sight, interaction::focus_visible, motion::SPRING_PRESS,
    prelude::*, shared::agent::icon_swap,
};
use dither::Dither;
use gpui::Role;
use std::rc::Rc;

type OnRetry = Rc<dyn Fn(&mut Window, &mut App)>;

/// How far a picture has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageGenerationStatus {
    /// Waits for its turn. Looks like [`Generating`](Self::Generating) but for the text.
    Queued,
    /// Drifting dots hide the picture.
    #[default]
    Generating,
    /// The picture shows through the dots, still blurred.
    Refining,
    /// The picture alone, sharp and at full strength, with a check at the status.
    Complete,
    /// The picture faded and without dots, a red status, and a retry button if there is an
    /// [`on_retry`](ImageGeneration::on_retry).
    Error,
}

impl ImageGenerationStatus {
    fn active(self) -> bool {
        matches!(self, Self::Queued | Self::Generating | Self::Refining)
    }

    /// The media's blur, saturation, opacity and scale.
    fn media(self) -> [f32; 4] {
        match self {
            Self::Queued => [4., 0.75, 0., 1.02],
            Self::Generating => [3., 0.85, 0., 1.015],
            Self::Refining => [1.5, 0.95, 0.62, 1.005],
            Self::Complete => [0., 1., 1., 1.],
            Self::Error => [2., 0.5, 0.28, 1.],
        }
    }

    /// How much of the dots shows.
    fn dither(self) -> f32 {
        match self {
            Self::Queued | Self::Generating => 1.,
            Self::Refining => 0.48,
            Self::Complete | Self::Error => 0.,
        }
    }
}

/// The component's own texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageGenerationLabels {
    /// Shown under the picture while it is queued, "Waiting to generate" by default.
    pub queued: SharedString,
    /// Shown under the picture while it is generated, "Generating image" by default.
    pub generating: SharedString,
    /// Shown under the picture while it is refined, "Refining details" by default.
    pub refining: SharedString,
    /// Shown under the picture once it is complete, "Image ready" by default.
    pub complete: SharedString,
    /// Shown in red under the picture when it failed, "Generation failed" by default.
    pub error: SharedString,
    /// Names the picture for screen readers if it has a prompt and no
    /// [`aria_label`](ImageGeneration::aria_label), "{status}: {prompt}" by default.
    pub label_with_prompt: SharedString,
    /// Writes the prompt under the status, "“{prompt}”" by default.
    pub quoted_prompt: SharedString,
    /// Text of the button that [`on_retry`](ImageGeneration::on_retry) adds, "Try again" by
    /// default.
    pub retry: SharedString,
}

impl Default for ImageGenerationLabels {
    fn default() -> Self {
        Self {
            queued: "Waiting to generate".into(),
            generating: "Generating image".into(),
            refining: "Refining details".into(),
            complete: "Image ready".into(),
            error: "Generation failed".into(),
            label_with_prompt: "{status}: {prompt}".into(),
            quoted_prompt: "“{prompt}”".into(),
            retry: "Try again".into(),
        }
    }
}

impl ImageGenerationLabels {
    fn status(&self, status: ImageGenerationStatus) -> &SharedString {
        match status {
            ImageGenerationStatus::Queued => &self.queued,
            ImageGenerationStatus::Generating => &self.generating,
            ImageGenerationStatus::Refining => &self.refining,
            ImageGenerationStatus::Complete => &self.complete,
            ImageGenerationStatus::Error => &self.error,
        }
    }

    fn described(&self, status: &str, prompt: &str) -> String {
        // The prompt comes last, because it may hold anything.
        self.label_with_prompt
            .replace("{status}", status)
            .replace("{prompt}", prompt)
    }
}

/// A place for a picture that is being made. It has its final size from the start, shows a field
/// of drifting dots that follow the pointer, lets the picture come through as it is refined, and
/// says below how far it is.
///
/// The child is the picture. It should fill its place: `gpui::img(..).size_full()` with
/// `object_fit(ObjectFit::Cover)`. `Styled` applies to the whole component.
///
/// ```
/// # use beui::{image_generation::*, prelude::*};
/// ImageGeneration::new("cover")
///     .prompt("a quiet mountain landscape at sunset")
///     .status(ImageGenerationStatus::Refining)
///     .child(gpui::img("preview.png").size_full());
/// ```
#[derive(IntoElement)]
pub struct ImageGeneration {
    id: ElementId,
    children: Vec<AnyElement>,
    status: ImageGenerationStatus,
    label: Option<SharedString>,
    prompt: Option<SharedString>,
    resolution: SharedString,
    aspect_ratio: f32,
    fluid: bool,
    interactive: bool,
    status_text: Option<SharedString>,
    show_status: bool,
    on_retry: Option<OnRetry>,
    labels: ImageGenerationLabels,
    style: StyleRefinement,
}

impl ImageGeneration {
    /// `id` is unique among its siblings: the state of its animations is kept under it. Add the
    /// picture as a child.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            status: ImageGenerationStatus::default(),
            label: None,
            prompt: None,
            resolution: "1024 × 1024".into(),
            aspect_ratio: 1.,
            fluid: false,
            interactive: true,
            status_text: None,
            show_status: true,
            on_retry: None,
            labels: ImageGenerationLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// How far the picture is, [`ImageGenerationStatus::Generating`] by default.
    pub fn status(mut self, status: ImageGenerationStatus) -> Self {
        self.status = status;
        self
    }

    /// Describes the picture to assistive technology, instead of the status and the prompt.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The prompt, shown in quotes under the status.
    pub fn prompt(mut self, prompt: impl Into<SharedString>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// The badge in the corner, "1024 × 1024" by default. Nothing shows for an empty text.
    pub fn resolution(mut self, resolution: impl Into<SharedString>) -> Self {
        self.resolution = resolution.into();
        self
    }

    /// Width divided by height, 1 by default.
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.aspect_ratio = ratio;
        self
    }

    /// Fills its container instead of being at most 208px wide.
    pub fn fluid(mut self, fluid: bool) -> Self {
        self.fluid = fluid;
        self
    }

    /// Whether the dots follow the pointer, which they do by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// What it says instead of the name of the current status.
    pub fn status_text(mut self, text: impl Into<SharedString>) -> Self {
        self.status_text = Some(text.into());
        self
    }

    /// Whether the status shows under the picture, which it does by default.
    pub fn show_status(mut self, show: bool) -> Self {
        self.show_status = show;
        self
    }

    /// Adds a button to try again, which shows when the status is an error.
    pub fn on_retry(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }

    /// Replaces the texts for each status, which are in English by default.
    /// [`status_text`](Self::status_text) wins over them.
    pub fn labels(mut self, labels: ImageGenerationLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for ImageGeneration {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ImageGeneration {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `seconds` with beUI's ease out, or no time at all with reduced motion.
fn tween(seconds: f32, cx: &App) -> Transition {
    let seconds = if motion::reduced_motion(cx) {
        0.
    } else {
        seconds
    };
    Transition::tween(seconds, Ease::OUT)
}

impl RenderOnce for ImageGeneration {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let status_text = self
                .status_text
                .clone()
                .unwrap_or(self.labels.status(self.status).clone());
            let active = self.status.active();
            let label = match (&self.label, &self.prompt) {
                (Some(label), _) => label.clone(),
                (None, Some(prompt)) => self.labels.described(&status_text, prompt).into(),
                (None, None) => status_text.clone(),
            };
            let picture = div()
                .id("picture")
                .role(Role::Image)
                .aria_label(label)
                .relative()
                .w_full()
                .aspect_ratio(self.aspect_ratio)
                .rounded_2xl()
                .bg(theme.muted)
                .child(
                    effect(
                        div()
                            .cover()
                            .child(self.media(window, cx))
                            .children(self.dither(window, cx)),
                    )
                    .rounded(px(16.))
                    .clip(),
                )
                .when(!self.resolution.is_empty(), |this| {
                    this.child(
                        div()
                            .absolute()
                            .top_2()
                            .right_2()
                            .rounded_full()
                            .bg(alpha(theme.background, 0.75))
                            .px_2()
                            .py_0p5()
                            .mono()
                            .type_px(11., 16.5)
                            .text_color(theme.muted_foreground)
                            .child(text(self.resolution.clone()).tabular().nowrap()),
                    )
                });
            let says = self
                .show_status
                .then(|| self.status_line(status_text, window, cx));
            let quoted = self.prompt.as_ref().map(|prompt| {
                let quoted = self.labels.quoted_prompt.replace("{prompt}", prompt);
                div()
                    .mt_0p5()
                    .type_xs()
                    .text_color(theme.muted_foreground)
                    .child(text(quoted).truncate().id("prompt"))
            });
            let words = says.is_some() || quoted.is_some();
            let retry = self
                .on_retry
                .take()
                .filter(|_| self.status == ImageGenerationStatus::Error)
                .map(|on_retry| retry(on_retry, self.labels.retry.clone(), window, cx));
            let column = div()
                .w_full()
                .when(!self.fluid, |this| this.mx_auto().max_w(px(208.)))
                .child(picture)
                .when(words, |this| {
                    this.child(div().mt_3().children(says).children(quoted))
                })
                .children(retry);
            let mut root = div()
                .id(id)
                .role(Role::Group)
                .aria(move |node| {
                    if active {
                        node.set_busy();
                    }
                })
                .w_full()
                .child(column);
            root.style().refine(&self.style);
            root
        })
    }
}

impl ImageGeneration {
    fn media(&mut self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let media = self.status.media();
        let media = animated("media", media, tween(0.4, cx), window, cx);
        let [blur, saturation, opacity, scale] = media;
        let picture = div().cover().children(self.children.drain(..));
        let picture = effect(picture).opacity(opacity);
        if motion::reduced_motion(cx) {
            return picture;
        }
        picture
            .blur(blur)
            .filter(Filter::Saturate(saturation))
            .transform(Transform::new().scale(scale))
    }

    fn dither(&self, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
        let active = self.status.active();
        // What fades out keeps the look it had.
        let last = window.use_keyed_state("last-active", cx, |_, _| self.status);
        if active {
            last.update(cx, |last, _| *last = self.status);
        }
        let last = *last.read(cx);
        let keys: &[()] = if active { &[()] } else { &[] };
        let fade = tween(0.25, cx);
        let field = motion::presence_list("dither", keys, fade, fade, window, cx);
        let field = field.into_iter().next()?;
        let shown = if field.initial && active {
            1.
        } else {
            field.presence.progress
        };
        let layer = window.with_id("field", |window| {
            let opacity = animated("opacity", last.dither(), tween(0.4, cx), window, cx);
            let dots = Dither::new(self.interactive && active, window, cx);
            effect(div().cover().bg(cx.theme().muted).child(dots.element(cx)))
                .opacity(opacity * shown)
        });
        Some(layer)
    }

    fn status_line(
        &self,
        says: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let icon = match self.status {
            ImageGenerationStatus::Complete => "complete",
            ImageGenerationStatus::Error => "error",
            _ => "active",
        };
        let icon = icon_swap("mark", icon, window, cx, |icon, window, cx| match icon {
            "complete" => lucide::CHECK.size_3p5().into_any_element(),
            "error" => lucide::CIRCLE_ALERT.size_3p5().into_any_element(),
            _ => turning(window, cx).into_any_element(),
        });
        let change = tween(0.15, cx);
        let lines = motion::presence_list("says", &[says], change, change, window, cx);
        let lines = lines.into_iter().map(|line| {
            let open = line.presence.open;
            let first = line.initial && open;
            let shown = if first { 1. } else { line.presence.progress };
            let from = if first { 0. } else { 4. };
            let to = if open { 0. } else { -4. };
            let id = ElementId::from(line.key.clone());
            let y = animated_from((id, "y"), from, to, change, window, cx);
            let line = div()
                .when(!open, |this| this.absolute().left_0().top_0())
                .min_w_0()
                .child(if open {
                    text(line.key).id("says").live()
                } else {
                    text(line.key)
                });
            effect(line)
                .opacity(shown)
                .transform(Transform::new().translate(0., y))
        });
        let lines: Vec<_> = lines.collect();
        div()
            .id("status")
            .flex()
            .min_h_5()
            .items_center()
            .gap_2()
            .type_sm()
            .medium()
            .text_color(if self.status == ImageGenerationStatus::Error {
                theme.destructive
            } else {
                theme.foreground
            })
            .child(div().flex_none().child(icon))
            // As wide as there is room, because a label that leaves would wrap in one that is shorter.
            .child(div().relative().flex_1().min_w_0().children(lines))
    }
}

/// Four squares that make a turn every 2.4 seconds.
fn turning(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let turn = if still {
        0.
    } else {
        let seconds = motion::elapsed_exact("turn", (), Some(0.), window, cx);
        Ease::IN_OUT.at((seconds / 2.4).fract() as f32)
    };
    let color = cx.theme().foreground;
    let square = |x: f32, y: f32, opacity: f32| {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size_1()
            .rounded(px(1.))
            .bg(alpha(color, opacity))
    };
    let squares = div()
        .relative()
        .size_3p5()
        .child(square(1., 1., 1.))
        .child(square(9., 1., 0.55))
        .child(square(1., 9., 0.55))
        .child(square(9., 9., 1.));
    in_sight(
        !still,
        effect(squares).transform(Transform::new().rotate(360. * turn)),
    )
}

fn retry(
    on_retry: OnRetry,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pointer = pointer("retry-pointer", window, cx);
    let background = alpha(theme.foreground, if pointer.hovered { 0.06 } else { 0. });
    let background = animated("retry-background", background, Transition::CSS, window, cx);
    let pressed = pointer.pressed && !motion::reduced_motion(cx);
    let scale = if pressed { 0.96 } else { 1. };
    let scale = animated("retry-scale", scale, SPRING_PRESS, window, cx);
    let focus = window.use_keyed_state("retry-focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("retry-ring", &focus, window, cx);
    let button = pointer
        .track(div().id("retry"))
        .relative()
        .flex()
        .min_h_10()
        .items_center()
        .gap_2()
        .rounded_full()
        .bg(background)
        .px_3()
        .type_sm()
        .medium()
        .text_color(theme.foreground)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(label.clone())
        .track_focus(&focus)
        .on_click(move |_, window, cx| on_retry(window, cx))
        .when(ringed, |this| {
            this.child(box_shadow(px(20.), [ring(2., theme.ring)]))
        })
        .child(lucide::ROTATE_CCW.size_4())
        .child(text(label).nowrap());
    div()
        .mt_3()
        .flex()
        .child(effect(button).transform(Transform::new().scale(scale)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_is_taken_literally() {
        let labels = ImageGenerationLabels::default();
        let said = labels.described("Image ready", "a {status} light, {prompt}");
        assert_eq!(said, "Image ready: a {status} light, {prompt}");
    }

    use crate::shared::agent::stage::{change, frames, stage};

    #[derive(Clone)]
    struct Status(ImageGenerationStatus);

    impl gpui::Global for Status {}

    #[gpui::test]
    fn what_it_says_is_read_and_two_get_along(cx: &mut gpui::TestAppContext) {
        let draw = |status: &Status, _: &mut Window, _: &mut App| {
            let one = |id: &'static str| {
                let one = ImageGeneration::new(id).prompt("a hill").status(status.0);
                one.on_retry(|_, _| ())
            };
            div().child(one("a")).child(one("b")).into_any_element()
        };
        let cx = stage(Status(ImageGenerationStatus::Generating), draw, cx);
        cx.simulate_accessibility_activation();
        for (status, words) in [
            (ImageGenerationStatus::Refining, "Refining details"),
            (ImageGenerationStatus::Error, "Try again"),
            (ImageGenerationStatus::Complete, "Image ready: a hill"),
        ] {
            cx.update(|_, cx| change(cx, |shown: &mut Status| shown.0 = status));
            // Also while the last status is on its way out.
            frames(cx, 2);
            let tree = cx.update(|window, _| window.debug_a11y_tree_json());
            assert!(tree.unwrap().contains(words), "{words}");
        }
    }
}
