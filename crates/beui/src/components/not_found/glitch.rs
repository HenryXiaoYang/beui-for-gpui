use super::page::{code_size, fluid, page};
use crate::{
    BlendMode, Transform, font,
    prelude::*,
    text::{Text, tracking},
    text_animation::scramble::Scramble,
};
use gpui::Role;

page! {
    /// A 404 page whose code runs through random letters as it appears, and splits into two colors
    /// under the pointer. With reduced motion it stands still.
    ///
    /// ```
    /// # use beui::not_found::NotFoundGlitch;
    /// NotFoundGlitch::new("missing").on_home(|_, _, _| { /* go home */ });
    /// ```
    NotFoundGlitch {}
}

const SCRAMBLE: Scramble = Scramble {
    glyphs: "ABCDEFGHJKLMNPQRSTUVWXYZ0123456789#%&@$?/\\",
    tick: 0.045,
    duration: Some(0.7),
    on_mount: true,
};

fn label(shown: SharedString) -> Text {
    text(shown).tracking(tracking::TIGHTER).tabular().nowrap()
}

impl RenderOnce for NotFoundGlitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.page.render(window, cx, |code, window, cx| {
            let size = fluid(80., 18., 176., window);
            let pointer = pointer("pointer", window, cx);
            let split = if pointer.hovered { 1. } else { 0. };
            let split = animated("split", split, Transition::css(0.15, Ease::OUT), window, cx);
            let ghosts = [("red", 0xff0040, 3.), ("cyan", 0x00e5ff, -3.)].map(|(id, color, x)| {
                let shown = SCRAMBLE.show(id, code.clone(), window, cx);
                (!motion::reduced_motion(cx)).then(|| {
                    let ghost = div()
                        .cover()
                        .text_left()
                        .text_color(rgb(color))
                        .child(label(shown));
                    effect(ghost)
                        .transform(Transform::new().translate(x * split, 0.))
                        .opacity(0.7 * split)
                        .blend(BlendMode::Screen)
                })
            });
            let shown = SCRAMBLE.show("code", code.clone(), window, cx);
            let group = code_size(pointer.track(div().id("group")), size);
            group
                .relative()
                .mono()
                .semibold()
                .text_color(cx.theme().foreground)
                .children(ghosts.into_iter().flatten())
                .child(
                    div()
                        .id("heading")
                        .relative()
                        .role(Role::Heading)
                        .aria_level(1)
                        .aria_label(code)
                        .font_family(font::DISPLAY)
                        .child(label(shown)),
                )
        })
    }
}
