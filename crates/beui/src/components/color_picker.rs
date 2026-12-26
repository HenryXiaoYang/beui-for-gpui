//! Color picker.

use crate::{interaction::BoundsTracker, prelude::*};
use gpui::{Entity, FocusHandle, Role, WeakEntity};
use std::rc::Rc;

mod area;
mod convert;
mod fields;
mod popover;
mod presets;
mod slider;
mod surface;
mod thumb;

pub use area::ColorPickerArea;
pub use convert::{Hsva, Rgba, format_hex, hsva_to_rgba, parse_hex, rgba_to_hsva};
pub use fields::{ColorPickerChannels, ColorPickerFormat, ColorPickerHexInput, ColorPickerSwatch};
pub use popover::{ColorPickerContent, ColorPickerTrigger};
pub use presets::{ColorPickerPreset, ColorPickerPresets};
pub use slider::{ColorPickerAlpha, ColorPickerHue};

use convert::BLACK;
use presets::Hop;

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Part = Box<dyn FnOnce(&ColorPickerContext) -> AnyElement>;

/// What the picker says to assistive technology. `{saturation}`, `{brightness}` and `{value}`
/// stand for numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorPickerLabels {
    /// Name of the panel for screen readers, "Color picker" by default.
    /// [`ColorPickerContent::aria_label`] wins over it.
    pub dialog: SharedString,
    /// Name of the area's thumb for screen readers, "Saturation and brightness" by default.
    /// [`ColorPickerArea::aria_label`] wins over it.
    pub area: SharedString,
    /// Describes the area's thumb, which moves two ways. "2D slider" by default.
    pub area_role: SharedString,
    /// What a screen reader reads as the area's value, "Saturation {saturation}%, brightness
    /// {brightness}%" by default.
    pub area_value: SharedString,
    /// Name of the hue slider and of the H field for screen readers, "Hue" by default.
    pub hue: SharedString,
    /// What a screen reader reads as the hue slider's value, "{value} degrees" by default.
    pub hue_value: SharedString,
    /// Name of the opacity slider for screen readers, "Opacity" by default.
    pub opacity: SharedString,
    /// What a screen reader reads as the opacity slider's value, "{value}%" by default.
    pub opacity_value: SharedString,
    /// Name of the hex field for screen readers, "Hex color" by default.
    /// [`ColorPickerHexInput::aria_label`] wins over it.
    pub hex: SharedString,
    /// Name of the S field for screen readers, "Saturation" by default. The S under the field
    /// stays.
    pub saturation: SharedString,
    /// Name of the L field for screen readers, "Lightness" by default. The L under the field stays.
    pub lightness: SharedString,
    /// Name of the R field for screen readers, "Red" by default. The R under the field stays.
    pub red: SharedString,
    /// Name of the G field for screen readers, "Green" by default. The G under the field stays.
    pub green: SharedString,
    /// Name of the B field for screen readers, "Blue" by default. The B under the field stays.
    pub blue: SharedString,
    /// Name of the A field for screen readers, "Opacity percent" by default. The A under the field
    /// stays.
    pub opacity_percent: SharedString,
}

impl Default for ColorPickerLabels {
    fn default() -> Self {
        Self {
            dialog: "Color picker".into(),
            area: "Saturation and brightness".into(),
            area_role: "2D slider".into(),
            area_value: "Saturation {saturation}%, brightness {brightness}%".into(),
            hue: "Hue".into(),
            hue_value: "{value} degrees".into(),
            opacity: "Opacity".into(),
            opacity_value: "{value}%".into(),
            hex: "Hex color".into(),
            saturation: "Saturation".into(),
            lightness: "Lightness".into(),
            red: "Red".into(),
            green: "Green".into(),
            blue: "Blue".into(),
            opacity_percent: "Opacity percent".into(),
        }
    }
}

struct State {
    /// The hex that `hsva` was read from or written as.
    source: SharedString,
    hsva: Hsva,
    open: bool,
    /// The hex field while something that isn't applied yet is typed in it.
    draft: Option<WeakEntity<fields::HexDraft>>,
    hop: Option<Hop>,
}

/// The color of a [`ColorPicker`] and its settings, which its parts are made from. Use it for
/// parts of your own too.
#[derive(Clone)]
pub struct ColorPickerContext(Rc<Inner>);

struct Inner {
    state: Entity<State>,
    hsva: Hsva,
    alpha: bool,
    disabled: bool,
    /// Parts of a popover take no input while it closes.
    live: bool,
    open: bool,
    controlled_open: bool,
    labels: Rc<ColorPickerLabels>,
    on_change: Option<OnChange>,
    on_commit: Option<OnChange>,
    on_open_change: Option<OnOpenChange>,
    trigger_focus: FocusHandle,
    trigger: BoundsTracker,
    chip: BoundsTracker,
    area: BoundsTracker,
    presets: BoundsTracker,
    /// How far the chip has grown into the area, from 0 to 1.
    morph: f32,
    /// How far the area has gone back into the chip since it closed.
    closing: Option<f32>,
}

impl ColorPickerContext {
    /// The color as lowercase hex.
    pub fn hex(&self) -> SharedString {
        format_hex(self.rgba())
    }

    /// The color as channels from 0 to 255, rounded to whole numbers. Its alpha is 1 if the
    /// picker's colors are always opaque.
    pub fn rgba(&self) -> Rgba {
        hsva_to_rgba(self.0.hsva)
    }

    /// The color as the picker keeps it. Unlike RGB it still knows the hue of a grey and the
    /// saturation of black.
    pub fn hsva(&self) -> Hsva {
        self.0.hsva
    }

    /// Whether the color may be translucent.
    pub fn alpha(&self) -> bool {
        self.0.alpha
    }

    /// Whether the picker is disabled. Its own parts take no input then; one of yours has to check
    /// this. [`set_color`](Self::set_color) doesn't.
    pub fn disabled(&self) -> bool {
        self.0.disabled
    }

    /// Applies a color in any hex form and reports it. Anything else is ignored.
    pub fn set_color(&self, hex: &str, window: &mut Window, cx: &mut App) {
        if let Some(color) = parse_hex(hex) {
            self.update(rgba_to_hsva(color, Some(self.latest(cx))), window, cx);
            self.commit(window, cx);
        }
    }

    /// The color now, which in an event handler can be ahead of the last render.
    fn latest(&self, cx: &App) -> Hsva {
        self.opaque(self.0.state.read(cx).hsva)
    }

    fn opaque(&self, hsva: Hsva) -> Hsva {
        let a = if self.0.alpha { hsva.a } else { 1. };
        Hsva { a, ..hsva }
    }

    fn takes_input(&self) -> bool {
        self.0.live && !self.0.disabled
    }

    fn update(&self, next: Hsva, window: &mut Window, cx: &mut App) {
        let next = self.opaque(Hsva {
            h: next.h.clamp(0., 360.),
            s: next.s.clamp(0., 100.),
            v: next.v.clamp(0., 100.),
            a: next.a.clamp(0., 1.),
        });
        let hex = format_hex(hsva_to_rgba(next));
        let changed = hex != format_hex(hsva_to_rgba(self.latest(cx)));
        self.0.state.update(cx, |state, cx| {
            state.source = hex.clone();
            state.hsva = next;
            cx.notify();
        });
        if changed && let Some(on_change) = &self.0.on_change {
            on_change(&hex, window, cx);
        }
    }

    fn commit(&self, window: &mut Window, cx: &mut App) {
        if let Some(on_commit) = &self.0.on_commit {
            let hex = format_hex(hsva_to_rgba(self.latest(cx)));
            on_commit(&hex, window, cx);
        }
    }

    /// Drops what is typed in the hex field but not applied. Returns whether there was anything.
    fn drop_draft(&self, cx: &mut App) -> bool {
        let draft = self.0.state.read(cx).draft.clone();
        draft
            .and_then(|draft| draft.upgrade())
            .is_some_and(|draft| draft.update(cx, |draft, cx| draft.drop(cx)))
    }

    fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        if open == self.0.open {
            return;
        }
        if !self.0.controlled_open {
            self.0.state.update(cx, |state, cx| {
                state.open = open;
                cx.notify();
            });
        }
        if let Some(on_open_change) = &self.0.on_open_change {
            on_open_change(open, window, cx);
        }
    }
}

/// A color picker put together from parts: an area for saturation and brightness, sliders for hue
/// and opacity, fields and presets. A loupe lifts off a thumb while it is dragged.
///
/// With a [`trigger`](Self::trigger) the parts go in a [`ColorPickerContent`], a panel that opens
/// under it, whose area grows out of the trigger's color chip. Without one they are laid out in
/// place. There is no eye dropper, because GPUI can't read the screen.
///
/// It keeps its own state, starting from [`default_value`](Self::default_value). Pass
/// [`value`](Self::value) to keep the state yourself. Colors are hex strings.
///
/// ```
/// # use beui::{color_picker::*, prelude::*};
/// ColorPicker::new("brand")
///     .aria_label("Brand color")
///     .default_value("#3478f6")
///     .on_change(|hex, _, _| println!("{hex}"))
///     .trigger(ColorPickerTrigger::new)
///     .child(|picker| {
///         ColorPickerContent::new(picker)
///             .area(ColorPickerArea::new(picker))
///             .child(ColorPickerHue::new(picker))
///             .child(ColorPickerHexInput::new(picker))
///     });
/// ```
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    value: Option<SharedString>,
    default_value: SharedString,
    on_change: Option<OnChange>,
    on_commit: Option<OnChange>,
    alpha: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OnOpenChange>,
    disabled: bool,
    labels: Rc<ColorPickerLabels>,
    aria_label: Option<SharedString>,
    trigger: Option<Part>,
    children: Vec<Part>,
    style: StyleRefinement,
}

impl ColorPicker {
    /// An empty picker at `#3478f6`; add its parts with [`child`](Self::child). The color is kept
    /// under `id`, so it must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: "#3478f6".into(),
            on_change: None,
            on_commit: None,
            alpha: true,
            open: None,
            default_open: false,
            on_open_change: None,
            disabled: false,
            labels: Rc::default(),
            aria_label: None,
            trigger: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The color for controlled use, as `#rgb`, `#rrggbb` or `#rrggbbaa`.
    pub fn value(mut self, hex: impl Into<SharedString>) -> Self {
        self.value = Some(hex.into());
        self
    }

    /// The color it starts with when it keeps its own state. `#3478f6` by default.
    pub fn default_value(mut self, hex: impl Into<SharedString>) -> Self {
        self.default_value = hex.into();
        self
    }

    /// Called with a lowercase hex on every change, also during a drag or while typing.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the hex once a change is over: at the end of a drag, and after a key, a preset
    /// or an entry in a field.
    pub fn on_commit(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_commit = Some(Rc::new(handler));
        self
    }

    /// Whether the color may be translucent. It may by default.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.alpha = alpha;
        self
    }

    /// Whether the panel is open, for controlled use.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the panel starts open when the picker keeps that itself.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Called when the panel opens or closes, or asks to when you control it.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Dims the picker and stops its trigger and all its parts from being used. The color still
    /// shows.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Replaces what the parts say to assistive technology.
    pub fn labels(mut self, labels: ColorPickerLabels) -> Self {
        self.labels = Rc::new(labels);
        self
    }

    /// Names the picker for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// The button that opens the panel: a [`ColorPickerTrigger`], or something around one. No other
    /// element can open the panel or place it.
    pub fn trigger<E: IntoElement>(
        mut self,
        trigger: impl FnOnce(&ColorPickerContext) -> E + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(|context| trigger(context).into_any_element()));
        self
    }

    /// Adds a part, or anything around some.
    pub fn child<E: IntoElement>(
        mut self,
        child: impl FnOnce(&ColorPickerContext) -> E + 'static,
    ) -> Self {
        self.children
            .push(Box::new(|context| child(context).into_any_element()));
        self
    }
}

impl Styled for ColorPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let incoming = self.value.as_ref().unwrap_or(&self.default_value);
            let read = |hex: &SharedString, previous| {
                parse_hex(hex).map(|color| rgba_to_hsva(color, previous))
            };
            let state = window.use_keyed_state("state", cx, |_, _| State {
                source: incoming.clone(),
                hsva: read(incoming, None).unwrap_or_else(|| rgba_to_hsva(BLACK, None)),
                open: self.default_open,
                draft: None,
                hop: None,
            });
            // A value that the picker didn't report itself.
            if let Some(value) = &self.value
                && *value != state.read(cx).source
            {
                state.update(cx, |state, _| {
                    state.source = value.clone();
                    state.hsva = read(value, Some(state.hsva)).unwrap_or(state.hsva);
                });
            }
            let mut hsva = state.read(cx).hsva;
            if !self.alpha {
                hsva.a = 1.;
            }

            let open = self.open.unwrap_or(state.read(cx).open);
            let still = motion::reduced_motion(cx);
            let morph = if still {
                Transition::NONE
            } else {
                popover::morph()
            };
            let grown = if open { 1. } else { 0. };
            let grown = animated("morph", grown, morph, window, cx);
            // It starts over with each closing, wherever the opening had got to.
            let closing = window.use_keyed_state("closing", cx, |_, _| (open, 0usize));
            let (closed, moving) = closing.update(cx, |(was_open, count), _| {
                if std::mem::replace(was_open, open) && !open {
                    *count += 1;
                }
                (*count, !open && *count > 0)
            });
            let closing = moving
                .then(|| animated_from(("closing", closed), 0., 1., morph, window, cx))
                .filter(|gone| *gone != 1.);

            let popover = self.trigger.is_some();
            let context = ColorPickerContext(Rc::new(Inner {
                state,
                hsva,
                alpha: self.alpha,
                disabled: self.disabled,
                live: open || !popover,
                open,
                controlled_open: self.open.is_some(),
                labels: self.labels,
                on_change: self.on_change,
                on_commit: self.on_commit,
                on_open_change: self.on_open_change,
                trigger_focus: window
                    .use_keyed_state("trigger-focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone(),
                trigger: bounds_tracker("trigger", window, cx),
                chip: bounds_tracker("chip", window, cx),
                area: bounds_tracker("area", window, cx),
                presets: bounds_tracker("presets", window, cx),
                morph: grown,
                closing,
            }));

            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .flex_col()
                .min_w_0()
                .max_w_72()
                .gap_3()
                .map(|this| {
                    // Around a trigger it is as wide as that.
                    if popover {
                        this.items_start().self_start()
                    } else {
                        this.w_full()
                    }
                })
                .role(Role::Group)
                .when_some(self.aria_label, |this, label| this.aria_label(label))
                .children(self.trigger.map(|trigger| trigger(&context)));
            root.style().refine(&self.style);
            let root = root.children(self.children.into_iter().map(|child| child(&context)));
            effect(root).opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    #[derive(Default)]
    struct Stage {
        value: Option<&'static str>,
        disabled: bool,
        popover: bool,
        changes: Vec<SharedString>,
        commits: Vec<SharedString>,
        opened: Vec<bool>,
    }

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let [changed, committed] = [0; 2].map(|_| cx.weak_entity());
            let opened = cx.weak_entity();
            let mut picker = ColorPicker::new("picker")
                .default_value("#ff0000")
                .disabled(self.disabled)
                .on_change(move |hex, _, cx| {
                    let push = changed.update(cx, |stage, _| stage.changes.push(hex.clone()));
                    push.unwrap();
                })
                .on_commit(move |hex, _, cx| {
                    let push = committed.update(cx, |stage, _| stage.commits.push(hex.clone()));
                    push.unwrap();
                })
                .on_open_change(move |open, _, cx| {
                    let push = opened.update(cx, |stage, _| stage.opened.push(open));
                    push.unwrap();
                });
            picker.value = self.value.map(Into::into);
            let picker = if self.popover {
                picker.trigger(ColorPickerTrigger::new).child(|picker| {
                    ColorPickerContent::new(picker)
                        .area(ColorPickerArea::new(picker))
                        .child(ColorPickerHexInput::new(picker))
                })
            } else {
                picker
                    .child(ColorPickerArea::new)
                    .child(ColorPickerHexInput::new)
                    .child(ColorPickerChannels::new)
            };
            crate::interaction::browser_focus(div().size_full().child(picker), window, cx)
        }
    }

    fn open(stage: Stage, cx: &mut TestAppContext) -> (Entity<Stage>, &mut VisualTestContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| stage);
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(size(px(400.), px(600.)));
        frames(cx, 3);
        (stage, cx)
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    fn heard(
        stage: &Entity<Stage>,
        cx: &mut VisualTestContext,
    ) -> (Vec<SharedString>, Vec<SharedString>) {
        frames(cx, 2);
        stage.update(cx, |stage, _| {
            let commits = std::mem::take(&mut stage.commits);
            (std::mem::take(&mut stage.changes), commits)
        })
    }

    fn hexes(all: &[&'static str]) -> Vec<SharedString> {
        all.iter().map(|hex| SharedString::from(*hex)).collect()
    }

    #[gpui::test]
    fn typing_applies_whole_colors_and_enter_short_ones(cx: &mut TestAppContext) {
        let (stage, cx) = open(Stage::default(), cx);
        // The area's thumb, then the hex, whose text is selected.
        cx.simulate_keystrokes("tab tab");
        frames(cx, 1);
        cx.simulate_input("0a");
        assert_eq!(heard(&stage, cx), (vec![], vec![]));
        cx.simulate_input("5");
        cx.simulate_keystrokes("enter");
        assert_eq!(
            heard(&stage, cx),
            (hexes(&["#00aa55"]), hexes(&["#00aa55"]))
        );
        cx.simulate_input("80");
        assert_eq!(heard(&stage, cx), (hexes(&["#00aa5580"]), vec![]));
        cx.simulate_keystrokes("tab");
        assert_eq!(heard(&stage, cx), (vec![], hexes(&["#00aa5580"])));
        // Red, where the arrows nudge and Shift does so by ten.
        cx.simulate_keystrokes("shift-up");
        assert_eq!(
            heard(&stage, cx),
            (hexes(&["#0aaa5580"]), hexes(&["#0aaa5580"]))
        );
        cx.simulate_keystrokes("backspace backspace");
        cx.simulate_input("999");
        assert_eq!(heard(&stage, cx).0.last().unwrap(), "#ffaa5580");
    }

    #[gpui::test]
    fn an_app_that_keeps_its_value_gets_the_color_back(cx: &mut TestAppContext) {
        let value = Some("#ff0000");
        let (stage, cx) = open(
            Stage {
                value,
                ..Default::default()
            },
            cx,
        );
        cx.simulate_keystrokes("tab");
        for _ in 0..2 {
            cx.simulate_keystrokes("shift-down");
            assert_eq!(heard(&stage, cx).0, ["#e60000"]);
        }
    }

    #[gpui::test]
    fn a_drag_ends_when_the_picker_is_disabled(cx: &mut TestAppContext) {
        let (stage, cx) = open(Stage::default(), cx);
        let at = |x: f32| point(px(x), px(80.));
        let left = MouseButton::Left;
        cx.simulate_mouse_down(at(100.), left, Modifiers::default());
        cx.simulate_mouse_move(at(144.), left, Modifiers::default());
        assert_eq!(heard(&stage, cx).0.len(), 2);
        for disabled in [true, false] {
            stage.update(cx, |stage, cx| {
                stage.disabled = disabled;
                cx.notify();
            });
            frames(cx, 1);
            cx.simulate_mouse_move(at(-90.), left, Modifiers::default());
        }
        cx.simulate_mouse_up(at(-90.), left, Modifiers::default());
        assert_eq!(heard(&stage, cx), (vec![], vec![]));
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "it rests");
    }

    #[gpui::test]
    fn escape_drops_what_is_typed_and_then_closes(cx: &mut TestAppContext) {
        let popover = true;
        let (stage, cx) = open(
            Stage {
                popover,
                ..Default::default()
            },
            cx,
        );
        cx.simulate_keystrokes("tab enter");
        let up = |key| gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        };
        cx.simulate_event(up("enter"));
        frames(cx, 60);
        cx.simulate_keystrokes("tab");
        frames(cx, 1);
        cx.simulate_input("12");
        cx.simulate_keystrokes("escape");
        assert_eq!(stage.update(cx, |stage, _| stage.opened.clone()), [true]);
        cx.simulate_keystrokes("escape");
        frames(cx, 60);
        // The focus is on the trigger again.
        cx.simulate_keystrokes("enter");
        cx.simulate_event(up("enter"));
        assert_eq!(
            stage.update(cx, |stage, _| stage.opened.clone()),
            [true, false, true]
        );
        assert_eq!(heard(&stage, cx), (vec![], vec![]));
    }
}
