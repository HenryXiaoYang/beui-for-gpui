/// A CSS-style transform. Functions apply in the order they are written, as in a CSS
/// `transform` list: `Transform::new().perspective(600.).rotate_y(25.)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform(pub(crate) [[f32; 4]; 4]);

impl Default for Transform {
    fn default() -> Self {
        Self::new()
    }
}

impl Transform {
    /// Changes nothing.
    pub const IDENTITY: Self = Self([
        [1., 0., 0., 0.],
        [0., 1., 0., 0.],
        [0., 0., 1., 0.],
        [0., 0., 0., 1.],
    ]);

    /// Changes nothing until you add functions to it.
    pub fn new() -> Self {
        Self::IDENTITY
    }

    /// Row-major 4x4 matrix, in CSS pixels.
    pub fn from_matrix(matrix: [[f32; 4]; 4]) -> Self {
        Self(matrix)
    }

    /// The row-major 4x4 matrix, in CSS pixels.
    pub fn matrix(&self) -> [[f32; 4]; 4] {
        self.0
    }

    /// `self` applied after `other`, the order nested elements compose in.
    pub fn then(self, other: Self) -> Self {
        let (a, b) = (self.0, other.0);
        Self(std::array::from_fn(|row| {
            std::array::from_fn(|column| (0..4).map(|k| a[row][k] * b[k][column]).sum())
        }))
    }

    /// Moves it right and down, in pixels.
    pub fn translate(self, x: f32, y: f32) -> Self {
        self.translate_3d(x, y, 0.)
    }

    /// Moves it right, down and towards the viewer, in pixels. `z` shows only after a
    /// [`perspective`](Self::perspective).
    pub fn translate_3d(self, x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::IDENTITY.0;
        (m[0][3], m[1][3], m[2][3]) = (x, y, z);
        self.then(Self(m))
    }

    /// Makes it `factor` times as large.
    pub fn scale(self, factor: f32) -> Self {
        self.scale_xy(factor, factor)
    }

    /// Makes it `x` times as wide and `y` times as high.
    pub fn scale_xy(self, x: f32, y: f32) -> Self {
        let mut m = Self::IDENTITY.0;
        (m[0][0], m[1][1]) = (x, y);
        self.then(Self(m))
    }

    /// Degrees, clockwise.
    pub fn rotate(self, degrees: f32) -> Self {
        let (s, c) = degrees.to_radians().sin_cos();
        let mut m = Self::IDENTITY.0;
        (m[0][0], m[0][1], m[1][0], m[1][1]) = (c, -s, s, c);
        self.then(Self(m))
    }

    /// Tips it over its horizontal axis, in degrees. The top goes away from the viewer.
    pub fn rotate_x(self, degrees: f32) -> Self {
        let (s, c) = degrees.to_radians().sin_cos();
        let mut m = Self::IDENTITY.0;
        (m[1][1], m[1][2], m[2][1], m[2][2]) = (c, -s, s, c);
        self.then(Self(m))
    }

    /// Turns it around its vertical axis, in degrees. The right side goes away from the viewer.
    pub fn rotate_y(self, degrees: f32) -> Self {
        let (s, c) = degrees.to_radians().sin_cos();
        let mut m = Self::IDENTITY.0;
        (m[0][0], m[0][2], m[2][0], m[2][2]) = (c, s, -s, c);
        self.then(Self(m))
    }

    /// Slants its vertical lines, in degrees.
    pub fn skew_x(self, degrees: f32) -> Self {
        let mut m = Self::IDENTITY.0;
        m[0][1] = degrees.to_radians().tan();
        self.then(Self(m))
    }

    /// Slants its horizontal lines, in degrees.
    pub fn skew_y(self, degrees: f32) -> Self {
        let mut m = Self::IDENTITY.0;
        m[1][0] = degrees.to_radians().tan();
        self.then(Self(m))
    }

    /// Has what follows look as if seen from `distance` pixels away. Write it first.
    pub fn perspective(self, distance: f32) -> Self {
        let mut m = Self::IDENTITY.0;
        m[3][2] = -1. / distance;
        self.then(Self(m))
    }

    /// Whether it changes nothing.
    pub fn is_identity(&self) -> bool {
        *self == Self::IDENTITY
    }

    /// Where a point of the element's plane lands, or `None` behind the viewer.
    pub fn apply(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let m = &self.0;
        let [px, py, w] = [0, 1, 3].map(|r| m[r][0] * x + m[r][1] * y + m[r][3]);
        (w > 1e-4).then_some((px / w, py / w))
    }

    /// Depth of a point of the element's plane; larger is nearer the viewer. For sorting
    /// siblings that share a 3D space, which GPUI would otherwise paint in tree order.
    pub fn depth(&self, x: f32, y: f32) -> f32 {
        let m = &self.0;
        m[2][0] * x + m[2][1] * y + m[2][3]
    }

    /// How far it moves things right and down, if it does nothing else.
    pub(crate) fn only_move(&self) -> Option<[f32; 2]> {
        let mut still = *self;
        let [right, down] = [0, 1].map(|row: usize| std::mem::take(&mut still.0[row][3]));
        // Going to device pixels and back rounds a little.
        let (now, never) = (still.0.as_flattened(), Self::IDENTITY.0);
        now.iter()
            .zip(never.as_flattened())
            .all(|(a, b)| (a - b).abs() < 1e-5)
            .then_some([right, down])
    }

    /// Whether the element faces the viewer, for CSS `backface-visibility: hidden`.
    pub fn faces_viewer(&self) -> bool {
        let corners = [(0., 0.), (1., 0.), (0., 1.)].map(|(x, y)| self.apply(x, y));
        let [Some(o), Some(x), Some(y)] = corners else {
            return false;
        };
        (x.0 - o.0) * (y.1 - o.1) - (x.1 - o.1) * (y.0 - o.0) > 0.
    }

    /// Moves the transform's origin to `(x, y)` and its units from CSS to device pixels.
    pub(crate) fn around(self, x: f32, y: f32, scale_factor: f32) -> Self {
        let to_device = Self::new().scale_3d(scale_factor);
        let from_device = Self::new().scale_3d(1. / scale_factor);
        to_device
            .translate(x, y)
            .then(self)
            .translate(-x, -y)
            .then(from_device)
    }

    fn scale_3d(self, factor: f32) -> Self {
        let mut m = Self::IDENTITY.0;
        (m[0][0], m[1][1], m[2][2]) = (factor, factor, factor);
        self.then(Self(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Option<(f32, f32)>, b: (f32, f32)) {
        let a = a.expect("in front of the viewer");
        assert!(
            (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3,
            "{a:?} != {b:?}"
        );
    }

    #[test]
    fn functions_apply_in_css_order() {
        close(
            Transform::new().translate(10., 0.).scale(2.).apply(1., 1.),
            (12., 2.),
        );
        close(
            Transform::new().scale(2.).translate(10., 0.).apply(1., 1.),
            (22., 2.),
        );
        close(Transform::new().rotate(90.).apply(1., 0.), (0., 1.));
    }

    #[test]
    fn origin_stays_put_at_any_scale_factor() {
        let t = Transform::new().rotate(37.).scale(1.4).around(20., 30., 2.);
        close(t.apply(40., 60.), (40., 60.));
    }

    #[test]
    fn half_turn_shows_the_back() {
        assert!(Transform::new().rotate_y(60.).faces_viewer());
        assert!(!Transform::new().rotate_y(120.).faces_viewer());
    }
}
