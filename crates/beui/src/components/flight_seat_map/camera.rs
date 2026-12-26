//! The camera behind the cabin, which is laid out flat and then tipped back.

use crate::{Transform, prelude::*};
use gpui::Bounds;

/// Distance of the camera.
const PERSPECTIVE: f32 = 2400.;
/// Space under the cabin in the stage.
const FOOT: f32 = 16.;

/// Looks at the cabin from the middle of the stage's bottom edge.
#[derive(Clone, Copy, Debug)]
pub(super) struct Camera {
    /// The stage's size.
    pub stage: [f32; 2],
    /// The cabin's size, laid out flat.
    pub cabin: [f32; 2],
    /// How much the cabin shrinks to fit a narrow stage.
    pub fit: f32,
    /// Degrees the floor tips away.
    pub tilt: f32,
}

impl Camera {
    /// `tilt` is where the cabin comes to rest, which decides how high the stage is: a floor of
    /// length h tipped by θ spans h·cosθ·p / (p + h·sinθ) on screen.
    pub fn new(width: f32, cabin: [f32; 2], tilt: f32) -> Self {
        let fit = ((width - 16.) / cabin[0]).clamp(0.01, 1.);
        let length = cabin[1].round();
        let (sin, cos) = tilt.to_radians().sin_cos();
        // Fitting shrinks the cabin across the screen but not in depth.
        let height = length * fit * cos * PERSPECTIVE / (PERSPECTIVE + length * sin);
        Self {
            stage: [width, height.max(0.).ceil() + 36.],
            cabin,
            fit,
            tilt,
        }
    }

    /// From the flat cabin, whose origin is its top left corner, to the stage.
    fn matrix(&self) -> Transform {
        let ([width, height], [w, h]) = (self.stage, self.cabin);
        Transform::new()
            .translate(width / 2., height)
            .perspective(PERSPECTIVE)
            .translate(0., -FOOT)
            .scale_xy(self.fit, self.fit)
            .rotate_x(self.tilt)
            .translate(-w / 2., -h)
    }

    /// Where a point above the floor is on the stage.
    pub fn project(&self, [x, y, z]: [f32; 3]) -> [f32; 2] {
        let at = self.matrix().translate_3d(0., 0., z).apply(x, y);
        at.map_or([0., 0.], |(x, y)| [x, y])
    }

    /// The point of the floor that a point above it covers.
    pub fn below(&self, at: [f32; 3]) -> [f32; 2] {
        let [x, y] = self.project(at);
        let ([width, height], [w, h]) = (self.stage, self.cabin);
        let (sin, cos) = self.tilt.to_radians().sin_cos();
        let down = y - height;
        let along = (down + FOOT) / (self.fit * cos + down * sin / PERSPECTIVE);
        let near = 1. - along * sin / PERSPECTIVE;
        [(x - width / 2.) * near / self.fit + w / 2., along + h]
    }

    /// The box around `corners` on the stage.
    pub fn cover(&self, corners: impl IntoIterator<Item = [f32; 3]>) -> Bounds<Pixels> {
        let start = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        let [left, top, right, bottom] = corners.into_iter().fold(start, |all, corner| {
            let [x, y] = self.project(corner);
            [all[0].min(x), all[1].min(y), all[2].max(x), all[3].max(y)]
        });
        Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom)))
    }

    /// Draws `child` into a part of the cabin, `[x, y, width, height]` laid out flat, that `local`
    /// lifts off the floor.
    pub fn place(
        &self,
        [x, y, w, h]: [f32; 4],
        local: Transform,
        child: impl IntoElement,
    ) -> gpui::Div {
        let matrix = self.matrix().then(local);
        let (middle_x, middle_y) = matrix.apply(x + w / 2., y + h / 2.).unwrap_or_default();
        // An effect loses what lies outside the window before it moves it, so the element is where
        // it will be seen.
        let (left, top) = ((middle_x - w / 2.).round(), (middle_y - h / 2.).round());
        let transform = Transform::new()
            .translate(-left, -top)
            .then(matrix)
            .translate(x, y);
        div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(w))
            .h(px(h))
            .child(
                effect(div().relative().size_full().child(child))
                    .origin(0., 0.)
                    .transform(transform),
            )
    }

    /// Stands something up on its bottom edge at `y`, by `degrees` like CSS `rotateX`.
    pub fn standing(y: f32, degrees: f32) -> Transform {
        Transform::new()
            .translate(0., y)
            .rotate_x(degrees)
            .translate(0., -y)
    }

    /// The corners of a box on the floor.
    pub fn corners([x, y, w, h]: [f32; 4]) -> [[f32; 3]; 4] {
        [[x, y], [x + w, y], [x + w, y + h], [x, y + h]].map(|[x, y]| [x, y, 0.])
    }

    /// The top corners of something `height` high that stands on its bottom edge from `x` to
    /// `x + w` at `y`.
    pub fn tops([x, y, w]: [f32; 3], height: f32, degrees: f32) -> [[f32; 3]; 2] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        [x, x + w].map(|x| [x, y - height * cos, -height * sin])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAMERA: Camera = Camera {
        stage: [600., 606.],
        cabin: [476., 974.],
        fit: 0.8,
        tilt: 42.,
    };

    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        (a[0] - b[0]).abs() < 0.02 && (a[1] - b[1]).abs() < 0.02
    }

    #[test]
    fn the_stage_is_as_high_as_the_cabin_looks() {
        let camera = Camera::new(600., [476., 974.], 42.);
        assert_eq!(camera.fit, 1.);
        assert_eq!(camera.stage[1], 606.);
        let top = camera.project([238., 0., 0.])[1];
        assert!((16. ..=26.).contains(&top), "{top}");
        assert_eq!(camera.project([238., 974., 0.]), [300., 590.]);
        assert_eq!(Camera::new(300., [476., 974.], 0.).fit, 284. / 476.);
    }

    #[test]
    fn a_point_covers_the_floor_below_it() {
        for at in [[40., 100., 10.], [400., 900., 30.], [238., 500., 0.]] {
            let [x, y] = CAMERA.below(at);
            assert!(near(CAMERA.project([x, y, 0.]), CAMERA.project(at)));
        }
    }

    #[test]
    fn what_stands_rises_towards_the_viewer() {
        let [top, _] = Camera::tops([100., 500., 56.], 65., -90.);
        assert!((top[1] - 500.).abs() < 1e-3 && (top[2] - 65.).abs() < 1e-3);
        let (x, y) = CAMERA
            .matrix()
            .then(Camera::standing(500., -90.))
            .apply(100., 435.)
            .unwrap();
        assert!(near([x, y], CAMERA.project(top)));
    }
}
