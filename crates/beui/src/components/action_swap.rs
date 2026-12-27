//! Labels and icons that trade places inside a control.

mod button;
mod glide;
mod timeline;

pub use button::{ActionSwapButton, ActionSwapButtonSize, ActionSwapButtonVariant, ActionSwapItem};

use crate::{aria::spoken, prelude::*, text::Letters};
use gpui::{Refineable as _, TextStyle};
use std::rc::Rc;
use timeline::{Look, SHOWN, Shot, Swap, Variant};
use unicode_segmentation::UnicodeSegmentation as _;

/// How old content leaves and new content arrives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwapAnimation {
    /// Shrinks and blurs away as the new content grows into focus.
    #[default]
    Blur,
    /// Rolls up and out while the new content follows from below.
    Roll,
    /// Rolls a label one letter at a time. Anything but a plain string rolls as a whole.
    Cascade,
}

/// What a swap shows. It is kept, so that it can still be drawn while it leaves.
///
/// Strings and icons convert into it; use [`SwapContent::new`] for the rest.
#[derive(Clone)]
pub struct SwapContent(Content);

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
enum Content {
    Text(SharedString),
    Draw(Draw),
}

impl SwapContent {
    /// Content built anew for every frame.
    pub fn new<E: IntoElement>(draw: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        Self(Content::Draw(Rc::new(move |window, cx| {
            draw(window, cx).into_any_element()
        })))
    }

    fn as_text(&self) -> Option<&SharedString> {
        match &self.0 {
            Content::Text(text) => Some(text),
            Content::Draw(_) => None,
        }
    }
}

impl From<SharedString> for SwapContent {
    fn from(text: SharedString) -> Self {
        Self(Content::Text(text))
    }
}

impl From<String> for SwapContent {
    fn from(text: String) -> Self {
        SharedString::from(text).into()
    }
}

impl From<&'static str> for SwapContent {
    fn from(text: &'static str) -> Self {
        SharedString::from(text).into()
    }
}

impl From<Icon> for SwapContent {
    fn from(icon: Icon) -> Self {
        Self::new(move |_, _| icon)
    }
}

/// Advances the swap kept under the current id and returns what to draw.
fn swap(
    key: (SwapAnimation, SharedString),
    content: SwapContent,
    variant: Variant,
    parts: usize,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Shot> {
    let (now, reduced) = (motion::now(cx), motion::reduced_motion(cx));
    let state = window.use_keyed_state("swap", cx, |_, _| Swap::default());
    let (shots, moving) = state.update(cx, |swap, _| {
        swap.show(key, content, variant, parts, reduced, now);
        (swap.shots(now), swap.moving(now))
    });
    if moving {
        window.request_animation_frame();
    }
    shots
}

fn styled(child: impl IntoElement, [opacity, y, scale, blur]: Look, unit: f32) -> crate::Effect {
    effect(child)
        .transform(crate::Transform::new().translate(0., y * unit).scale(scale))
        .opacity(opacity)
        .blur(blur.max(0.))
}

/// Text or other inline content that plays a swap whenever `value` changes, also halfway through
/// the last one. The new content sets the width at once.
///
/// ```
/// # use beui::{action_swap::ActionSwapText, prelude::*};
/// # let copied = true;
/// let label = if copied { "Copied" } else { "Copy" };
/// ActionSwapText::new("label", label, label).roll();
/// ```
#[derive(IntoElement)]
pub struct ActionSwapText {
    id: ElementId,
    value: SharedString,
    content: SwapContent,
    animation: SwapAnimation,
    tracking: f32,
    tabular: bool,
    style: StyleRefinement,
}

impl ActionSwapText {
    /// `value` names what is shown. Content that changes under the same value changes in place.
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        content: impl Into<SwapContent>,
    ) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            content: content.into(),
            animation: SwapAnimation::default(),
            tracking: 0.,
            tabular: false,
            style: StyleRefinement::default(),
        }
    }

    /// How old content leaves and new content arrives, [`SwapAnimation::Blur`] by default.
    pub fn animation(mut self, animation: SwapAnimation) -> Self {
        self.animation = animation;
        self
    }

    /// Rolls the old content up and out while the new follows from below, instead of the blur.
    pub fn roll(self) -> Self {
        self.animation(SwapAnimation::Roll)
    }

    /// Rolls a string one letter at a time. Any other content rolls as a whole.
    pub fn cascade(self) -> Self {
        self.animation(SwapAnimation::Cascade)
    }

    /// CSS `letter-spacing` in em, for string content.
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    /// Tailwind's `tabular-nums`, for string content.
    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }
}

impl Styled for ActionSwapText {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How a swap's strings are set.
#[derive(Clone, Copy)]
struct Setting {
    tracking: f32,
    tabular: bool,
}

impl Setting {
    fn text(self, content: SharedString) -> crate::text::Text {
        let text = text(content).tracking(self.tracking);
        if self.tabular { text.tabular() } else { text }
    }
}

/// One layer of an [`ActionSwapText`], in a box of its natural size.
fn text_layer(
    shot: &Shot,
    setting: Setting,
    style: &TextStyle,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let rem = window.rem_size();
    let line = f32::from(style.line_height.to_pixels(style.font_size, rem));
    let unit = line / 100.;
    match (&shot.content.0, &shot.looks[..]) {
        (Content::Text(label), looks) if shot.cascade => {
            let letters = Letters::new(label, style, window, |letter| setting.text(letter));
            let looks = looks.iter().enumerate();
            div()
                .relative()
                .w(px(letters.width))
                .h(px(line))
                .children(looks.map(|(nth, look)| styled(letters.element(nth), *look, unit)))
        }
        (content, looks) => {
            let look = looks.first().copied().unwrap_or(SHOWN);
            let child = match content {
                Content::Text(label) => setting.text(label.clone()).truncate().into_any_element(),
                Content::Draw(draw) => {
                    let id = ElementId::from(("layer", shot.serial));
                    let child = window.with_id(id.clone(), |window| draw(window, cx));
                    div().id(id).child(child).into_any_element()
                }
            };
            div()
                .max_w_full()
                .child(styled(div().child(child), look, unit))
        }
    }
}

impl RenderOnce for ActionSwapText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut style = window.text_style();
        style.refine(&self.style.text);
        let label = self.content.as_text().cloned();
        let cascade = self.animation == SwapAnimation::Cascade
            && label.is_some()
            && !motion::reduced_motion(cx);
        let animation = match self.animation {
            SwapAnimation::Cascade if !cascade => SwapAnimation::Roll,
            animation => animation,
        };
        let parts = match &label {
            Some(label) if cascade => label.graphemes(true).count(),
            _ => 1,
        };
        let setting = Setting {
            tracking: self.tracking,
            tabular: self.tabular,
        };
        // Room for descenders between the clip's edges and the line.
        let room = style.font_size.to_pixels(window.rem_size()) * 0.08;

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .my(-room)
            .py(room)
            .max_w_full()
            .when_some(label, spoken);
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let shots = swap(
                (animation, self.value),
                self.content,
                Variant::text(animation),
                parts,
                window,
                cx,
            );
            let layer = |shot: &Shot, window: &mut Window, cx: &mut App| {
                text_layer(shot, setting, &style, window, cx)
            };
            if let [shot] = &shots[..]
                && shot.looks.iter().all(|look| *look == SHOWN)
            {
                return root.child(layer(shot, window, cx));
            }
            // The present content, unseen, gives the size. Only top and bottom clip, so that a
            // longer label can leave a box that has already shrunk.
            const FAR: Pixels = px(999.);
            let size = shots.iter().find(|shot| shot.present).map(|shot| {
                let still = Shot {
                    serial: shot.serial,
                    content: shot.content.clone(),
                    present: true,
                    cascade: shot.cascade,
                    looks: vec![SHOWN; shot.looks.len()],
                };
                window.with_id("size", |window| {
                    let layer = layer(&still, window, cx);
                    div().id("size").invisible().child(layer)
                })
            });
            let layers: Vec<_> = shots
                .iter()
                .map(|shot| layer(shot, window, cx).absolute().left_0().top(room))
                .collect();
            root.children(size).child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(-FAR)
                    .right(-FAR)
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(FAR)
                            // The box's width was rounded, which must not cut the text that made it.
                            .right(FAR - px(0.5))
                            .children(layers),
                    ),
            )
        })
    }
}

/// An icon that plays a swap whenever `value` changes. Give it a size, or it takes its content's.
///
/// ```
/// # use beui::{action_swap::ActionSwapIcon, prelude::*};
/// # let copied = true;
/// let (value, icon) = if copied { ("check", lucide::CHECK) } else { ("copy", lucide::COPY) };
/// ActionSwapIcon::new("icon", value, icon).size_4();
/// ```
#[derive(IntoElement)]
pub struct ActionSwapIcon {
    id: ElementId,
    value: SharedString,
    content: SwapContent,
    animation: SwapAnimation,
    style: StyleRefinement,
}

impl ActionSwapIcon {
    /// `value` names what is shown. Content that changes under the same value changes in place.
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        content: impl Into<SwapContent>,
    ) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            content: content.into(),
            animation: SwapAnimation::default(),
            style: StyleRefinement::default(),
        }
    }

    /// How the old icon leaves and the new one arrives, [`SwapAnimation::Blur`] by default. An icon
    /// is one piece, so a cascade plays as a roll.
    pub fn animation(mut self, animation: SwapAnimation) -> Self {
        self.animation = animation;
        self
    }

    /// Rolls the old icon up and out while the new one follows from below, instead of the blur.
    pub fn roll(self) -> Self {
        self.animation(SwapAnimation::Roll)
    }

    /// The same as [`roll`](Self::roll), because an icon has no letters to go one by one.
    pub fn cascade(self) -> Self {
        self.animation(SwapAnimation::Cascade)
    }
}

impl Styled for ActionSwapIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ActionSwapIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .overflow_hidden();
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let key = (self.animation, self.value);
            let variant = Variant::icon(self.animation);
            let shots = swap(key, self.content, variant, 1, window, cx);
            let layers: Vec<_> = shots
                .iter()
                .map(|shot| {
                    let id = ElementId::from(("layer", shot.serial));
                    let content = match &shot.content.0 {
                        Content::Text(label) => text(label.clone()).nowrap().into_any_element(),
                        Content::Draw(draw) => {
                            window.with_id(id.clone(), |window| draw(window, cx))
                        }
                    };
                    let layer = div()
                        .id(id)
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(!shot.present, |this| this.cover())
                        .child(content);
                    styled(layer, shot.looks.first().copied().unwrap_or(SHOWN), 1.)
                })
                .collect();
            root.children(layers)
        })
    }
}
