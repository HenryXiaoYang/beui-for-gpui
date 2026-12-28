//! Lets the compositor draw with Metal.

use super::{super::Texture, Frame, MetalRenderer};
use crate::compositor::{Canvas, Compile, Draw};
use anyhow::{Context as _, Result};
use beui_shaders as shaders;
use dispatch2::DispatchData;
use gpui::Scene;
use objc2::{Message as _, rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBlendFactor, MTLBlitCommandEncoder as _, MTLClearColor, MTLCommandBuffer as _,
    MTLCommandEncoder as _, MTLDevice, MTLLibrary, MTLLoadAction, MTLOrigin, MTLPixelFormat,
    MTLPrimitiveType, MTLRenderCommandEncoder as _, MTLRenderPassDescriptor,
    MTLRenderPipelineDescriptor, MTLRenderPipelineState, MTLSamplerAddressMode,
    MTLSamplerDescriptor, MTLSamplerMinMagFilter, MTLSamplerState, MTLScissorRect, MTLSize,
    MTLStorageMode, MTLStoreAction, MTLTexture as _, MTLTextureDescriptor, MTLTextureUsage,
};
use std::{
    ptr::NonNull,
    sync::{Once, OnceLock},
    thread,
    time::Duration,
};

const PASSES_METALLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/passes.metallib"));

pub(crate) type Pipeline = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;

#[derive(Clone)]
pub(crate) struct Compiler {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    passes: Retained<ProtocolObject<dyn MTLLibrary>>,
}

impl Compiler {
    pub fn new(device: &ProtocolObject<dyn MTLDevice>) -> Result<Self> {
        let passes = device
            .newLibraryWithData_error(&DispatchData::from_static_bytes(PASSES_METALLIB))
            .context("loading the effect passes")?;
        Ok(Self {
            device: device.retain(),
            passes,
        })
    }

    fn pipeline(
        &self,
        library: &ProtocolObject<dyn MTLLibrary>,
        fragment: &str,
        blending: bool,
    ) -> Result<Pipeline> {
        let function = |name: &str| {
            library
                .newFunctionWithName(&NSString::from_str(name))
                .with_context(|| format!("locating shader function {name}"))
        };
        let descriptor = MTLRenderPipelineDescriptor::new();
        descriptor.setLabel(Some(&NSString::from_str(fragment)));
        descriptor.setVertexFunction(Some(&*function("quad_vertex")?));
        descriptor.setFragmentFunction(Some(&*function(fragment)?));
        // SAFETY: Index zero is within the pipeline's color attachment array.
        let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
        color.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        color.setBlendingEnabled(blending);
        color.setSourceRGBBlendFactor(MTLBlendFactor::One);
        color.setSourceAlphaBlendFactor(MTLBlendFactor::One);
        color.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
        color.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
        self.device
            .newRenderPipelineStateWithDescriptor_error(&descriptor)
            .map_err(|error| anyhow::anyhow!("creating the {fragment} pipeline: {error}"))
    }
}

impl Compile for Compiler {
    fn pass(&self, name: &'static str, blending: bool) -> Result<Pipeline> {
        objc2::rc::autoreleasepool(|_| self.pipeline(&self.passes, name, blending))
    }

    fn custom(&self, source: &str, reads_layer: bool) -> Result<Pipeline> {
        objc2::rc::autoreleasepool(|_| {
            let source = NSString::from_str(&shaders::custom(source, reads_layer)?);
            let library = self
                .device
                .newLibraryWithSource_options_error(&source, None)
                .map_err(|error| anyhow::anyhow!("{error}"))?;
            self.pipeline(&library, "custom_fragment", true)
        })
    }
}

static LATER: OnceLock<&'static [(&'static str, bool)]> = OnceLock::new();

/// Compiles these shaders in the background once a window is open, each with whether it reads a layer.
/// macOS remembers them, for later starts too, and the first frame with one has it in a millisecond
/// instead of up to two hundred. Only the first call counts.
pub fn prepare_shaders(shaders: &'static [(&'static str, bool)]) {
    LATER.set(shaders).ok();
}

/// Compiles what [`prepare_shaders`] was given, for the first window that opens.
pub(super) fn start_preparing(compiler: &Compiler) {
    static ONCE: Once = Once::new();
    let Some(shaders) = LATER.get() else { return };
    let compiler = compiler.clone();
    let prepare = move || {
        // What the window shows first comes first.
        thread::sleep(Duration::from_secs(1));
        for (source, reads_layer) in *shaders {
            if let Err(error) = compiler.custom(source, *reads_layer) {
                log::warn!("preparing a shader: {error:#}");
            }
        }
    };
    // Without the thread each is compiled when it is needed.
    ONCE.call_once(|| drop(thread::Builder::new().spawn(prepare)));
}

pub(super) fn linear_sampler(
    device: &ProtocolObject<dyn MTLDevice>,
) -> Result<Retained<ProtocolObject<dyn MTLSamplerState>>> {
    let descriptor = MTLSamplerDescriptor::new();
    descriptor.setMinFilter(MTLSamplerMinMagFilter::Linear);
    descriptor.setMagFilter(MTLSamplerMinMagFilter::Linear);
    descriptor.setSAddressMode(MTLSamplerAddressMode::ClampToEdge);
    descriptor.setTAddressMode(MTLSamplerAddressMode::ClampToEdge);
    device
        .newSamplerStateWithDescriptor(&descriptor)
        .context("creating the effect sampler")
}

pub(crate) fn texture_size(texture: &Texture) -> [usize; 2] {
    [texture.width(), texture.height()]
}

impl Canvas for MetalRenderer {
    fn allocate(&mut self, [width, height]: [usize; 2]) -> Result<Texture> {
        let descriptor = MTLTextureDescriptor::new();
        // SAFETY: Both sides are between 1 and the smallest supported maximum.
        unsafe {
            descriptor.setWidth(width);
            descriptor.setHeight(height);
        }
        descriptor.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        descriptor.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        descriptor.setStorageMode(MTLStorageMode::Private);
        self.device
            .newTextureWithDescriptor(&descriptor)
            .context("allocating a layer texture")
    }

    fn clear(&mut self, texture: &Texture, alpha: f32) -> Result<()> {
        color_pass(self.frame()?, texture, Some(alpha))?.endEncoding();
        Ok(())
    }

    fn copy(
        &mut self,
        from: &Texture,
        [x, y]: [usize; 2],
        [width, height]: [usize; 2],
        to: &Texture,
    ) -> Result<()> {
        let encoder = self
            .frame()?
            .command_buffer
            .blitCommandEncoder()
            .context("creating a backdrop copy encoder")?;
        let depth = 1;
        // SAFETY: The compositor asks for a box that lies in both textures.
        unsafe {
            encoder.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                from,
                0,
                0,
                MTLOrigin { x, y, z: 0 },
                MTLSize { width, height, depth },
                to,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
            );
        }
        encoder.endEncoding();
        Ok(())
    }

    fn draw_scene(
        &mut self,
        scene: &Scene,
        texture: &Texture,
        origin: [f32; 2],
        clear: Option<f32>,
    ) -> Result<()> {
        let alpha = clear.map(f64::from);
        let mut frame = self.frame.take().context("drawing outside of a frame")?;
        let result = MetalRenderer::draw_scene(self, &mut frame, scene, texture, origin, alpha);
        self.frame = Some(frame);
        result
    }

    fn draw_quad(&mut self, target: &Texture, draw: Draw) -> Result<()> {
        let [left, top, right, bottom] = draw.scissor;
        let encoder = color_pass(self.frame()?, target, draw.clear.then_some(0.))?;
        encoder.setRenderPipelineState(draw.pipeline);
        encoder.setScissorRect(MTLScissorRect {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        });
        // SAFETY: The buffers are copied, hold the structs the shaders declare for their slots and
        // stay below Metal's 4 KB limit. Texture and sampler slots match `shaders`.
        unsafe {
            for (slot, bytes) in draw.uniforms.into_iter().enumerate() {
                if bytes.is_empty() {
                    continue;
                }
                let pointer = NonNull::from(bytes).cast();
                encoder.setFragmentBytes_length_atIndex(pointer, bytes.len(), slot);
                if slot == shaders::QUAD_BUFFER {
                    encoder.setVertexBytes_length_atIndex(pointer, bytes.len(), slot);
                }
            }
            for (index, texture) in draw.textures.into_iter().enumerate() {
                let slot = shaders::SOURCE_TEXTURE + index;
                encoder.setFragmentTexture_atIndex(texture.map(|texture| &**texture), slot);
            }
            encoder.setFragmentSamplerState_atIndex(
                Some(&self.effect_sampler),
                shaders::LINEAR_SAMPLER,
            );
            encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
        }
        encoder.endEncoding();
        Ok(())
    }
}

fn color_pass(
    frame: &Frame,
    texture: &Texture,
    clear_alpha: Option<f32>,
) -> Result<Retained<ProtocolObject<dyn objc2_metal::MTLRenderCommandEncoder>>> {
    let descriptor = MTLRenderPassDescriptor::new();
    // SAFETY: Index zero is within the render pass's color attachment array.
    let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
    color.setTexture(Some(texture));
    color.setStoreAction(MTLStoreAction::Store);
    match clear_alpha {
        Some(alpha) => {
            color.setLoadAction(MTLLoadAction::Clear);
            color.setClearColor(MTLClearColor {
                red: 0.,
                green: 0.,
                blue: 0.,
                alpha: alpha.into(),
            });
        }
        None => color.setLoadAction(MTLLoadAction::Load),
    }
    frame
        .command_buffer
        .renderCommandEncoderWithDescriptor(&descriptor)
        .context("creating an effect pass encoder")
}
