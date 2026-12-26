//! Lets a snapshot find the frame a window showed last.

use super::Texture;
use crate::{platform::metal_layer, snapshot::Picture};
use anyhow::{Context as _, Result};
use gpui::Window;
use objc2::{Message as _, rc::Retained, runtime::ProtocolObject};
use objc2_metal::{
    MTLBlitCommandEncoder as _, MTLCommandBuffer as _, MTLCommandEncoder as _, MTLCommandQueue,
    MTLDevice as _, MTLStorageMode, MTLTexture, MTLTextureDescriptor, MTLTextureUsage,
};
use objc2_quartz_core::CAMetalLayer;
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

/// The texture a renderer drew to last. GPUI's layers allow reading their drawables, and one keeps
/// its pixels while the window shows it.
pub(super) struct LastFrame {
    /// `None` for a headless renderer.
    layer: Option<Retained<CAMetalLayer>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    texture: RefCell<Option<Texture>>,
}

thread_local! {
    static FRAMES: RefCell<Vec<Weak<LastFrame>>> = const { RefCell::new(Vec::new()) };
    #[cfg(feature = "test-support")]
    static NEWEST: RefCell<Weak<LastFrame>> = const { RefCell::new(Weak::new()) };
}

impl LastFrame {
    pub fn new(
        layer: Option<Retained<CAMetalLayer>>,
        queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    ) -> Rc<Self> {
        let this = Rc::new(Self {
            layer,
            queue,
            texture: RefCell::default(),
        });
        FRAMES.with_borrow_mut(|frames| {
            frames.retain(|frame| frame.strong_count() > 0);
            frames.push(Rc::downgrade(&this));
        });
        this
    }

    pub fn set(self: &Rc<Self>, texture: &ProtocolObject<dyn MTLTexture>) {
        self.texture.replace(Some(texture.retain()));
        #[cfg(feature = "test-support")]
        NEWEST.set(Rc::downgrade(self));
    }

    fn copy(&self) -> Result<Picture> {
        let source = self.texture.borrow().clone();
        let source = source.context("the window has not drawn anything yet")?;
        let [width, height] = [source.width(), source.height()];
        let descriptor = MTLTextureDescriptor::new();
        // SAFETY: The size is that of an existing texture.
        unsafe {
            descriptor.setWidth(width);
            descriptor.setHeight(height);
        }
        descriptor.setPixelFormat(source.pixelFormat());
        descriptor.setUsage(MTLTextureUsage::ShaderRead);
        descriptor.setStorageMode(MTLStorageMode::Private);
        let texture = self
            .queue
            .device()
            .newTextureWithDescriptor(&descriptor)
            .context("allocating a snapshot")?;
        // On the renderer's own queue this runs after the frame it copies and before the next one.
        let commands = self
            .queue
            .commandBuffer()
            .context("creating a snapshot command buffer")?;
        let encoder = commands
            .blitCommandEncoder()
            .context("creating a snapshot encoder")?;
        // SAFETY: Both textures have the same size and format.
        unsafe { encoder.copyFromTexture_toTexture(&source, &texture) };
        encoder.endEncoding();
        commands.commit();
        Ok(Picture {
            size: [width as f32, height as f32],
            texture,
        })
    }
}

/// A copy of what `window` shows.
pub(crate) fn last_picture(window: &Window) -> Result<Picture> {
    objc2::rc::autoreleasepool(|_| find(window)?.copy())
}

fn find(window: &Window) -> Result<Rc<LastFrame>> {
    let layer = match metal_layer(window) {
        Ok(layer) => layer,
        // Tests lay windows out without drawing them, so the frame has to be drawn first.
        #[cfg(feature = "test-support")]
        Err(_) => {
            window.render_to_image()?;
            return NEWEST
                .with_borrow(Weak::upgrade)
                .context("the window's renderer does not draw effects");
        }
        #[cfg(not(feature = "test-support"))]
        Err(error) => return Err(error),
    };
    FRAMES.with_borrow(|frames| {
        frames
            .iter()
            .filter_map(Weak::upgrade)
            .find(|frame| frame.layer.as_ref() == Some(&layer))
            .context("the window's renderer does not draw effects")
    })
}
