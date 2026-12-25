use crate::{Transform, marker, marker::Marker};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Corners, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, Window,
};
use std::{panic::Location, rc::Rc};

/// A CSS filter function. Lengths are CSS pixels, and `Blur` takes the CSS radius, which is the
/// Gaussian's standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Filter {
    Blur(f32),
    Brightness(f32),
    Contrast(f32),
    Grayscale(f32),
    Saturate(f32),
    Invert(f32),
    Sepia(f32),
    /// Degrees.
    HueRotate(f32),
    /// SVG `feColorMatrix`: four rows of red, green, blue, alpha and offset, on straight alpha.
    ColorMatrix([[f32; 5]; 4]),
    DropShadow {
        x: f32,
        y: f32,
        blur: f32,
        color: Hsla,
    },
}

/// CSS `mix-blend-mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    PlusLighter,
}

/// A layer as the renderer sees it, in device pixels.
#[derive(Clone, Debug)]
pub(crate) struct LayerParams {
    /// Maps the painted position of a pixel to where it is shown.
    pub transform: Transform,
    pub opacity: f32,
    pub filters: Vec<Filter>,
    pub backdrop: Vec<Filter>,
    pub blend: BlendMode,
    /// The element's box as `x, y, width, height`.
    pub shape: [f32; 4],
    /// Top left, top right, bottom right, bottom left.
    pub radii: [f32; 4],
    pub clip: bool,
}

/// Draws `child` as one layer. See the methods for what can be done to it.
///
/// Layers cost a render pass each, so an effect whose settings change nothing paints its child
/// directly.
pub fn effect(child: impl IntoElement) -> Effect {
    Effect {
        child: child.into_any_element(),
        mask: None,
        transform: Transform::IDENTITY,
        origin: (0.5, 0.5),
        opacity: 1.,
        filters: Vec::new(),
        backdrop: Vec::new(),
        blend: BlendMode::Normal,
        radii: Corners::default(),
        clip: false,
        backface_hidden: false,
    }
}

pub struct Effect {
    child: AnyElement,
    mask: Option<AnyElement>,
    transform: Transform,
    origin: (f32, f32),
    opacity: f32,
    filters: Vec<Filter>,
    backdrop: Vec<Filter>,
    blend: BlendMode,
    radii: Corners<Pixels>,
    clip: bool,
    backface_hidden: bool,
}

impl Effect {
    /// Moves what is painted, not the layout, like CSS. Hit testing keeps using the untransformed
    /// box, so give a control that travels far its own offset instead.
    pub fn transform(mut self, transform: Transform) -> Self {
        self.transform = transform;
        self
    }

    /// CSS `transform-origin` as fractions of the box. The centre by default.
    pub fn origin(mut self, x: f32, y: f32) -> Self {
        self.origin = (x, y);
        self
    }

    /// Fades the layer as a whole, so overlapping children don't show through each other.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0., 1.);
        self
    }

    /// Appends a filter, as in a CSS `filter` list.
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    pub fn blur(self, radius: f32) -> Self {
        self.filter(Filter::Blur(radius))
    }

    /// Appends a filter for what is behind the box, as in a CSS `backdrop-filter` list.
    pub fn backdrop(mut self, filter: Filter) -> Self {
        self.backdrop.push(filter);
        self
    }

    /// The box's corner radii, which shape the backdrop and [`clip`](Self::clip).
    pub fn rounded(mut self, radii: impl Into<Corners<Pixels>>) -> Self {
        self.radii = radii.into();
        self
    }

    /// Clips the child to the rounded box, like CSS `overflow: hidden`. GPUI's own overflow
    /// clipping is always rectangular.
    pub fn clip(mut self) -> Self {
        self.clip = true;
        self
    }

    /// Multiplies the layer by the alpha of `mask`, which is laid out over the box. A gradient
    /// makes a CSS `mask-image`; text over a gradient child makes `background-clip: text`; a
    /// path makes a `clip-path`.
    pub fn mask(mut self, mask: impl IntoElement) -> Self {
        self.mask = Some(mask.into_any_element());
        self
    }

    pub fn blend(mut self, mode: BlendMode) -> Self {
        self.blend = mode;
        self
    }

    /// Hides the layer while its transform turns it away from the viewer.
    pub fn backface_hidden(mut self) -> Self {
        self.backface_hidden = true;
        self
    }

    fn is_noop(&self) -> bool {
        self.mask.is_none()
            && self.transform.is_identity()
            && self.opacity == 1.
            && self.filters.iter().all(is_noop_filter)
            && self.backdrop.is_empty()
            && self.blend == BlendMode::Normal
            && !self.clip
    }

    fn params(&self, bounds: Bounds<Pixels>, scale: f32) -> LayerParams {
        let [x, y, w, h] = [
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        ]
        .map(f32::from);
        let (origin_x, origin_y) = (x + w * self.origin.0, y + h * self.origin.1);
        let to_device = |filters: &[Filter]| -> Vec<Filter> {
            filters
                .iter()
                .filter(|filter| !is_noop_filter(filter))
                .map(|filter| match *filter {
                    Filter::Blur(radius) => Filter::Blur(radius * scale),
                    Filter::DropShadow { x, y, blur, color } => Filter::DropShadow {
                        x: x * scale,
                        y: y * scale,
                        blur: blur * scale,
                        color,
                    },
                    other => other,
                })
                .collect()
        };
        let radii = self.radii.clamp_radii_for_quad_size(bounds.size);
        LayerParams {
            transform: self.transform.around(origin_x, origin_y, scale),
            opacity: self.opacity,
            filters: to_device(&self.filters),
            backdrop: to_device(&self.backdrop),
            blend: self.blend,
            shape: [x, y, w, h].map(|v| (v * scale).round()),
            radii: [
                radii.top_left,
                radii.top_right,
                radii.bottom_right,
                radii.bottom_left,
            ]
            .map(|radius| f32::from(radius) * scale),
            clip: self.clip,
        }
    }
}

fn is_noop_filter(filter: &Filter) -> bool {
    match *filter {
        Filter::Blur(v)
        | Filter::Grayscale(v)
        | Filter::Invert(v)
        | Filter::Sepia(v)
        | Filter::HueRotate(v) => v == 0.,
        Filter::Brightness(v) | Filter::Contrast(v) | Filter::Saturate(v) => v == 1.,
        Filter::ColorMatrix(_) | Filter::DropShadow { .. } => false,
    }
}

impl Element for Effect {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
        if let Some(mask) = &mut self.mask {
            mask.prepaint_as_root(
                bounds.origin,
                bounds.size.map(AvailableSpace::Definite),
                window,
                cx,
            );
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.backface_hidden && !self.transform.faces_viewer() {
            return;
        }
        if self.is_noop() || !marker::effects_available() {
            if self.opacity > 0. {
                self.child.paint(window, cx);
            }
            return;
        }
        // An invisible layer still paints, because painting is what registers the child's
        // listeners; the renderer skips it.
        let params = Rc::new(self.params(bounds, window.scale_factor()));
        if !marker::paint(window, Marker::Layer(params)) {
            return;
        }
        self.child.paint(window, cx);
        if let Some(mask) = &mut self.mask {
            marker::paint(window, Marker::Mask);
            mask.paint(window, cx);
            marker::paint(window, Marker::End);
        }
        marker::paint(window, Marker::End);
    }
}
