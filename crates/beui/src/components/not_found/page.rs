//! What the five pages have in common.

use crate::{interaction::focus_visible, prelude::*, shadow::browser_ring};
use gpui::{ClickEvent, KeyboardButton, Role};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The stage, the words under the code and the two buttons.
pub(super) struct Page {
    pub id: ElementId,
    pub code: SharedString,
    pub title: SharedString,
    pub description: SharedString,
    pub home: Link,
    pub browse: Link,
    pub style: StyleRefinement,
}

pub(super) struct Link {
    pub label: SharedString,
    pub on_click: Option<OnClick>,
}

/// Defines a page and the settings that all of them have. `$field` is what is special to one.
macro_rules! page {
    ($(#[$doc:meta])* $name:ident { $($field:ident: $type:ty = $default:expr),* $(,)? }) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            page: crate::components::not_found::page::Page,
            $($field: $type,)*
        }

        impl $name {
            /// Says 404 over two buttons, as wide as its parent and at least 420px high. `id` is
            /// unique among its siblings.
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self {
                    page: crate::components::not_found::page::Page::new(id.into()),
                    $($field: $default.into(),)*
                }
            }

            /// The big code, "404" by default.
            pub fn code(mut self, code: impl Into<SharedString>) -> Self {
                self.page.code = code.into();
                self
            }

            /// The heading under the code. "Page not found" by default.
            pub fn title(mut self, title: impl Into<SharedString>) -> Self {
                self.page.title = title.into();
                self
            }

            /// The line under the heading. "The page you are looking for moved, vanished, or never
            /// existed." by default.
            pub fn description(mut self, description: impl Into<SharedString>) -> Self {
                self.page.description = description.into();
                self
            }

            /// The label of the first button, "Back home" by default.
            pub fn home_label(mut self, label: impl Into<SharedString>) -> Self {
                self.page.home.label = label.into();
                self
            }

            /// The label of the second button, "Browse components" by default.
            pub fn browse_label(mut self, label: impl Into<SharedString>) -> Self {
                self.page.browse.label = label.into();
                self
            }

            /// Called when the first button is clicked or Enter is pressed on it. Without this the
            /// button is there but does nothing.
            pub fn on_home(
                mut self,
                handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.page.home.on_click = Some(Box::new(handler));
                self
            }

            /// Called when the second button is clicked or Enter is pressed on it. Without this the
            /// button is there but does nothing.
            pub fn on_browse(
                mut self,
                handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.page.browse.on_click = Some(Box::new(handler));
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.page.style
            }
        }
    };
}
pub(super) use page;

/// Sets text in one line as high as its letters. The height is stated because GPUI rounds the ones
/// it measures, which would move all that follows.
pub(super) fn code_size<E: Styled>(element: E, size: Pixels) -> E {
    element.text_size(size).line_height(size).h(size)
}

/// A size in CSS `vw`, within limits in pixels.
pub(super) fn fluid(min: f32, percent: f32, max: f32, window: &Window) -> Pixels {
    let width = f32::from(window.viewport_size().width);
    px((width * percent / 100.).max(min).min(max))
}

impl Page {
    pub fn new(id: ElementId) -> Self {
        let link = |label: &'static str| Link {
            label: label.into(),
            on_click: None,
        };
        Self {
            id,
            code: "404".into(),
            title: "Page not found".into(),
            description: "The page you are looking for moved, vanished, or never existed.".into(),
            home: link("Back home"),
            browse: link("Browse components"),
            style: StyleRefinement::default(),
        }
    }

    /// The page with what `show` makes of the code at its top.
    pub fn render<E: IntoElement>(
        self,
        window: &mut Window,
        cx: &mut App,
        show: impl FnOnce(SharedString, &mut Window, &mut App) -> E,
    ) -> impl IntoElement {
        let theme = *cx.theme();
        let mut stage = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_8()
            .w_full()
            .min_h(px(420.))
            .px_4()
            .text_center();
        stage.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let shown = window.with_id("code", |window| show(self.code, window, cx));
            let words = div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .type_lg()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(self.title).id("title")),
                )
                .child(
                    div()
                        .max_w(px(384.))
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text(self.description).id("description")),
                );
            let buttons = div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_3()
                .child(self.home.render(true, window, cx))
                .child(self.browse.render(false, window, cx));
            stage.child(shown).child(words).child(buttons)
        })
    }
}

impl Link {
    fn render(self, primary: bool, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = if primary { "home" } else { "browse" };
        window.with_id(id, |window| {
            let pointer = pointer("pointer", window, cx);
            let focus = window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            let ringed = focus_visible("ring", &focus, window, cx);
            let (rest, hovered, color) = if primary {
                let faded = alpha(theme.primary, 0.9);
                (theme.primary, faded, theme.primary_foreground)
            } else {
                (theme.card, alpha(theme.muted, 0.6), theme.foreground)
            };
            let background = if pointer.hovered { hovered } else { rest };
            let background = animated("background", background, Transition::CSS, window, cx);
            let scale = match (pointer.pressed, pointer.hovered) {
                _ if motion::reduced_motion(cx) => 1.,
                (true, _) => 0.96,
                (false, true) => 1.02,
                (false, false) => 1.,
            };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let on_click = self.on_click;
            let link = pointer
                .track(div().id(id).track_focus(&focus))
                .relative()
                .flex()
                .flex_none()
                .h_11()
                .items_center()
                .justify_center()
                .rounded_full()
                .px_6()
                .type_sm()
                .medium()
                .cursor_pointer()
                .role(Role::Link)
                .aria_label(self.label.clone())
                .bg(background)
                .text_color(color)
                .when(!primary, |this| this.border_1().border_color(theme.border))
                .on_click(move |event, window, cx| {
                    // Space presses buttons, not links.
                    let space = matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Space);
                    if let Some(on_click) = on_click.as_ref().filter(|_| !space) {
                        on_click(event, window, cx);
                    }
                })
                // beUI's links have an `outline-offset` of 1px.
                .children(ringed.then(|| browser_ring(px(9999.), 1.)))
                .child(text(self.label).nowrap());
            effect(link).transform(crate::Transform::new().scale(scale))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{not_found::*, prelude::*};
    use gpui::{Context, Global, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext};

    #[derive(Default)]
    struct Clicks(Vec<&'static str>);

    impl Global for Clicks {}

    struct Stage;

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let log = |name| {
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    cx.global_mut::<Clicks>().0.push(name)
                }
            };
            let pages = div()
                .child(
                    NotFoundGlitch::new("glitch")
                        .on_home(log("home"))
                        .on_browse(log("browse")),
                )
                .child(NotFoundMagnetic::new("magnetic").code(""))
                .child(NotFoundSpotlight::new("spotlight").code("").title(""))
                .child(NotFoundStacked::new("stacked").code("").caption(""))
                .child(NotFoundTerminal::new("terminal").code("").error(""));
            crate::interaction::browser_focus(pages, window, cx)
        }
    }

    fn key(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn enter_follows_a_link_and_space_does_not(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_global(Clicks::default());
        });
        let (_, cx) = cx.add_window_view(|_, _| Stage);
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        for pressed in ["tab", "space", "enter", "tab", "enter"] {
            key(cx, pressed);
        }
        let clicks = cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Clicks>().0));
        assert_eq!(clicks, ["home", "browse"]);
    }
}
