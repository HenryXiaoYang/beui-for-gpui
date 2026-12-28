//! Lets the compositor draw with wgpu.

use super::{
    device::{Device, FORMAT, Texture, extent},
    pipelines::{Shader, bind, buffer, layout, linear_sampler, pipeline, sampler, texture},
    renderer::Renderer,
};
use crate::compositor::{Canvas, Compile, Draw};
use anyhow::Result;
use beui_shaders as shaders;
use gpui::Scene;
use gpui_renderer_wgpu::wgpu::{self, util::DeviceExt as _};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Pipeline {
    pub(super) pipeline: wgpu::RenderPipeline,
    kind: Arc<Kind>,
    table: Option<wgpu::Buffer>,
}

/// What the passes, or all custom shaders, have in common.
struct Kind {
    layout: wgpu::BindGroupLayout,
    /// How many buffers there are from slot 0 on. The sampler follows, and then the textures.
    buffers: usize,
    textures: usize,
}

impl Kind {
    fn new(device: &wgpu::Device, buffers: usize, textures: usize, has_table: bool) -> Arc<Self> {
        let stage = wgpu::ShaderStages::FRAGMENT;
        let mut entries: Vec<_> = (0..buffers).map(|slot| buffer(slot, true)).collect();
        entries.push(sampler(buffers, stage));
        entries.extend((1..=textures).map(|index| texture(buffers + index, stage)));
        if has_table {
            entries.push(buffer(shaders::TABLE_BUFFER, false));
        }
        Arc::new(Self {
            layout: layout(device, &entries),
            buffers,
            textures,
        })
    }
}

#[derive(Clone)]
pub(crate) struct Compiler {
    device: Arc<wgpu::Device>,
    passes: wgpu::ShaderModule,
    pass: Arc<Kind>,
    custom: Arc<Kind>,
    custom_with_table: Arc<Kind>,
    pub(super) sampler: wgpu::Sampler,
    /// Shown where a pass has no texture to read.
    pub(super) nothing: wgpu::TextureView,
}

impl Compiler {
    pub fn new(gpu: &Device) -> Result<Self> {
        let device = &gpu.device;
        let passes = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("effect passes"),
            source: wgpu::ShaderSource::Wgsl(shaders::passes()?.into()),
        });
        Ok(Self {
            device: device.clone(),
            passes,
            pass: Kind::new(device, 2, 3, false),
            custom: Kind::new(device, 3, 1, false),
            custom_with_table: Kind::new(device, 3, 1, true),
            sampler: linear_sampler(device),
            nothing: gpu.texture([1, 1])?.view,
        })
    }

    /// Copies a frame to a window's surface, which has a format of its own.
    pub fn to_surface(&self, format: wgpu::TextureFormat) -> Pipeline {
        self.pipeline(&self.passes, "resample", &self.pass, format, false)
    }

    fn pipeline(
        &self,
        module: &wgpu::ShaderModule,
        fragment: &str,
        kind: &Arc<Kind>,
        format: wgpu::TextureFormat,
        blending: bool,
    ) -> Pipeline {
        let shader = Shader {
            module,
            vertex: "quad_vertex",
            fragment,
            groups: &[Some(&kind.layout)],
        };
        let blend = blending.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        Pipeline {
            pipeline: pipeline(&self.device, shader, format, blend, None),
            kind: kind.clone(),
            table: None,
        }
    }
}

impl Compile for Compiler {
    fn pass(&self, name: &'static str, blending: bool) -> Result<Pipeline> {
        Ok(self.pipeline(&self.passes, name, &self.pass, FORMAT, blending))
    }

    fn custom(&self, source: &str, reads_layer: bool) -> Result<Pipeline> {
        let source = shaders::custom(source, reads_layer)?;
        let (source, table, kind) = match shaders::take_table(&source) {
            Some((source, numbers)) => (source, Some(numbers), &self.custom_with_table),
            None => (source, None, &self.custom),
        };
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("custom shader"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
        let mut pipeline = self.pipeline(&module, "custom_fragment", kind, FORMAT, true);
        pipeline.table = table.map(|numbers| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::cast_slice(&numbers),
                    usage: wgpu::BufferUsages::STORAGE,
                })
        });
        match gpui::block_on(scope.pop()) {
            Some(error) => Err(error.into()),
            None => Ok(pipeline),
        }
    }
}

pub(crate) fn texture_size(texture: &Texture) -> [usize; 2] {
    texture.size
}

/// The color to start a pass with, or what is there already.
pub(super) fn load(clear_alpha: Option<f32>) -> wgpu::LoadOp<wgpu::Color> {
    clear_alpha.map_or(wgpu::LoadOp::Load, |alpha| {
        wgpu::LoadOp::Clear(wgpu::Color {
            a: f64::from(alpha),
            ..wgpu::Color::TRANSPARENT
        })
    })
}

pub(super) fn attachment(
    view: &wgpu::TextureView,
    clear_alpha: Option<f32>,
) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load: load(clear_alpha),
            store: wgpu::StoreOp::Store,
        },
    })
}

impl Canvas for Renderer {
    fn allocate(&mut self, size: [usize; 2]) -> Result<Texture> {
        self.gpu.texture(size)
    }

    fn clear(&mut self, texture: &Texture, alpha: f32) -> Result<()> {
        self.encoder()?
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[attachment(&texture.view, Some(alpha))],
                ..Default::default()
            });
        Ok(())
    }

    fn copy(
        &mut self,
        from: &Texture,
        [x, y]: [usize; 2],
        size: [usize; 2],
        to: &Texture,
    ) -> Result<()> {
        let mut source = from.texture.as_image_copy();
        source.origin = wgpu::Origin3d {
            x: x as u32,
            y: y as u32,
            z: 0,
        };
        self.encoder()?
            .copy_texture_to_texture(source, to.texture.as_image_copy(), extent(size));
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
        let foreign = |texture: &&Texture| !Arc::ptr_eq(&texture.device, &self.gpu.device);
        if draw.textures.iter().flatten().any(foreign) {
            return Ok(());
        }
        let clear = draw.clear.then_some(0.);
        self.draw_to(&target.view, draw, clear)
    }
}

impl Renderer {
    pub(super) fn draw_to(
        &mut self,
        target: &wgpu::TextureView,
        draw: Draw,
        clear_alpha: Option<f32>,
    ) -> Result<()> {
        let kind = draw.pipeline.kind.clone();
        let buffers: Vec<_> = draw
            .uniforms
            .iter()
            .take(kind.buffers)
            .map(|bytes| self.write(bytes))
            .collect();
        let mut resources: Vec<_> = buffers.iter().map(|it| it.binding()).enumerate().collect();
        let sampler = wgpu::BindingResource::Sampler(&self.compiler.sampler);
        resources.push((kind.buffers, sampler));
        for (index, texture) in draw.textures.iter().take(kind.textures).enumerate() {
            let view = texture.map_or(&self.compiler.nothing, |texture| &texture.view);
            let view = wgpu::BindingResource::TextureView(view);
            resources.push((kind.buffers + 1 + index, view));
        }
        if let Some(table) = &draw.pipeline.table {
            resources.push((shaders::TABLE_BUFFER, table.as_entire_binding()));
        }
        let group = bind(&self.gpu.device, &kind.layout, &resources);
        let mut pass = self
            .encoder()?
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[attachment(target, clear_alpha)],
                ..Default::default()
            });
        let [left, top, right, bottom] = draw.scissor.map(|edge| edge as u32);
        pass.set_scissor_rect(left, top, right - left, bottom - top);
        pass.set_pipeline(&draw.pipeline.pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..4, 0..1);
        Ok(())
    }
}
