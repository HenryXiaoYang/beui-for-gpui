use crate::{marker, marker::Marker};
use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    SharedString, Style, StyleRefinement, Styled, Window, prelude::Refineable as _,
};
use std::{panic::Location, rc::Rc};

/// The most uniforms a shader can take.
pub(crate) const MAX_UNIFORMS: usize = 200;

/// A shader draw as the renderer sees it, in device pixels.
#[derive(Clone, Debug)]
pub(crate) struct ShaderParams {
    pub source: SharedString,
    pub uniforms: Vec<[f32; 4]>,
    pub bounds: [f32; 4],
    pub scale: f32,
}

impl ShaderParams {
    pub fn new(
        source: SharedString,
        uniforms: Vec<[f32; 4]>,
        bounds: Bounds<Pixels>,
        scale: f32,
    ) -> Self {
        let bounds = [
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        ]
        .map(|v| f32::from(v) * scale);
        Self {
            source,
            uniforms,
            bounds,
            scale,
        }
    }
}

pub(crate) fn checked_uniforms(uniforms: impl IntoIterator<Item = [f32; 4]>) -> Vec<[f32; 4]> {
    let uniforms: Vec<_> = uniforms.into_iter().collect();
    assert!(
        uniforms.len() <= MAX_UNIFORMS,
        "a shader takes at most {MAX_UNIFORMS} uniforms"
    );
    uniforms
}

/// An element filled by a WGSL function:
///
/// ```wgsl
/// fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32>
/// ```
///
/// `p` is the pixel's position in the element and `size` the element's size, both in CSS pixels.
/// It returns premultiplied color in sRGB. `uniforms[i]` holds the `i`th value passed to
/// [`uniforms`](ShaderElement::uniforms), and `px` the size of a device pixel in CSS pixels, for
/// antialiasing. Helper functions may be defined next to `pixel`.
///
/// Compiled shaders are cached by source, so keep the source constant and vary the uniforms.
pub fn shader(source: impl Into<SharedString>) -> ShaderElement {
    ShaderElement {
        source: source.into(),
        uniforms: Vec::new(),
        style: StyleRefinement::default(),
    }
}

/// An element filled by a shader, from [`shader`]. It has no size of its own: set one with
/// `Styled`.
pub struct ShaderElement {
    source: SharedString,
    uniforms: Vec<[f32; 4]>,
    style: StyleRefinement,
}

impl ShaderElement {
    /// At most 200 values.
    pub fn uniforms(mut self, uniforms: impl IntoIterator<Item = [f32; 4]>) -> Self {
        self.uniforms = checked_uniforms(uniforms);
        self
    }

    /// Paints the shader into `bounds`, for elements that lay themselves out.
    pub fn paint_at(self, bounds: Bounds<Pixels>, window: &mut Window) {
        if marker::effects_available() && !bounds.is_empty() {
            let scale = window.scale_factor();
            let params = ShaderParams::new(self.source, self.uniforms, bounds, scale);
            marker::paint(window, Marker::Shader(Rc::new(params)));
        }
    }
}

impl Styled for ShaderElement {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Element for ShaderElement {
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
        let mut style = Style::default();
        style.refine(&self.style);
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let this = ShaderElement {
            source: self.source.clone(),
            uniforms: std::mem::take(&mut self.uniforms),
            style: StyleRefinement::default(),
        };
        this.paint_at(bounds, window);
    }
}
