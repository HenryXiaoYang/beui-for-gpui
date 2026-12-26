use crate::{
    Transform, marker,
    marker::Marker,
    shader::{ShaderParams, checked_uniforms},
};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Corners, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Window,
};
use std::{cell::Cell, panic::Location, rc::Rc};

/// A CSS filter function. Lengths are CSS pixels, and `Blur` takes the CSS radius, which is the
/// Gaussian's standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Filter {
    /// The radius in pixels.
    Blur(f32),
    /// 1 changes nothing, 0 is black, 2 twice as bright.
    Brightness(f32),
    /// 1 changes nothing, 0 is gray.
    Contrast(f32),
    /// From 0, which changes nothing, to 1, which leaves no color.
    Grayscale(f32),
    /// 1 changes nothing, 0 leaves no color, 2 has twice as much.
    Saturate(f32),
    /// From 0, which changes nothing, to 1, the negative.
    Invert(f32),
    /// From 0, which changes nothing, to 1.
    Sepia(f32),
    /// Degrees.
    HueRotate(f32),
    /// SVG `feColorMatrix`: four rows of red, green, blue, alpha and offset, on straight alpha.
    ColorMatrix([[f32; 5]; 4]),
    /// A shadow in the shape of what is painted, under it.
    DropShadow {
        /// How far it is moved to the right.
        x: f32,
        /// How far it is moved down.
        y: f32,
        /// The Gaussian's standard deviation, as in [`Filter::Blur`]. That of a CSS `box-shadow` is
        /// half its radius.
        blur: f32,
        /// The shadow's color.
        color: Hsla,
    },
}

/// CSS `mix-blend-mode`, by the same names. `Normal` draws over what is behind.
#[allow(missing_docs)]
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

thread_local! {
    static DISPLACED: Cell<bool> = const { Cell::new(false) };
}

/// Whether an effect around what is being prepainted moves it, so that its bounds don't tell where
/// it shows.
pub fn displaced() -> bool {
    DISPLACED.get()
}

/// A layer as the renderer sees it, in device pixels.
#[derive(Clone, Debug)]
pub(crate) struct LayerParams {
    /// Maps the painted position of a pixel to where it is shown.
    pub transform: Transform,
    pub opacity: f32,
    pub filters: Vec<Filter>,
    pub shader: Option<ShaderParams>,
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
        shader: None,
        backdrop: Vec::new(),
        blend: BlendMode::Normal,
        radii: Corners::default(),
        clip: false,
        backface_hidden: false,
    }
}

/// An element drawn as one layer, from [`effect`]. It takes no styles: it is as large as its child.
pub struct Effect {
    child: AnyElement,
    mask: Option<AnyElement>,
    transform: Transform,
    origin: (f32, f32),
    opacity: f32,
    filters: Vec<Filter>,
    shader: Option<(SharedString, Vec<[f32; 4]>)>,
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
    ///
    /// GPUI's `overflow_hidden` on an ancestor, and the window's edge, cut the child before it is
    /// filtered, so a blurred panel that crosses such an edge fades out there. CSS cuts the
    /// result. For that, use [`clip`](Self::clip) on the ancestor in place of `overflow_hidden`.
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    /// CSS `blur()`, in pixels. Appends to the filters.
    pub fn blur(self, radius: f32) -> Self {
        self.filter(Filter::Blur(radius))
    }

    /// Redraws the layer through a WGSL function, after its filters. It is written as for
    /// [`shader`](crate::shader), with at most 200 `uniforms`, and can read the layer with
    ///
    /// ```wgsl
    /// fn sample(p: vec2<f32>) -> vec4<f32>
    /// ```
    ///
    /// which takes a position like the one passed to `pixel` and returns premultiplied color,
    /// interpolated between device pixels and transparent outside the layer. So
    /// `return sample(p);` changes nothing, and `return sample(p + d);` displaces the layer.
    ///
    /// `pixel` runs for the box and for what the child and its filters paint around it, where `p`
    /// is negative or larger than `size`. Pad the child if the shader needs more room than that.
    /// The child shows unchanged if the shader doesn't compile, which is logged.
    pub fn shader(
        mut self,
        source: impl Into<SharedString>,
        uniforms: impl IntoIterator<Item = [f32; 4]>,
    ) -> Self {
        self.shader = Some((source.into(), checked_uniforms(uniforms)));
        self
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
    ///
    /// Unlike GPUI's `overflow_hidden`, this cuts effects inside the child after they are drawn,
    /// as CSS does: blurred and transformed content reaches the edge whole. The child must not
    /// have `overflow_hidden` itself then. It only cuts what is painted, so content outside the
    /// box still takes the pointer.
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

    /// Mixes the layer's colors with what is behind it.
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
            && self.shader.is_none()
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
            shader: self.shader.as_ref().map(|(source, uniforms)| {
                ShaderParams::new(source.clone(), uniforms.clone(), bounds, scale)
            }),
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
        let outside = DISPLACED.replace(displaced() || !self.transform.is_identity());
        self.child.prepaint(window, cx);
        DISPLACED.set(outside);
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
            // At opacity 0 it is cut away and painted all the same, for its listeners.
            let nothing = (self.opacity == 0.).then(|| gpui::ContentMask {
                bounds: Bounds::default(),
            });
            window.with_content_mask(nothing, |window| self.child.paint(window, cx));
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
