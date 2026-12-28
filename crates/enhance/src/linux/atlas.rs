//! GPUI's atlas, which doesn't know of markers.

use gpui::{AtlasKey, AtlasTextureId, AtlasTile, DevicePixels, PlatformAtlas, Size};
use gpui_renderer_wgpu::WgpuAtlas;
use std::{borrow::Cow, ops::Deref};

pub(super) struct Atlas(pub WgpuAtlas);

impl Deref for Atlas {
    type Target = WgpuAtlas;

    fn deref(&self) -> &WgpuAtlas {
        &self.0
    }
}

impl PlatformAtlas for Atlas {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> anyhow::Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> anyhow::Result<Option<AtlasTile>> {
        if let AtlasKey::Image(image) = &key
            && let Some(tile) = crate::marker::tile_for_image(image.image_id)
        {
            return Ok(Some(tile));
        }
        self.0.get_or_insert_with(key, build)
    }

    fn remove(&self, key: &AtlasKey) {
        self.0.remove(key);
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&AtlasKey) -> bool) {
        self.0.remove_where(predicate);
    }

    fn texture_bytes(&self, texture_id: AtlasTextureId) -> usize {
        self.0.texture_bytes(texture_id)
    }

    fn take_glyphs_invalidated(&self) -> bool {
        self.0.take_glyphs_invalidated()
    }
}
