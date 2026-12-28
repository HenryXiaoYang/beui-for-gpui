//! Splits GPUI's flat scene into layers at the markers.

use crate::{
    effect::{Filter, LayerParams},
    marker::{self, Marker},
    shader::ShaderParams,
    snapshot::Picture,
};
use gpui::{
    Bounds, ContentMask, Primitive, PrimitiveBatch, ScaledPixels, Scene, TransformationMatrix,
    point,
};
use std::{collections::HashSet, rc::Rc};

/// `left, top, right, bottom` in device pixels.
pub(crate) type Extent = [f32; 4];

pub(crate) enum Item {
    Primitives {
        scene: Box<Scene>,
        extent: Extent,
    },
    Layer(Layer),
    Shader {
        params: Rc<ShaderParams>,
        clip: Extent,
    },
    Picture {
        picture: Rc<Picture>,
        clip: Extent,
    },
}

pub(crate) struct Layer {
    pub params: Rc<LayerParams>,
    pub clip: Extent,
    pub items: Vec<Item>,
    pub mask: Option<Vec<Item>>,
}

/// A layer between its markers.
struct Open {
    /// `None` for the root and for a mask.
    params: Option<Rc<LayerParams>>,
    clip: Extent,
    items: Vec<Item>,
    mask: Option<Vec<Item>>,
}

/// The layers whose end has not been reached, outermost first.
///
/// This is not a stack. GPUI gives primitives that don't touch the same draw orders, so layers
/// side by side are interleaved: both begin, then both have content, then both end. Areas tell
/// them apart. Whatever touches a layer's clip after its begin and before its end is inside it,
/// and nested layers have nested clips, so everything belongs to the last open layer it touches.
struct OpenLayers(Vec<Open>);

impl OpenLayers {
    fn new() -> Self {
        let mut this = Self(Vec::new());
        this.begin(None, [f32::MIN, f32::MIN, f32::MAX, f32::MAX]);
        this
    }

    fn begin(&mut self, params: Option<Rc<LayerParams>>, clip: Extent) {
        self.0.push(Open {
            params,
            clip,
            items: Vec::new(),
            mask: None,
        });
    }

    /// The index of the innermost open layer that `extent` touches; the root if nothing else.
    fn innermost(&self, extent: &Extent) -> usize {
        self.0
            .iter()
            .rposition(|open| !is_empty(&intersect(&open.clip, extent)))
            .unwrap_or(0)
    }

    fn push(&mut self, extent: Extent, add: impl FnOnce(&mut Scene)) {
        if is_empty(&extent) {
            return;
        }
        let index = self.innermost(&extent);
        let items = &mut self.0[index].items;
        if let Some(Item::Primitives { scene, extent: all }) = items.last_mut() {
            *all = union(all, &extent);
            add(scene);
        } else {
            let mut scene = Box::new(Scene::default());
            add(&mut scene);
            items.push(Item::Primitives { scene, extent });
        }
    }

    fn end(&mut self, clip: &Extent) {
        let index = self.innermost(clip);
        if index == 0 {
            log::error!("an effect layer ended that never began");
            return;
        }
        let open = self.0.remove(index);
        let parent = self.innermost(clip);
        let parent = &mut self.0[parent];
        match open.params {
            Some(params) => {
                let layer = Layer {
                    params,
                    clip: open.clip,
                    items: open.items,
                    mask: open.mask,
                };
                if layer.hides_a_backdrop() {
                    parent.items.extend(layer.apart());
                } else {
                    parent.items.push(Item::Layer(layer));
                }
            }
            None => parent.mask = Some(open.items),
        }
    }

    fn finish(mut self) -> Vec<Item> {
        while let Some(open) = self.0.get(1..).and_then(|open| open.last()) {
            log::error!("an effect layer never ended");
            let clip = open.clip;
            self.end(&clip);
        }
        self.0.swap_remove(0).items
    }
}

/// `None` when the scene has no markers and can be drawn as it is.
pub(crate) fn split(scene: &Scene) -> Option<Vec<Item>> {
    if !scene
        .polychrome_sprites
        .iter()
        .any(|sprite| marker::is_marker_texture(sprite.tile.texture_id))
    {
        return None;
    }
    let mut open = OpenLayers::new();
    let mut used = HashSet::new();

    for batch in scene.batches() {
        match batch {
            PrimitiveBatch::Shadows(range) => {
                for shadow in &scene.shadows[range] {
                    let extent = clipped(&shadow.bounds, &shadow.content_mask);
                    open.push(extent, |scene| scene.shadows.push(*shadow));
                }
            }
            PrimitiveBatch::Quads(range) => {
                for quad in &scene.quads[range] {
                    let extent = clipped(&quad.bounds, &quad.content_mask);
                    open.push(extent, |scene| scene.quads.push(*quad));
                }
            }
            PrimitiveBatch::Paths(range) => {
                for path in &scene.paths[range] {
                    let primitive = Primitive::Path(path.clone());
                    let extent = clipped(primitive.bounds(), primitive.content_mask());
                    open.push(extent, |scene| scene.paths.push(path.clone()));
                }
            }
            PrimitiveBatch::Underlines(range) => {
                for underline in &scene.underlines[range] {
                    let extent = clipped(&underline.bounds, &underline.content_mask);
                    open.push(extent, |scene| scene.underlines.push(*underline));
                }
            }
            PrimitiveBatch::MonochromeSprites { range, .. } => {
                for sprite in &scene.monochrome_sprites[range] {
                    let bounds = transformed(sprite.bounds, &sprite.transformation);
                    let extent = clipped(&bounds, &sprite.content_mask);
                    open.push(extent, |scene| scene.monochrome_sprites.push(*sprite));
                }
            }
            PrimitiveBatch::SubpixelSprites { range, .. } => {
                for sprite in &scene.subpixel_sprites[range] {
                    let bounds = transformed(sprite.bounds, &sprite.transformation);
                    let extent = clipped(&bounds, &sprite.content_mask);
                    open.push(extent, |scene| scene.subpixel_sprites.push(*sprite));
                }
            }
            PrimitiveBatch::Surfaces(range) => {
                for surface in &scene.surfaces[range] {
                    let extent = clipped(&surface.bounds, &surface.content_mask);
                    open.push(extent, |scene| scene.surfaces.push(surface.clone()));
                }
            }
            PrimitiveBatch::NativeViews(range) => {
                for view in &scene.native_views[range] {
                    let extent = clipped(&view.bounds, &view.content_mask);
                    open.push(extent, |scene| scene.native_views.push(*view));
                }
            }
            PrimitiveBatch::PolychromeSprites { range, .. } => {
                for sprite in &scene.polychrome_sprites[range] {
                    let clip = clipped(&sprite.bounds, &sprite.content_mask);
                    if !marker::is_marker_texture(sprite.tile.texture_id) {
                        open.push(clip, |scene| scene.polychrome_sprites.push(*sprite));
                        continue;
                    }
                    used.insert(sprite.tile.tile_id.0);
                    match marker::from_tile(&sprite.tile) {
                        Some(Marker::Layer(params)) => open.begin(Some(params), clip),
                        Some(Marker::Mask) => open.begin(None, clip),
                        Some(Marker::End) => open.end(&clip),
                        Some(Marker::Shader(params)) => {
                            let index = open.innermost(&clip);
                            open.0[index].items.push(Item::Shader { params, clip });
                        }
                        Some(Marker::Picture(picture)) => {
                            if let Some(picture) = picture.upgrade() {
                                let index = open.innermost(&clip);
                                open.0[index].items.push(Item::Picture { picture, clip });
                            }
                        }
                        None => log::error!("an effect marker lost its parameters"),
                    }
                }
            }
        }
    }
    marker::collect_garbage(&used);
    Some(open.finish())
}

fn clipped(bounds: &Bounds<ScaledPixels>, mask: &ContentMask<ScaledPixels>) -> Extent {
    intersect(&extent_of(bounds), &extent_of(&mask.bounds))
}

fn extent_of(bounds: &Bounds<ScaledPixels>) -> Extent {
    let [x, y, w, h] = [
        bounds.origin.x,
        bounds.origin.y,
        bounds.size.width,
        bounds.size.height,
    ]
    .map(ScaledPixels::as_f32);
    [x, y, x + w, y + h]
}

fn transformed(
    bounds: Bounds<ScaledPixels>,
    matrix: &TransformationMatrix,
) -> Bounds<ScaledPixels> {
    if *matrix == TransformationMatrix::unit() {
        return bounds;
    }
    let [left, top, right, bottom] = extent_of(&bounds);
    let [[a, b], [c, d]] = matrix.rotation_scale;
    let [tx, ty] = matrix.translation;
    let corners = [(left, top), (right, top), (left, bottom), (right, bottom)]
        .map(|(x, y)| (a * x + b * y + tx, c * x + d * y + ty));
    let extent = extent_of_points(&corners);
    Bounds::from_corners(
        point(extent[0].into(), extent[1].into()),
        point(extent[2].into(), extent[3].into()),
    )
}

fn extent_of_points(points: &[(f32, f32)]) -> Extent {
    points.iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[l, t, r, b], &(x, y)| [l.min(x), t.min(y), r.max(x), b.max(y)],
    )
}

pub(crate) fn is_empty(extent: &Extent) -> bool {
    extent[0] >= extent[2] || extent[1] >= extent[3]
}

pub(crate) fn intersect(a: &Extent, b: &Extent) -> Extent {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

pub(crate) fn union(a: &Extent, b: &Extent) -> Extent {
    match (is_empty(a), is_empty(b)) {
        (true, _) => *b,
        (_, true) => *a,
        _ => [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ],
    }
}

fn dilate(extent: &Extent, by: f32) -> Extent {
    [
        extent[0] - by,
        extent[1] - by,
        extent[2] + by,
        extent[3] + by,
    ]
}

/// Everything the items paint, in the space they are painted in.
pub(crate) fn extent(items: &[Item]) -> Extent {
    items.iter().fold([0.; 4], |all, item| {
        let extent = match item {
            Item::Primitives { extent, .. } => *extent,
            Item::Shader { params, clip } => {
                let [x, y, w, h] = params.bounds;
                intersect(&[x, y, x + w, y + h], clip)
            }
            Item::Picture { picture, clip } => {
                let [w, h] = picture.size;
                intersect(&[0., 0., w, h], clip)
            }
            Item::Layer(layer) => layer.shown_extent(),
        };
        union(&all, &extent)
    })
}

impl Layer {
    /// The element's box, or as much of it as shows: no texture is as high as a long list.
    fn shape_extent(&self) -> Extent {
        let [x, y, w, h] = self.params.shape;
        let shape = [x, y, x + w, y + h];
        let Some([right, down]) = self.params.transform.only_move() else {
            return shape;
        };
        let [l, t, r, b] = self.clip;
        intersect(&shape, &[l - right, t - down, r - right, b - down])
    }

    /// What the layer's texture has to hold: its content plus the reach of its filters.
    pub fn content_extent(&self) -> Extent {
        let mut content = extent(&self.items);
        if self.params.shader.is_some() {
            content = union(&content, &self.shape_extent());
        }
        if is_empty(&content) {
            return content;
        }
        let reach: f32 = self
            .params
            .filters
            .iter()
            .map(|filter| filter.reach())
            .sum();
        // One transparent pixel around the content antialiases its edges when it is transformed.
        dilate(&content, reach + 1.)
    }

    /// What the layer draws, before its transform: its content and the box of its backdrop.
    pub fn drawn_extent(&self) -> Extent {
        let content = self.content_extent();
        if self.params.backdrop.is_empty() {
            return content;
        }
        union(&content, &dilate(&self.shape_extent(), 1.))
    }

    /// The part of the parent the layer draws to.
    pub fn shown_extent(&self) -> Extent {
        intersect(
            &transform_extent(&self.params.transform, &self.drawn_extent()),
            &self.clip,
        )
    }

    pub fn is_invisible(&self) -> bool {
        self.params.opacity <= 0. || is_empty(&self.shown_extent())
    }

    /// Whether something in it shows what is behind it through a filter, and would only find what is
    /// in the layer although that does nothing but move. In CSS it sees the page.
    fn hides_a_backdrop(&self) -> bool {
        let params = &*self.params;
        let reads =
            |item: &Item| matches!(item, Item::Layer(layer) if !layer.params.backdrop.is_empty());
        self.items.iter().any(reads)
            && self.mask.is_none()
            && params.transform.only_move().is_some()
            && params.opacity == 1.
            && params.filters.is_empty()
            && params.shader.is_none()
            && !self.reads_parent()
            && !params.clip
    }

    /// Its items as layers of the parent, each moved by itself.
    fn apart(self) -> impl Iterator<Item = Item> {
        let Self {
            params,
            clip,
            items,
            ..
        } = self;
        items.into_iter().map(move |item| {
            let Item::Layer(mut inner) = item else {
                return Item::Layer(Self {
                    params: params.clone(),
                    clip,
                    items: vec![item],
                    mask: None,
                });
            };
            let shown = transform_extent(&params.transform, &inner.clip);
            inner.clip = intersect(&shown, &clip);
            inner.params = Rc::new(LayerParams {
                transform: params.transform.then(inner.params.transform),
                ..(*inner.params).clone()
            });
            Item::Layer(inner)
        })
    }

    /// Whether drawing the layer reads what is already in its parent.
    pub fn reads_parent(&self) -> bool {
        !self.params.backdrop.is_empty() || self.params.blend != Default::default()
    }
}

pub(crate) fn transform_extent(transform: &crate::Transform, extent: &Extent) -> Extent {
    if is_empty(extent) {
        return *extent;
    }
    let [l, t, r, b] = *extent;
    let corners = [(l, t), (r, t), (l, b), (r, b)].map(|(x, y)| transform.apply(x, y));
    let [Some(a), Some(b), Some(c), Some(d)] = corners else {
        // Partly behind the viewer: its projection is unbounded, and the clip bounds it.
        return [f32::MIN, f32::MIN, f32::MAX, f32::MAX];
    };
    extent_of_points(&[a, b, c, d])
}

impl Filter {
    fn reach(&self) -> f32 {
        match *self {
            Filter::Blur(sigma) => (sigma * 3.).ceil(),
            Filter::DropShadow { x, y, blur, .. } => (blur * 3.).ceil() + x.abs().max(y.abs()),
            _ => 0.,
        }
    }
}
