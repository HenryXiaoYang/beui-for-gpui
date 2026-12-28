// Derived from gpui_renderer_d3d11 0.3.0 (src/directx_renderer.rs), Copyright Zed Industries, Inc.,
// licensed under Apache-2.0. Changed to write primitives straight into their buffers.

//! The shaders, buffers and states that draw a scene's primitives and the effects.

use anyhow::{Context as _, Result};
use gpui::{
    MonochromeSprite, PathCurve, PathPaint, PathTile, PolychromeSprite, Quad, Shadow, Underline,
};
use std::marker::PhantomData;
use windows::Win32::Graphics::{
    Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP, D3D_SRV_DIMENSION_BUFFER},
    Direct3D11::*,
    DirectWrite::{
        DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteFactory, IDWriteRenderingParams1,
    },
    Dxgi::Common::DXGI_FORMAT_R32_UINT,
};
use windows::core::Interface as _;

const MAX_INSTANCE_BUFFER_SIZE: usize = 256 * 1024 * 1024;

/// The vertex and pixel shader of a primitive, from the build script.
macro_rules! shaders {
    ($name:literal) => {
        [
            include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".vs")) as &[u8],
            include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".ps")) as &[u8],
        ]
    };
}

pub(super) struct Pipelines {
    pub quads: Pipeline<Quad>,
    pub opaque_quads: Shaders,
    pub shadows: Pipeline<Shadow>,
    pub path_tiles: Pipeline<PathTile>,
    pub path_curves: Instances<PathCurve>,
    pub path_paints: Instances<PathPaint>,
    pub underlines: Pipeline<Underline>,
    pub monochrome_sprites: Pipeline<MonochromeSprite>,
    pub polychrome_sprites: Pipeline<PolychromeSprite>,
    pub blending: Blending,
    pub depth_test: ID3D11DepthStencilState,
    pub depth_write: ID3D11DepthStencilState,
    pub no_depth: ID3D11DepthStencilState,
    pub rasterizer: ID3D11RasterizerState,
    pub scissor_rasterizer: ID3D11RasterizerState,
    pub sampler: Option<ID3D11SamplerState>,
    pub globals: ID3D11Buffer,
    pub batch: ID3D11Buffer,
    pub text: TextParams,
    /// For the slots of the effect shaders.
    pub effect_uniforms: [ID3D11Buffer; 3],
}

pub(super) struct Blending {
    /// For primitives, whose colors are straight.
    pub straight: ID3D11BlendState,
    pub premultiplied: ID3D11BlendState,
    pub off: ID3D11BlendState,
}

/// What each buffer of [`Pipelines::effect_uniforms`] can hold: 200 vectors for a custom shader's
/// values, and more than enough for the others.
const EFFECT_UNIFORMS: [usize; 3] = [256, 512, 200 * 16];

impl Pipelines {
    pub fn new(device: &ID3D11Device) -> Result<Self> {
        let [globals, batch] = [size_of::<Globals>(), size_of::<Batch>()]
            .map(|size| dynamic_buffer(device, size, D3D11_BIND_CONSTANT_BUFFER, 0));
        let [a, b, c] =
            EFFECT_UNIFORMS.map(|size| dynamic_buffer(device, size, D3D11_BIND_CONSTANT_BUFFER, 0));
        Ok(Self {
            quads: Pipeline::new(device, shaders!("quad"), 64)?,
            opaque_quads: Shaders::new(device, shaders!("opaque_quad"))?,
            shadows: Pipeline::new(device, shaders!("shadow"), 4)?,
            path_tiles: Pipeline::new(device, shaders!("path_tile"), 64)?,
            path_curves: Instances::new(device, 256)?,
            path_paints: Instances::new(device, 64)?,
            underlines: Pipeline::new(device, shaders!("underline"), 4)?,
            monochrome_sprites: Pipeline::new(device, shaders!("monochrome_sprite"), 512)?,
            polychrome_sprites: Pipeline::new(device, shaders!("polychrome_sprite"), 16)?,
            blending: Blending {
                straight: blend_state(device, Some(D3D11_BLEND_SRC_ALPHA))?,
                premultiplied: blend_state(device, Some(D3D11_BLEND_ONE))?,
                off: blend_state(device, None)?,
            },
            depth_test: depth_state(device, true, D3D11_DEPTH_WRITE_MASK_ZERO)?,
            depth_write: depth_state(device, true, D3D11_DEPTH_WRITE_MASK_ALL)?,
            no_depth: depth_state(device, false, D3D11_DEPTH_WRITE_MASK_ZERO)?,
            rasterizer: rasterizer_state(device, false)?,
            scissor_rasterizer: rasterizer_state(device, true)?,
            sampler: Some(linear_sampler(device)?),
            globals: globals?,
            batch: batch?,
            text: TextParams::of_system()?,
            effect_uniforms: [a?, b?, c?],
        })
    }
}

/// Declared as `GlobalParams` in GPUI's shaders.
#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct Globals {
    pub gamma_ratios: [f32; 4],
    pub viewport_size: [f32; 2],
    pub grayscale_enhanced_contrast: f32,
    pub subpixel_enhanced_contrast: f32,
    pub is_bgr: u32,
    pub depth_scale: f32,
    pub _pad: [u32; 2],
}

/// Declared as `BatchParams` in GPUI's shaders.
#[derive(Clone, Copy)]
#[repr(C)]
struct Batch {
    start: u32,
    _pad: [u32; 3],
}

/// How the system wants letters to be drawn.
pub(super) struct TextParams {
    pub gamma_ratios: [f32; 4],
    pub contrast: f32,
}

impl TextParams {
    fn of_system() -> Result<Self> {
        // SAFETY: Makes a factory and reads its parameters.
        unsafe {
            let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let params: IDWriteRenderingParams1 = factory.CreateRenderingParams()?.cast()?;
            Ok(Self {
                gamma_ratios: gpui::get_gamma_correction_ratios(params.GetGamma()),
                contrast: params.GetGrayscaleEnhancedContrast(),
            })
        }
    }
}

pub(super) struct Shaders {
    vertex: ID3D11VertexShader,
    pixel: ID3D11PixelShader,
}

impl Shaders {
    fn new(device: &ID3D11Device, [vertex, pixel]: [&[u8]; 2]) -> Result<Self> {
        Ok(Self {
            vertex: vertex_shader(device, vertex)?,
            pixel: pixel_shader(device, pixel)?,
        })
    }

    fn set(&self, context: &ID3D11DeviceContext) {
        // SAFETY: Sets live shaders of the context's device.
        unsafe {
            context.VSSetShader(&self.vertex, None);
            context.PSSetShader(&self.pixel, None);
        }
    }
}

/// Values of a scene that shaders read by index.
pub(super) struct Instances<T> {
    buffer: ID3D11Buffer,
    pub view: Option<ID3D11ShaderResourceView>,
    capacity: usize,
    of: PhantomData<T>,
}

impl<T> Instances<T> {
    fn new(device: &ID3D11Device, capacity: usize) -> Result<Self> {
        let size = size_of::<T>();
        let buffer = dynamic_buffer(
            device,
            size * capacity,
            D3D11_BIND_SHADER_RESOURCE,
            size as u32,
        )?;
        let mut view = None;
        // SAFETY: The view is of the whole buffer.
        unsafe { device.CreateShaderResourceView(&buffer, None, Some(&mut view)) }?;
        Ok(Self {
            buffer,
            view,
            capacity,
            of: PhantomData,
        })
    }

    pub fn write(
        &mut self,
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        values: impl ExactSizeIterator<Item = T>,
    ) -> Result<()> {
        let count = values.len();
        if count == 0 {
            return Ok(());
        }
        if count > self.capacity {
            let most = MAX_INSTANCE_BUFFER_SIZE / size_of::<T>();
            anyhow::ensure!(count <= most, "{count} primitives, at most {most} fit");
            *self = Self::new(device, count.next_power_of_two().min(most))?;
        }
        // SAFETY: The mapped memory has room for `capacity` values, and `zip` stops after `count`.
        unsafe {
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(
                &self.buffer,
                0,
                D3D11_MAP_WRITE_DISCARD,
                0,
                Some(&mut mapped),
            )?;
            let start = mapped.pData.cast::<T>();
            for (index, value) in (0..count).zip(values) {
                start.add(index).write(value);
            }
            context.Unmap(&self.buffer, 0);
        }
        Ok(())
    }
}

pub(super) struct Pipeline<T> {
    shaders: Shaders,
    pub instances: Instances<T>,
}

impl<T> Pipeline<T> {
    fn new(device: &ID3D11Device, shaders: [&[u8]; 2], capacity: usize) -> Result<Self> {
        Ok(Self {
            shaders: Shaders::new(device, shaders)?,
            instances: Instances::new(device, capacity)?,
        })
    }

    /// Draws `count` instances from `start` on.
    pub fn draw(
        &self,
        context: &ID3D11DeviceContext,
        batch: &ID3D11Buffer,
        start: usize,
        count: usize,
    ) -> Result<()> {
        self.draw_with(&self.shaders, context, batch, start, count)
    }

    pub fn draw_with(
        &self,
        shaders: &Shaders,
        context: &ID3D11DeviceContext,
        batch: &ID3D11Buffer,
        start: usize,
        count: usize,
    ) -> Result<()> {
        let params = Batch {
            start: start as u32,
            _pad: [0; 3],
        };
        write_buffer(context, batch, bytes_of(&params))?;
        shaders.set(context);
        let instances = std::slice::from_ref(&self.instances.view);
        // SAFETY: GPUI's shaders read their instances from slot 1.
        unsafe {
            context.VSSetShaderResources(1, Some(instances));
            context.PSSetShaderResources(1, Some(instances));
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            context.DrawInstanced(4, count as u32, 0, 0);
        }
        Ok(())
    }
}

/// The bytes of a struct for a shader, which has no padding of Rust's own.
pub(super) fn bytes_of<T: Copy>(value: &T) -> &[u8] {
    // SAFETY: The structs passed here consist of numbers and name their padding.
    unsafe { std::slice::from_raw_parts((&raw const *value).cast(), size_of::<T>()) }
}

/// Replaces what the buffer holds. What was drawn before keeps what it saw.
pub(super) fn write_buffer(
    context: &ID3D11DeviceContext,
    buffer: &ID3D11Buffer,
    bytes: &[u8],
) -> Result<()> {
    let mut description = D3D11_BUFFER_DESC::default();
    // SAFETY: The mapped memory is as large as the buffer, which is checked to hold the bytes.
    unsafe {
        buffer.GetDesc(&mut description);
        anyhow::ensure!(
            bytes.len() <= description.ByteWidth as usize,
            "{} bytes in a buffer of {}",
            bytes.len(),
            description.ByteWidth
        );
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        context.Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut mapped))?;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), mapped.pData.cast(), bytes.len());
        context.Unmap(buffer, 0);
    }
    Ok(())
}

/// A buffer that is written every frame. With a `stride` shaders read it as an array.
fn dynamic_buffer(
    device: &ID3D11Device,
    size: usize,
    bind: D3D11_BIND_FLAG,
    stride: u32,
) -> Result<ID3D11Buffer> {
    let structured = match stride {
        0 => 0,
        _ => D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0,
    };
    let description = D3D11_BUFFER_DESC {
        ByteWidth: u32::try_from(size)?,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: bind.0 as u32,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: structured as u32,
        StructureByteStride: stride,
    };
    let mut buffer = None;
    // SAFETY: The description is complete.
    unsafe { device.CreateBuffer(&description, None, Some(&mut buffer)) }?;
    buffer.context("allocating a buffer")
}

pub(super) fn vertex_shader(device: &ID3D11Device, code: &[u8]) -> Result<ID3D11VertexShader> {
    let mut shader = None;
    // SAFETY: Direct3D checks the code.
    unsafe { device.CreateVertexShader(code, None, Some(&mut shader)) }?;
    shader.context("creating a vertex shader")
}

/// `u32`s that a shader reads by index and that never change.
pub(super) fn table(device: &ID3D11Device, numbers: &[u8]) -> Result<ID3D11ShaderResourceView> {
    let description = D3D11_BUFFER_DESC {
        ByteWidth: u32::try_from(numbers.len())?,
        Usage: D3D11_USAGE_IMMUTABLE,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        ..Default::default()
    };
    let content = D3D11_SUBRESOURCE_DATA {
        pSysMem: numbers.as_ptr().cast(),
        ..Default::default()
    };
    let shape = D3D11_SHADER_RESOURCE_VIEW_DESC {
        Format: DXGI_FORMAT_R32_UINT,
        ViewDimension: D3D_SRV_DIMENSION_BUFFER,
        Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
            Buffer: D3D11_BUFFER_SRV {
                Anonymous1: D3D11_BUFFER_SRV_0 { FirstElement: 0 },
                Anonymous2: D3D11_BUFFER_SRV_1 {
                    NumElements: u32::try_from(numbers.len() / size_of::<u32>())?,
                },
            },
        },
    };
    let (mut buffer, mut view) = (None, None);
    // SAFETY: The buffer is as large as the numbers it is filled with, and the view is of all of it.
    unsafe {
        device.CreateBuffer(&description, Some(&content), Some(&mut buffer))?;
        let buffer = buffer.context("allocating a table")?;
        device.CreateShaderResourceView(&buffer, Some(&shape), Some(&mut view))?;
    }
    view.context("creating the view of a table")
}

pub(super) fn pixel_shader(device: &ID3D11Device, code: &[u8]) -> Result<ID3D11PixelShader> {
    let mut shader = None;
    // SAFETY: Direct3D checks the code.
    unsafe { device.CreatePixelShader(code, None, Some(&mut shader)) }?;
    shader.context("creating a pixel shader")
}

fn blend_state(device: &ID3D11Device, source: Option<D3D11_BLEND>) -> Result<ID3D11BlendState> {
    let mut description = D3D11_BLEND_DESC::default();
    description.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
        BlendEnable: source.is_some().into(),
        SrcBlend: source.unwrap_or(D3D11_BLEND_ONE),
        DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
        BlendOp: D3D11_BLEND_OP_ADD,
        SrcBlendAlpha: D3D11_BLEND_ONE,
        DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
        BlendOpAlpha: D3D11_BLEND_OP_ADD,
        RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
    };
    let mut state = None;
    // SAFETY: The description is complete.
    unsafe { device.CreateBlendState(&description, Some(&mut state)) }?;
    state.context("creating a blend state")
}

fn depth_state(
    device: &ID3D11Device,
    enabled: bool,
    write: D3D11_DEPTH_WRITE_MASK,
) -> Result<ID3D11DepthStencilState> {
    let description = D3D11_DEPTH_STENCIL_DESC {
        DepthEnable: enabled.into(),
        DepthWriteMask: write,
        DepthFunc: D3D11_COMPARISON_GREATER,
        ..Default::default()
    };
    let mut state = None;
    // SAFETY: The description is complete, as stencils are off.
    unsafe { device.CreateDepthStencilState(&description, Some(&mut state)) }?;
    state.context("creating a depth state")
}

fn rasterizer_state(device: &ID3D11Device, scissor: bool) -> Result<ID3D11RasterizerState> {
    let description = D3D11_RASTERIZER_DESC {
        FillMode: D3D11_FILL_SOLID,
        CullMode: D3D11_CULL_NONE,
        DepthClipEnable: true.into(),
        ScissorEnable: scissor.into(),
        ..Default::default()
    };
    let mut state = None;
    // SAFETY: The description is complete.
    unsafe { device.CreateRasterizerState(&description, Some(&mut state)) }?;
    state.context("creating a rasterizer state")
}

fn linear_sampler(device: &ID3D11Device) -> Result<ID3D11SamplerState> {
    let description = D3D11_SAMPLER_DESC {
        Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
        AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
        AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
        AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
        MaxAnisotropy: 1,
        ComparisonFunc: D3D11_COMPARISON_ALWAYS,
        MaxLOD: D3D11_FLOAT32_MAX,
        ..Default::default()
    };
    let mut state = None;
    // SAFETY: The description is complete.
    unsafe { device.CreateSamplerState(&description, Some(&mut state)) }?;
    state.context("creating a sampler")
}
