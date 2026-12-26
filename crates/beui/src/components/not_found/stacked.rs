use super::page::{code_size, fluid, page};
use crate::{Transform, font, prelude::*, shadow::Shadow, text::tracking};
use gpui::{Bounds, HitboxBehavior, MouseMoveEvent, Point, Role};

page! {
    /// A 404 page on a stack of cards that fans out under the pointer. With reduced motion it
    /// stays closed.
    ///
    /// ```
    /// # use beui::not_found::NotFoundStacked;
    /// NotFoundStacked::new("missing").caption("not in this deck");
    /// ```
    NotFoundStacked { caption: SharedString = "out of the deck" }
}

impl NotFoundStacked {
    /// The line under the code, shown in capitals. "Out of the deck" by default.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = caption.into();
        self
    }
}

const WIDTH: f32 = 256.;
const HEIGHT: f32 = 176.;

/// Where a card is: how far it is turned, in degrees, and moved.
type Pose = [f32; 3];

/// Whether a card in this pose covers a point given from the stack's centre.
fn covers([degrees, x, y]: Pose, at: [f32; 2]) -> bool {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [across, down] = [at[0] - x, at[1] - y];
    let [across, down] = [across * cos + down * sin, down * cos - across * sin];
    across.abs() <= WIDTH / 2. && down.abs() <= HEIGHT / 2.
}

impl RenderOnce for NotFoundStacked {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let caption = self.caption;
        self.page.render(window, cx, move |code, window, cx| {
            let theme = *cx.theme();
            let hovered = window.use_keyed_state("hovered", cx, |_, _| false);
            let fanned = *hovered.read(cx) && !motion::reduced_motion(cx);
            let mut pose = |id, out: Pose| {
                let pose = if fanned { out } else { [0.; 3] };
                animated(id, pose, motion::SPRING_PANEL, window, cx)
            };
            let left = pose("left", [-9., -28., 8.]);
            let right = pose("right", [9., 28., 8.]);
            let top = pose("top", [0., 0., -6.]);

            let shade = gpui::black().opacity(0.1);
            let card = |shadows: [Shadow; 2]| {
                div()
                    .cover()
                    .rounded(px(24.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.card)
                    .child(box_shadow(px(24.), shadows).border(1.))
            };
            let small = || {
                card([
                    shadow(0., 1., 3., 0., shade),
                    shadow(0., 1., 2., -1., shade),
                ])
            };
            let placed = |card: gpui::Div, [degrees, x, y]: Pose| {
                effect(card).transform(Transform::new().translate(x, y).rotate(degrees))
            };
            let size = fluid(56., 9., 80., window);
            let front = card([
                shadow(0., 4., 6., -1., shade),
                shadow(0., 2., 4., -2., shade),
            ])
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .child(
                code_size(div(), size)
                    .id("heading")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(code.clone())
                    .font_family(font::DISPLAY)
                    .semibold()
                    .text_color(theme.foreground)
                    .child(text(code).tracking(tracking::TIGHTER).nowrap()),
            )
            .child(
                div()
                    .type_xs()
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text(caption.to_uppercase()).tracking(tracking::WIDE)),
            );

            // The cards count as part of the stack wherever they are, as elements do in a browser.
            let poses = [[0.; 3], left, right, top];
            let watch = gpui::canvas(
                |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
                    let reach =
                        window.insert_hitbox(bounds.dilate(px(48.)), HitboxBehavior::Normal);
                    (reach, bounds.center())
                },
                move |_, (reach, center), window, _| {
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        let Point { x, y } = event.position - center;
                        let at = [f32::from(x), f32::from(y)];
                        let over =
                            reach.is_hovered(window) && poses.iter().any(|pose| covers(*pose, at));
                        hovered.update(cx, |hovered, cx| {
                            if *hovered != over {
                                *hovered = over;
                                cx.notify();
                            }
                        });
                    });
                },
            );
            div()
                .relative()
                .flex_none()
                .w(px(WIDTH))
                .h(px(HEIGHT))
                .child(placed(small(), left))
                .child(placed(small(), right))
                .child(placed(front, top))
                .child(watch.cover())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::covers;

    #[test]
    fn a_turned_card_covers_what_is_under_it() {
        let rest = [0.; 3];
        assert!(covers(rest, [127., 87.]) && !covers(rest, [129., 0.]));
        // Clockwise, so its right side is lower than its left.
        let turned = [9., 28., 8.];
        assert!(covers(turned, [130., 100.]) && !covers(turned, [130., -80.]));
        assert!(covers(turned, [28., 8.]));
    }
}
