//! Switches the app between light and dark.

use crate::{
    Filter, ShaderElement, Theme,
    action_swap::{ActionSwapIcon, SwapContent},
    interaction::focus_visible,
    overlay::overlay,
    prelude::*,
    shader,
    shadow::browser_ring,
};
use beui_enhance::{Snapshot, snapshot};
use gpui::{AbsoluteLength, ClickEvent, Entity, Global, Role, Size, WindowId};
use std::collections::HashMap;

/// How the new theme takes over the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeVariant {
    /// A growing rectangle.
    #[default]
    Rectangle,
    /// A growing circle.
    Circle,
    /// A growing circle that comes into focus.
    CircleBlur,
    /// Slats that open across the window like a shutter.
    Blinds,
}

/// Where a reveal starts. Blinds start everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum RevealStart {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
    /// The whole bottom edge, or its middle for a circle.
    #[default]
    BottomUp,
}

impl RevealStart {
    /// The first rectangle, as insets from the top, right, bottom and left.
    fn insets(self) -> [f32; 4] {
        match self {
            Self::TopLeft => [0., 1., 1., 0.],
            Self::TopRight => [0., 0., 1., 1.],
            Self::BottomLeft => [1., 1., 0., 0.],
            Self::BottomRight => [1., 0., 0., 1.],
            Self::Center => [0.5; 4],
            Self::BottomUp => [1., 0., 0., 0.],
        }
    }

    fn origin(self) -> [f32; 2] {
        match self {
            Self::TopLeft => [0., 0.],
            Self::TopRight => [1., 0.],
            Self::BottomLeft => [0., 1.],
            Self::BottomRight => [1., 1.],
            Self::Center => [0.5, 0.5],
            Self::BottomUp => [0.5, 1.],
        }
    }
}

/// A button that switches the app's [`Theme`] between light and dark, showing a sun or a moon, and
/// reveals the new one over the whole window. With reduced motion the theme changes at once.
/// To remember the choice, observe the global [`Theme`].
///
/// ```
/// # use beui::{prelude::*, theme_toggle::{ThemeToggle, ThemeVariant}};
/// ThemeToggle::new("theme").variant(ThemeVariant::Circle).icon_size(20.).p_2p5();
/// ```
#[derive(IntoElement)]
pub struct ThemeToggle {
    id: ElementId,
    variant: ThemeVariant,
    start: RevealStart,
    icon_size: f32,
    themes: (Theme, Theme),
    labels: ThemeToggleLabels,
    style: StyleRefinement,
}

/// What a [`ThemeToggle`] is called for assistive technology.
#[derive(Clone, Debug)]
pub struct ThemeToggleLabels {
    /// Name of the button while the app is dark, "Switch to light mode" by default.
    pub to_light: SharedString,
    /// Name of the button while the app is light, "Switch to dark mode" by default.
    pub to_dark: SharedString,
}

impl Default for ThemeToggleLabels {
    fn default() -> Self {
        Self {
            to_light: "Switch to light mode".into(),
            to_dark: "Switch to dark mode".into(),
        }
    }
}

impl ThemeToggle {
    /// A button as large as its icon, without padding or a background. `id` is unique among its
    /// siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ThemeVariant::default(),
            start: RevealStart::default(),
            icon_size: 24.,
            themes: (Theme::light(), Theme::dark()),
            labels: ThemeToggleLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The shape in which the new theme appears, [`ThemeVariant::Rectangle`] by default.
    pub fn variant(mut self, variant: ThemeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Where the new theme appears first, [`RevealStart::BottomUp`] by default.
    /// [`ThemeVariant::Blinds`] ignores it.
    pub fn start(mut self, start: RevealStart) -> Self {
        self.start = start;
        self
    }

    /// Width and height of the sun and the moon, 24px by default.
    pub fn icon_size(mut self, pixels: impl Into<Pixels>) -> Self {
        self.icon_size = f32::from(pixels.into());
        self
    }

    /// The themes to switch between, beUI's own by default. The button goes by their `dark` field,
    /// which has to be `true` for the second one only.
    pub fn themes(mut self, light: Theme, dark: Theme) -> Self {
        self.themes = (light, dark);
        self
    }

    /// Its words, for translation.
    pub fn labels(mut self, labels: ThemeToggleLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for ThemeToggle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ThemeToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().dark;
        let (light_theme, dark_theme) = self.themes;
        let ThemeToggleLabels { to_light, to_dark } = self.labels;
        let (label, key, icon) = if dark {
            (to_light, "dark", lucide::SUN)
        } else {
            (to_dark, "light", lucide::MOON)
        };
        let id = self.id.clone();
        window.with_id(self.id, |window| {
            let reveal = theme_reveal("reveal", window, cx);
            let layer = reveal.layer(window, cx);
            let (variant, start, size) = (self.variant, self.start, self.icon_size);
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            let ring = focus_visible("ring", &focus, window, cx).then(|| {
                let pixels = |length: Option<AbsoluteLength>| {
                    length.map_or(px(0.), |length| length.to_pixels(window.rem_size()))
                };
                let border = pixels(self.style.border_widths.top);
                // Chromium draws a button's ring over its border, whose inside this starts from.
                browser_ring(pixels(self.style.corner_radii.top_left) - border, 0.)
            });
            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .role(Role::Button)
                .aria_label(label)
                .track_focus(&focus)
                .on_click(move |_: &ClickEvent, window, cx| {
                    let next = if cx.theme().dark {
                        light_theme
                    } else {
                        dark_theme
                    };
                    reveal.switch(next, variant, start, window, cx);
                });
            button.style().refine(&self.style);
            button
                .children(ring)
                .child(
                    ActionSwapIcon::new("icon", key, SwapContent::new(move |_, _| icon.px(size)))
                        .size(px(size)),
                )
                .children(layer)
        })
    }
}

/// A change of theme that is being shown.
struct Change {
    serial: usize,
    old: Snapshot,
    /// How large the window was in the picture.
    window: Size<Pixels>,
    variant: ThemeVariant,
    start: RevealStart,
}

#[derive(Default)]
struct State {
    serial: usize,
    change: Option<Change>,
}

#[derive(Default)]
struct Showing {
    /// The change each window shows, of which there is one at a time.
    windows: HashMap<WindowId, gpui::WeakEntity<State>>,
    /// Counts the changes, since only the last one asked for may set the theme.
    turn: usize,
    /// The window whose next change waits for the last one to be gone from the screen.
    waiting: Option<WindowId>,
}

impl Global for Showing {}

/// Changes the theme with beUI's reveal, for controls other than [`ThemeToggle`].
///
/// ```
/// use beui::{Theme, prelude::*, theme_toggle::{RevealStart, ThemeVariant, theme_reveal}};
///
/// fn dark_button(window: &mut Window, cx: &mut App) -> impl IntoElement {
///     let reveal = theme_reveal("theme", window, cx);
///     let layer = reveal.layer(window, cx);
///     div()
///         .id("dark")
///         .child(text("Dark"))
///         .on_click(move |_, window, cx| {
///             reveal.switch(Theme::dark(), ThemeVariant::Blinds, RevealStart::Center, window, cx)
///         })
///         .children(layer)
/// }
/// ```
pub fn theme_reveal(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> ThemeReveal {
    ThemeReveal(window.use_keyed_state(id, cx, |_, _| State::default()))
}

/// Changes the app's theme with a reveal over one window. Comes from [`theme_reveal`].
#[derive(Clone)]
pub struct ThemeReveal(Entity<State>);

impl ThemeReveal {
    /// Makes `theme` the app's, and reveals it over the window. Other windows change at once.
    pub fn switch(
        &self,
        theme: Theme,
        variant: ThemeVariant,
        start: RevealStart,
        window: &mut Window,
        cx: &mut App,
    ) {
        let key = window.window_handle().window_id();
        let showing = cx.default_global::<Showing>();
        showing.turn += 1;
        let turn = showing.turn;
        let waiting = showing.waiting.take() == Some(key);
        let shown = showing.windows.remove(&key);
        let interrupted = shown
            .and_then(|state| state.upgrade())
            .is_some_and(|state| state.update(cx, |state, _| state.change.take().is_some()));
        if motion::reduced_motion(cx) {
            return theme.set(cx);
        }
        let state = self.0.clone();
        let begin = move |window: &mut Window, cx: &mut App| {
            let showing = cx.default_global::<Showing>();
            if showing.turn != turn {
                return;
            }
            showing.waiting = None;
            showing.windows.retain(|_, state| state.upgrade().is_some());
            showing.windows.insert(key, state.downgrade());
            let old = snapshot(window);
            state.update(cx, |state, _| {
                state.serial += 1;
                state.change = Some(Change {
                    serial: state.serial,
                    old,
                    window: window.viewport_size(),
                    variant,
                    start,
                });
            });
            theme.set(cx);
        };
        if interrupted || waiting {
            cx.default_global::<Showing>().waiting = Some(key);
            // The picture has to be of the window without the reveal that was cut short.
            window.refresh();
            window.on_next_frame(move |window, _| {
                window.on_next_frame(begin);
            });
        } else {
            begin(window, cx);
        }
    }

    /// What hides the new theme until it is revealed. It goes anywhere in the element, on every
    /// render.
    pub fn layer(&self, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
        let change = self.0.read(cx).change.as_ref()?;
        let (serial, variant, start) = (change.serial, change.variant, change.start);
        let old = change.old.clone();
        let resized = change.window != window.viewport_size();
        let (duration, ease) = match variant {
            ThemeVariant::Rectangle => (0.4, Ease::CSS_OUT),
            ThemeVariant::Circle | ThemeVariant::CircleBlur => (0.7, Ease::TAILWIND),
            ThemeVariant::Blinds => (0.7, Ease::OUT),
        };
        let id = ("elapsed", self.0.entity_id());
        let elapsed = motion::elapsed(id, serial, Some(duration), window, cx);
        // Browsers skip the rest too when their window is resized.
        if elapsed >= duration || resized {
            self.0.update(cx, |state, _| state.change = None);
            return None;
        }
        let progress = ease.at(elapsed / duration);
        let blur = match variant {
            ThemeVariant::CircleBlur => 8. * (1. - progress),
            _ => 0.,
        };
        let covered = Covered {
            variant,
            start,
            progress,
            blur,
        };
        let layers = div()
            .cover()
            .when(blur > 0., |this| {
                this.child(effect(div().cover()).backdrop(Filter::Blur(blur)))
            })
            .child(effect(old.picture().cover()).mask(covered.mask().size_full()));
        // As in a browser, nothing can be pressed meanwhile.
        Some(
            overlay(("layer", self.0.entity_id()), layers)
                .modal()
                .notice(),
        )
    }
}

/// The part of the window that still shows the old theme.
struct Covered {
    variant: ThemeVariant,
    start: RevealStart,
    progress: f32,
    /// How blurred the new theme is, in pixels.
    blur: f32,
}

const COVERED: &str = "
fn coverage(distance: f32) -> f32 { return clamp(0.5 - distance / px, 0.0, 1.0); }

// How much of a blur's bell curve lies on the near side of an edge at this distance.
fn within(distance: f32, sigma: f32) -> f32 {
    let x = distance / (sigma * 1.41421356);
    let a = abs(x);
    let d = 1.0 + a * (0.278393 + a * (0.230389 + a * (0.000972 + a * 0.078108)));
    return 0.5 + 0.5 * sign(x) * (1.0 - 1.0 / (d * d * d * d));
}

fn revealed(p: vec2<f32>, size: vec2<f32>) -> f32 {
    let shape = uniforms[0];
    let kind = uniforms[1].x;
    let blur = uniforms[1].y;
    if kind < 0.5 {
        // Chromium shows every pixel that the rectangle touches.
        let start = floor(shape.wx * size / px + 0.001) * px;
        let end = ceil((size - shape.yz * size) / px - 0.001) * px;
        return select(0.0, 1.0, all(p > start) && all(p < end));
    }
    if kind < 1.5 {
        let radius = shape.z * length(size) / 1.41421356;
        let circle = coverage(distance(p, shape.xy * size) - radius);
        if blur <= 0.0 { return circle; }
        // Nothing outside the window takes part in the blur, so the edges are see-through.
        let edges = min(p, size - p);
        return circle * within(edges.x, blur) * within(edges.y, blur);
    }
    let at = p.x - floor(p.x / 72.0) * 72.0;
    let solid = max(shape.x, 0.0);
    let clear = max(shape.x + 20.0, solid);
    return 1.0 - clamp((at - solid) / max(clear - solid, 0.0001), 0.0, 1.0);
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0 - revealed(p, size));
}
";

impl Covered {
    /// The shape in the shader's terms, and which kind it is.
    fn shape(&self) -> ([f32; 4], f32) {
        match self.variant {
            ThemeVariant::Rectangle => {
                let insets = self.start.insets();
                (insets.map(|inset| inset * (1. - self.progress)), 0.)
            }
            ThemeVariant::Circle | ThemeVariant::CircleBlur => {
                let [x, y] = self.start.origin();
                ([x, y, 1.5 * self.progress, 0.], 1.)
            }
            ThemeVariant::Blinds => ([-20. + 92. * self.progress, 0., 0., 0.], 2.),
        }
    }

    fn mask(&self) -> ShaderElement {
        let (shape, kind) = self.shape();
        shader(COVERED).uniforms([shape, [kind, self.blur, 0., 0.]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    #[test]
    fn a_reveal_starts_with_nothing_and_ends_with_everything() {
        let covered = |variant, progress| Covered {
            variant,
            start: RevealStart::TopLeft,
            progress,
            blur: 0.,
        };
        let shape = |variant, progress| covered(variant, progress).shape().0;
        assert_eq!(shape(ThemeVariant::Rectangle, 0.), [0., 1., 1., 0.]);
        assert_eq!(shape(ThemeVariant::Rectangle, 1.), [0.; 4]);
        assert_eq!(shape(ThemeVariant::Circle, 0.)[2], 0.);
        assert_eq!(shape(ThemeVariant::Circle, 1.)[2], 1.5);
        assert_eq!(shape(ThemeVariant::Blinds, 0.)[0], -20.);
        assert_eq!(shape(ThemeVariant::Blinds, 1.)[0], 72.);
    }

    struct Stage;

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let toggles = div()
                .size_full()
                .child(ThemeToggle::new("one"))
                .child(ThemeToggle::new("two").variant(ThemeVariant::Blinds));
            crate::interaction::browser_focus(toggles, window, cx)
        }
    }

    fn frames(cx: &mut VisualTestContext, count: usize) {
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }

    fn key(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
    }

    fn showing(cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| {
            let key = window.window_handle().window_id();
            let state = cx.default_global::<Showing>().windows.get(&key).cloned();
            state
                .and_then(|state| state.upgrade())
                .is_some_and(|state| state.read(cx).change.is_some())
        })
    }

    #[gpui::test]
    fn the_keyboard_switches_back_and_forth_even_halfway(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            Theme::light().set(cx);
        });
        let (_, cx) = cx.add_window_view(|_, _| Stage);
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        key(cx, "tab");
        key(cx, "enter");
        assert!(cx.update(|_, cx| cx.theme().dark));
        frames(cx, 5);
        assert!(showing(cx));
        // The other toggle takes over from the reveal of the first.
        key(cx, "tab");
        key(cx, "space");
        frames(cx, 5);
        assert!(!cx.update(|_, cx| cx.theme().dark) && showing(cx));
        frames(cx, 60);
        assert!(!showing(cx));

        cx.update(|_, cx| cx.set_reduce_motion(true));
        key(cx, "enter");
        assert!(cx.update(|_, cx| cx.theme().dark) && !showing(cx));
    }

    struct Revealed(Option<ThemeReveal>);

    impl Render for Revealed {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let reveal = theme_reveal("theme", window, cx);
            let layer = reveal.layer(window, cx);
            self.0 = Some(reveal);
            div().size_full().children(layer)
        }
    }

    #[gpui::test]
    fn the_last_of_quick_changes_wins_in_every_window(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            Theme::light().set(cx);
        });
        let mut windows = [(); 2].map(|()| {
            let window = cx.add_window(|_, _| Revealed(None));
            VisualTestContext::from_window(window.into(), cx)
        });
        let switch = |cx: &mut VisualTestContext, theme: Theme| {
            cx.update(|window, cx| {
                let stage = window.root::<Revealed>().flatten().expect("the stage");
                let reveal = stage.read(cx).0.clone().expect("a drawn stage");
                reveal.switch(theme, ThemeVariant::Circle, RevealStart::Center, window, cx);
            });
        };
        let mut sepia = Theme::light();
        sepia.background = rgb(0xf4ecd8).into();
        let [one, two] = &mut windows;
        switch(one, Theme::dark());
        // This one has to wait until the first reveal is gone, and is overtaken meanwhile.
        switch(one, sepia);
        switch(two, Theme::dark());
        frames(one, 5);
        frames(two, 5);
        assert!(two.update(|_, cx| cx.theme().dark));

        switch(two, Theme::light());
        switch(two, sepia);
        frames(two, 5);
        assert_eq!(two.update(|_, cx| cx.theme().background), sepia.background);
    }

    #[gpui::test]
    fn resizing_the_window_ends_a_reveal(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage);
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        key(cx, "tab");
        key(cx, "enter");
        frames(cx, 5);
        assert!(showing(cx));
        cx.simulate_resize(gpui::size(px(500.), px(400.)));
        frames(cx, 2);
        assert!(!showing(cx));
    }
}
