//! The text fields and the swatch beside them.

use super::{
    ColorPickerContext, Hsva, Rgba,
    convert::{hsl_to_hsv, hsv_to_hsl},
    hsva_to_rgba, parse_hex, rgba_to_hsva,
    surface::{Fill, Surface},
};
use crate::{
    Transform,
    field::{Field, FieldEvent, field},
    prelude::*,
};
use gpui::{Context, CursorStyle, Entity, FontFeatures, MouseButton, Subscription};
use std::sync::Arc;

const SHAKE: [f32; 6] = [0., -5., 5., -3., 3., 0.];
const HEIGHT: f32 = 36.;

/// The round box of a field.
fn pill(state: &Entity<Field>, disabled: bool, window: &mut Window, cx: &mut App) -> gpui::Div {
    let theme = *cx.theme();
    let focused = state.read(cx).is_focused(window) && !disabled;
    let border = if focused {
        alpha(theme.foreground, 0.4)
    } else {
        theme.border
    };
    let border = animated("border", border, Transition::CSS, window, cx);
    let state = state.clone();
    div()
        .relative()
        .flex()
        .items_center()
        .w_full()
        .min_w_0()
        .h(px(HEIGHT))
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(theme.background)
        .type_sm()
        .text_color(theme.foreground)
        .when(focused, |this| {
            let glow = ring(2., alpha(theme.ring, 0.3));
            this.child(box_shadow(px(HEIGHT / 2.), [glow]).border(1.))
        })
        .cursor(if disabled {
            CursorStyle::OperationNotAllowed
        } else {
            CursorStyle::IBeam
        })
        .when(!disabled, |this| {
            this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                // The line of text hears of its own presses.
                if !window.default_prevented() {
                    window.prevent_default();
                    state.update(cx, |field, cx| field.press(event, window, cx));
                }
            })
        })
}

/// What is being typed in the hex field.
pub(super) struct HexDraft {
    field: Entity<Field>,
    /// The field shows what was typed instead of the color.
    editing: bool,
    /// How often it has refused something.
    refused: usize,
    context: Option<ColorPickerContext>,
    _subscription: Subscription,
}

impl HexDraft {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(window, cx).max_length(9));
        let subscription = cx.subscribe_in(&field, window, |this, _, event, window, cx| {
            match event {
                FieldEvent::Change => this.typed(window, cx),
                // A blur is told while GPUI draws, when changes would go unnoticed.
                FieldEvent::Submit | FieldEvent::Blur => {
                    cx.defer_in(window, |this, window, cx| this.settle(window, cx));
                }
                FieldEvent::Focus => {}
            }
        });
        Self {
            field,
            editing: false,
            refused: 0,
            context: None,
            _subscription: subscription,
        }
    }

    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = true;
        let (typed, caret) = {
            let field = self.field.read(cx);
            (field.text().to_string(), field.selection().end)
        };
        let digits = typed.strip_prefix('#').unwrap_or(&typed);
        let shown = digits.to_ascii_uppercase();
        if shown != typed {
            let caret = caret.saturating_sub(typed.len() - shown.len());
            self.field.update(cx, |field, cx| {
                field.set_text(shown.clone(), cx);
                field.move_to(caret, cx);
            });
        }
        // Only whole entries show at once, so that "abc" on the way to "abcdef" doesn't flash.
        if matches!(shown.len(), 6 | 8) {
            self.apply(window, cx);
        }
        cx.notify();
    }

    /// Applies what is typed if it is a color.
    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let color = parse_hex(self.field.read(cx).text());
        let (Some(color), Some(context)) = (color, self.context.clone()) else {
            return false;
        };
        let hsva = rgba_to_hsva(color, Some(context.latest(cx)));
        context.update(hsva, window, cx);
        true
    }

    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editing {
            return;
        }
        self.editing = false;
        if self.apply(window, cx) {
            if let Some(context) = self.context.clone() {
                context.commit(window, cx);
            }
        } else {
            self.refused += 1;
        }
        cx.notify();
    }

    pub(super) fn drop(&mut self, cx: &mut Context<Self>) -> bool {
        cx.notify();
        std::mem::take(&mut self.editing)
    }
}

/// The color as hex, for typing. A whole entry applies at once, a short one on Enter or when the
/// focus leaves. What isn't a color shakes and goes back.
#[derive(IntoElement)]
pub struct ColorPickerHexInput {
    context: ColorPickerContext,
    aria_label: Option<SharedString>,
    style: StyleRefinement,
}

impl ColorPickerHexInput {
    /// `picker` is what the closure of [`ColorPicker::child`](super::ColorPicker::child) is given.
    /// The field grows in a flex row and shows the hex in capitals after a fixed `#`.
    pub fn new(picker: &ColorPickerContext) -> Self {
        Self {
            context: picker.clone(),
            aria_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Names the field for assistive technology,
    /// [`ColorPickerLabels::hex`](super::ColorPickerLabels::hex) by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl Styled for ColorPickerHexInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPickerHexInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id("hex", |window| {
            let theme = *cx.theme();
            let context = self.context;
            let draft = window.use_keyed_state("draft", cx, HexDraft::new);
            let (state, refused) = draft.update(cx, |draft, cx| {
                draft.context = Some(context.clone());
                let editing = draft.editing;
                draft.field.update(cx, |field, cx| {
                    field.set_disabled(!context.takes_input(), cx);
                    if !editing {
                        field.set_text(context.hex()[1..].to_ascii_uppercase(), cx);
                    }
                });
                (draft.field.clone(), draft.refused)
            });
            let weak = draft.downgrade();
            context
                .0
                .state
                .update(cx, |state, _| state.draft = Some(weak));

            let shakes = refused > 0 && !motion::reduced_motion(cx);
            let run_for = if shakes { 0.3 } else { 0. };
            let since = motion::elapsed("shake", refused, Some(run_for), window, cx);
            let shake = if shakes {
                motion::keyframes(&SHAKE, &[], Ease::CSS_OUT, since / 0.3)
            } else {
                0.
            };
            let label = self.aria_label.unwrap_or(context.0.labels.hex.clone());
            let mut root =
                div()
                    .id("hex")
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .on_key_down(move |event, _, cx| {
                        // In a panel its overlay hears Escape first, and asks for this itself.
                        if event.keystroke.key == "escape"
                            && draft.update(cx, |draft, cx| draft.drop(cx))
                        {
                            cx.stop_propagation();
                        }
                    });
            root.style().refine(&self.style);
            let root = root
                .child(
                    pill(&state, context.disabled(), window, cx)
                        .pl_6()
                        .pr_3()
                        .mono()
                        .child(field(&state).aria_label(label)),
                )
                .child(
                    div()
                        .absolute()
                        .left_3()
                        .top_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text("#")),
                );
            effect(root).transform(Transform::new().translate(shake, 0.))
        })
    }
}

/// Which channels [`ColorPickerChannels`] edits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorPickerFormat {
    /// Red, green and blue, from 0 to 255.
    #[default]
    Rgb,
    /// Hue from 0 to 360, saturation and lightness from 0 to 100. This is not the brightness of the
    /// area.
    Hsl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Channel {
    Red,
    Green,
    Blue,
    Hue,
    Saturation,
    Lightness,
    Opacity,
}

impl Channel {
    fn max(self) -> f64 {
        match self {
            Self::Red | Self::Green | Self::Blue => 255.,
            Self::Hue => 360.,
            Self::Saturation | Self::Lightness | Self::Opacity => 100.,
        }
    }

    fn letter(self) -> &'static str {
        match self {
            Self::Red => "R",
            Self::Green => "G",
            Self::Blue => "B",
            Self::Hue => "H",
            Self::Saturation => "S",
            Self::Lightness => "L",
            Self::Opacity => "A",
        }
    }

    fn name(self, context: &ColorPickerContext) -> SharedString {
        let labels = &context.0.labels;
        match self {
            Self::Red => &labels.red,
            Self::Green => &labels.green,
            Self::Blue => &labels.blue,
            Self::Hue => &labels.hue,
            Self::Saturation => &labels.saturation,
            Self::Lightness => &labels.lightness,
            Self::Opacity => &labels.opacity_percent,
        }
        .clone()
    }

    /// Its value in whole steps.
    fn of(self, hsva: Hsva) -> f64 {
        let rgba = hsva_to_rgba(hsva);
        let [h, s, l] = hsv_to_hsl(hsva);
        match self {
            Self::Red => rgba.r,
            Self::Green => rgba.g,
            Self::Blue => rgba.b,
            Self::Hue => h,
            Self::Saturation => s,
            Self::Lightness => l,
            Self::Opacity => hsva.a * 100.,
        }
        .round()
    }

    /// `hsva` with this channel at `value`, or as near as it goes.
    fn set(self, hsva: Hsva, value: f64) -> Hsva {
        let value = value.clamp(0., self.max());
        let rgba = hsva_to_rgba(hsva);
        let [h, s, l] = hsv_to_hsl(hsva);
        let rgb = |rgba: Rgba| rgba_to_hsva(rgba, Some(hsva));
        match self {
            Self::Red => rgb(Rgba { r: value, ..rgba }),
            Self::Green => rgb(Rgba { g: value, ..rgba }),
            Self::Blue => rgb(Rgba { b: value, ..rgba }),
            Self::Hue => hsl_to_hsv([value, s, l], hsva),
            Self::Saturation => hsl_to_hsv([h, value, l], hsva),
            Self::Lightness => hsl_to_hsv([h, s, value], hsva),
            Self::Opacity => Hsva {
                a: value / 100.,
                ..hsva
            },
        }
    }
}

/// What is being typed for one channel.
struct ChannelDraft {
    channel: Channel,
    field: Entity<Field>,
    editing: bool,
    context: Option<ColorPickerContext>,
    _subscription: Subscription,
}

impl ChannelDraft {
    fn new(channel: Channel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| {
            Field::new(window, cx)
                .max_length(3)
                .accepts(|c| c.is_ascii_digit())
        });
        let subscription =
            cx.subscribe_in(
                &field,
                window,
                |this, field, event, window, cx| match event {
                    FieldEvent::Change => {
                        this.editing = true;
                        if let Ok(value) = field.read(cx).text().parse() {
                            this.set(value, window, cx);
                        }
                        cx.notify();
                    }
                    FieldEvent::Submit => {
                        this.editing = true;
                        this.settle(window, cx);
                    }
                    FieldEvent::Blur => {
                        cx.defer_in(window, |this, window, cx| this.settle(window, cx));
                    }
                    FieldEvent::Focus => {}
                },
            );
        Self {
            channel,
            field,
            editing: false,
            context: None,
            _subscription: subscription,
        }
    }

    fn set(&mut self, value: f64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(context) = self.context.clone() {
            let hsva = self.channel.set(context.latest(cx), value);
            context.update(hsva, window, cx);
        }
    }

    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.editing)
            && let Some(context) = self.context.clone()
        {
            context.commit(window, cx);
        }
        cx.notify();
    }

    fn nudge(&mut self, by: f64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(context) = self.context.clone().filter(|context| context.takes_input()) {
            let value = self.channel.of(context.latest(cx));
            self.set(value + by, window, cx);
            self.editing = true;
            self.settle(window, cx);
        }
    }
}

/// A number field for each channel, and one for the opacity in percent if the picker has that.
/// The up and down arrows nudge by one, with Shift by ten.
#[derive(IntoElement)]
pub struct ColorPickerChannels {
    context: ColorPickerContext,
    format: ColorPickerFormat,
    style: StyleRefinement,
}

impl ColorPickerChannels {
    /// `picker` is what the closure of [`ColorPicker::child`](super::ColorPicker::child) is given.
    /// Three fields side by side, and a fourth for the opacity if the picker has that.
    pub fn new(picker: &ColorPickerContext) -> Self {
        Self {
            context: picker.clone(),
            format: ColorPickerFormat::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Which three channels there are, [`ColorPickerFormat::Rgb`] by default. It doesn't offer a
    /// switch: change this from a control of your own.
    pub fn format(mut self, format: ColorPickerFormat) -> Self {
        self.format = format;
        self
    }
}

impl Styled for ColorPickerChannels {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPickerChannels {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = self.context;
        let mut channels = match self.format {
            ColorPickerFormat::Rgb => vec![Channel::Red, Channel::Green, Channel::Blue],
            ColorPickerFormat::Hsl => vec![Channel::Hue, Channel::Saturation, Channel::Lightness],
        };
        if context.alpha() {
            channels.push(Channel::Opacity);
        }
        // Another format has fields of its own, also for the opacity.
        window.with_id(("channels", self.format as usize), |window| {
            let mut root = div().flex().flex_1().min_w_0().gap_1p5();
            root.style().refine(&self.style);
            root.children(
                channels
                    .into_iter()
                    .map(|channel| channel_field(channel, &context, window, cx))
                    .collect::<Vec<_>>(),
            )
        })
    }
}

fn channel_field(
    channel: Channel,
    context: &ColorPickerContext,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let id = ("channel", channel as usize);
    window.with_id(id, |window| {
        let theme = *cx.theme();
        let draft = window.use_keyed_state("draft", cx, |window, cx| {
            ChannelDraft::new(channel, window, cx)
        });
        let state = draft.update(cx, |draft, cx| {
            draft.context = Some(context.clone());
            let editing = draft.editing;
            draft.field.update(cx, |field, cx| {
                field.set_disabled(!context.takes_input(), cx);
                if !editing {
                    field.set_text(channel.of(context.hsva()).to_string(), cx);
                }
            });
            draft.field.clone()
        });
        let digits = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
        div()
            .id(id)
            .flex()
            .flex_1()
            .flex_col()
            .items_center()
            .min_w_0()
            .gap_1()
            .capture_key_down(move |event, window, cx| {
                let by = match event.keystroke.key.as_str() {
                    "up" => 1.,
                    "down" => -1.,
                    _ => return,
                };
                let by = if event.keystroke.modifiers.shift {
                    by * 10.
                } else {
                    by
                };
                cx.stop_propagation();
                draft.update(cx, |draft, cx| draft.nudge(by, window, cx));
            })
            .child(
                pill(&state, context.disabled(), window, cx)
                    .px_1()
                    .text_center()
                    .font_features(digits)
                    .child(field(&state).aria_label(channel.name(context))),
            )
            .child(
                div()
                    .w_full()
                    .text_center()
                    .type_ratio(11.)
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text(channel.letter())),
            )
    })
}

/// The current color in a circle, over a checkerboard where it is translucent.
#[derive(IntoElement)]
pub struct ColorPickerSwatch {
    context: ColorPickerContext,
    style: StyleRefinement,
}

impl ColorPickerSwatch {
    /// `picker` is what the closure of [`ColorPicker::child`](super::ColorPicker::child) is given.
    /// The circle is 36px wide, as high as the fields, and only shows the color.
    pub fn new(picker: &ColorPickerContext) -> Self {
        Self {
            context: picker.clone(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for ColorPickerSwatch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPickerSwatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id("swatch", |window| {
            let color = self.context.rgba();
            let mut surface = Surface::new(Fill::Flat, color, HEIGHT / 2.);
            surface.color = animated("color", color.unit(), Transition::CSS, window, cx);
            let mut root = div().relative().flex_none().size(px(HEIGHT));
            root.style().refine(&self.style);
            root.child(surface.cover())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLUE: Hsva = Hsva {
        h: 240.,
        s: 100.,
        v: 100.,
        a: 0.5,
    };

    #[test]
    fn channels_read_and_write_the_color() {
        for (channel, value) in [
            (Channel::Red, 0.),
            (Channel::Blue, 255.),
            (Channel::Hue, 240.),
            (Channel::Saturation, 100.),
            (Channel::Lightness, 50.),
            (Channel::Opacity, 50.),
        ] {
            assert_eq!(channel.of(BLUE), value, "{channel:?}");
            let set = channel.set(BLUE, 40.);
            assert_eq!(channel.of(set), 40., "{channel:?}");
        }
        assert_eq!(Channel::Red.of(Channel::Red.set(BLUE, 999.)), 255.);
        assert_eq!(Channel::Red.set(BLUE, 40.).a, 0.5);
    }

    #[test]
    fn lightness_goes_to_black_and_back_to_the_same_hue() {
        let black = Channel::Lightness.set(BLUE, 0.);
        assert_eq!(hsva_to_rgba(black).b, 0.);
        assert_eq!(Channel::Lightness.set(black, 50.).h, 240.);
    }
}
