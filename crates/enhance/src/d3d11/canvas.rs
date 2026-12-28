//! Lets the compositor draw with Direct3D.

use super::{
    device::Texture,
    pipelines::{pixel_shader, table, vertex_shader, write_buffer},
    renderer::Renderer,
};
use crate::compositor::{Canvas, Compile, Draw};
use anyhow::{Context as _, Result};
use beui_shaders as shaders;
use gpui::Scene;
use std::sync::OnceLock;
use windows::Win32::{
    Foundation::RECT,
    Graphics::{Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP, Direct3D11::*},
};

macro_rules! pass {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!(env!("OUT_DIR"), "/effect_", $name, ".ps")) as &[u8],
        )
    };
}

const PASSES: [(&str, &[u8]); 5] = [
    pass!("composite"),
    pass!("blur"),
    pass!("resample"),
    pass!("color_matrix"),
    pass!("drop_shadow"),
];
const VERTEX: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/effect.vs"));

/// A shader that was compiled together with the app, for [`add_compiled_shaders`].
#[derive(Debug)]
pub struct CompiledShader {
    /// From `beui_shaders::key`.
    pub key: u64,
    /// From `beui_shaders::compile_custom`, like `table`.
    pub code: &'static [u8],
    /// The numbers of the shader's large constant, or nothing.
    pub table: &'static [u8],
}

static COMPILED: OnceLock<&'static [CompiledShader]> = OnceLock::new();

/// Saves compiling these shaders when they are first drawn, which takes up to a second on Windows and
/// happens in the middle of a frame. Only the first call counts.
pub fn add_compiled_shaders(shaders: &'static [CompiledShader]) {
    COMPILED.set(shaders).ok();
}

pub(crate) struct Pipeline {
    vertex: ID3D11VertexShader,
    pixel: ID3D11PixelShader,
    blending: bool,
    table: Option<ID3D11ShaderResourceView>,
}

#[derive(Clone)]
pub(crate) struct Compiler {
    device: ID3D11Device,
    vertex: ID3D11VertexShader,
}

impl Compiler {
    pub fn new(device: &ID3D11Device) -> Result<Self> {
        Ok(Self {
            device: device.clone(),
            vertex: vertex_shader(device, VERTEX)?,
        })
    }

    fn pipeline(&self, code: &[u8], blending: bool) -> Result<Pipeline> {
        Ok(Pipeline {
            vertex: self.vertex.clone(),
            pixel: pixel_shader(&self.device, code)?,
            blending,
            table: None,
        })
    }
}

impl Compile for Compiler {
    fn pass(&self, name: &'static str, blending: bool) -> Result<Pipeline> {
        let pass = PASSES.iter().find(|(known, _)| *known == name);
        let (_, code) = pass.with_context(|| format!("there is no {name} pass"))?;
        self.pipeline(code, blending)
    }

    fn custom(&self, source: &str, reads_layer: bool) -> Result<Pipeline> {
        let key = shaders::key(source, reads_layer);
        let mut known = COMPILED.get().into_iter().copied().flatten();
        let compiled;
        let (code, numbers) = match known.find(|shader| shader.key == key) {
            Some(shader) => (shader.code, shader.table),
            None => {
                compiled = shaders::compile_custom(source, reads_layer)?;
                (&*compiled.code, &*compiled.table)
            }
        };
        let table = (!numbers.is_empty()).then(|| table(&self.device, numbers));
        Ok(Pipeline {
            table: table.transpose()?,
            ..self.pipeline(code, true)?
        })
    }
}

pub(crate) fn texture_size(texture: &Texture) -> [usize; 2] {
    texture.size
}

impl Canvas for Renderer {
    fn allocate(&mut self, size: [usize; 2]) -> Result<Texture> {
        self.gpu.texture(size)
    }

    fn clear(&mut self, texture: &Texture, alpha: f32) -> Result<()> {
        // SAFETY: Clears a live texture of the context's device.
        unsafe {
            let context = &self.gpu.context;
            context.ClearRenderTargetView(&texture.target, &[0., 0., 0., alpha]);
        }
        Ok(())
    }

    fn copy(
        &mut self,
        from: &Texture,
        [x, y]: [usize; 2],
        [width, height]: [usize; 2],
        to: &Texture,
    ) -> Result<()> {
        let area = D3D11_BOX {
            left: x as u32,
            top: y as u32,
            front: 0,
            right: (x + width) as u32,
            bottom: (y + height) as u32,
            back: 1,
        };
        // SAFETY: The compositor asks for a box that lies in both textures.
        unsafe {
            self.gpu.context.CopySubresourceRegion(
                &to.texture,
                0,
                0,
                0,
                0,
                &from.texture,
                0,
                Some(&area),
            );
        }
        Ok(())
    }

    fn draw_scene(
        &mut self,
        scene: &Scene,
        texture: &Texture,
        origin: [f32; 2],
        clear: Option<f32>,
    ) -> Result<()> {
        Renderer::draw_scene(self, scene, texture, origin, clear)
    }

    fn draw_quad(&mut self, target: &Texture, draw: Draw) -> Result<()> {
        // A snapshot from before the graphics device was lost can't be shown anymore.
        // SAFETY: Only asks a live texture whose it is.
        let foreign = |texture: &&Texture| match unsafe { texture.texture.GetDevice() } {
            Ok(device) => device != self.gpu.device,
            Err(_) => true,
        };
        if draw.textures.iter().flatten().any(foreign) {
            return Ok(());
        }
        let context = &self.gpu.context;
        let pipelines = self.gpu.pipelines.borrow();
        for (buffer, bytes) in pipelines.effect_uniforms.iter().zip(draw.uniforms) {
            if !bytes.is_empty() {
                write_buffer(context, buffer, bytes)?;
            }
        }
        let buffers = pipelines.effect_uniforms.clone().map(Some);
        let textures = draw
            .textures
            .map(|texture| texture.map(|texture| texture.shown.clone()));
        let blending = if draw.pipeline.blending {
            &pipelines.blending.premultiplied
        } else {
            &pipelines.blending.off
        };
        let [left, top, right, bottom] = draw.scissor.map(|edge| edge as i32);
        let scissor = RECT {
            left,
            top,
            right,
            bottom,
        };
        let viewport = D3D11_VIEWPORT {
            TopLeftX: 0.,
            TopLeftY: 0.,
            Width: target.size[0] as f32,
            Height: target.size[1] as f32,
            MinDepth: 0.,
            MaxDepth: 1.,
        };
        // SAFETY: Sets live objects of the context's device to the slots in `shaders`.
        unsafe {
            if draw.clear {
                context.ClearRenderTargetView(&target.target, &[0.; 4]);
            }
            context.OMSetRenderTargets(Some(&[Some(target.target.clone())]), None);
            context.OMSetBlendState(blending, None, u32::MAX);
            context.OMSetDepthStencilState(&pipelines.no_depth, 0);
            context.RSSetState(&pipelines.scissor_rasterizer);
            context.RSSetViewports(Some(&[viewport]));
            context.RSSetScissorRects(Some(&[scissor]));
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            context.VSSetShader(&draw.pipeline.vertex, None);
            context.PSSetShader(&draw.pipeline.pixel, None);
            let first = shaders::QUAD_BUFFER as u32;
            context.VSSetConstantBuffers(first, Some(&buffers));
            context.PSSetConstantBuffers(first, Some(&buffers));
            let sampler = std::slice::from_ref(&pipelines.sampler);
            context.PSSetSamplers(shaders::LINEAR_SAMPLER as u32, Some(sampler));
            let first = shaders::SOURCE_TEXTURE as u32;
            context.PSSetShaderResources(first, Some(&textures));
            if draw.pipeline.table.is_some() {
                let table = std::slice::from_ref(&draw.pipeline.table);
                context.PSSetShaderResources(shaders::TABLE_BUFFER as u32, Some(table));
            }
            context.Draw(4, 0);
            // A texture can't be drawn to while a shader could read it.
            context.PSSetShaderResources(first, Some(&[None, None, None]));
        }
        Ok(())
    }
}
