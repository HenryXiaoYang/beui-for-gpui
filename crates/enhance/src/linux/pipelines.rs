//! The shaders that draw a scene's primitives, which are GPUI's own, and what they read.

use super::device::{DEPTH_FORMAT, FORMAT};
use bytemuck::{Pod, Zeroable};
use gpui_renderer_wgpu::wgpu;

const SHADERS: &str = include_str!(concat!(env!("OUT_DIR"), "/primitives.wgsl"));

pub(crate) struct Pipelines {
    pub quads: wgpu::RenderPipeline,
    pub opaque_quads: wgpu::RenderPipeline,
    pub shadows: wgpu::RenderPipeline,
    pub path_tiles: wgpu::RenderPipeline,
    pub underlines: wgpu::RenderPipeline,
    pub monochrome_sprites: wgpu::RenderPipeline,
    pub polychrome_sprites: wgpu::RenderPipeline,
    /// The groups 0 to 2 of GPUI's shaders. Paths have a second group of their own.
    pub globals: wgpu::BindGroupLayout,
    pub instances: wgpu::BindGroupLayout,
    pub path_instances: wgpu::BindGroupLayout,
    pub picture: wgpu::BindGroupLayout,
    pub sampler: wgpu::Sampler,
    pub text: TextParams,
}

/// Declared as `GlobalParams` in GPUI's shaders.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Globals {
    pub viewport_size: [f32; 2],
    pub path_paint_base: u32,
    pub path_curve_base: u32,
    pub depth_scale: f32,
    pub quad_count: u32,
    pub premultiplied_alpha: u32,
    pub _pad: u32,
}

/// How letters are drawn. Declared as `GammaParams` in GPUI's shaders.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct TextParams {
    gamma_ratios: [f32; 4],
    grayscale_enhanced_contrast: f32,
    subpixel_enhanced_contrast: f32,
    is_bgr: u32,
    _pad: u32,
}

impl TextParams {
    /// With the variables that GPUI reads.
    fn new() -> Self {
        let read = |name: &str, default: f32| {
            let value = std::env::var(name).ok();
            value.and_then(|v| v.parse().ok()).unwrap_or(default)
        };
        let gamma = read("GPUI_FONTS_GAMMA", 1.8).clamp(1., 2.2);
        Self {
            gamma_ratios: gpui::get_gamma_correction_ratios(gamma),
            grayscale_enhanced_contrast: read("GPUI_FONTS_GRAYSCALE_ENHANCED_CONTRAST", 1.).max(0.),
            subpixel_enhanced_contrast: 0.,
            is_bgr: 0,
            _pad: 0,
        }
    }
}

impl Pipelines {
    pub fn new(device: &wgpu::Device) -> Self {
        use wgpu::ShaderStages as Stages;
        let globals = layout(device, &[buffer(0, true), buffer(1, true)]);
        let instances = layout(device, &[buffer(0, false)]);
        let path_instances = layout(device, &[0, 1, 2].map(|slot| buffer(slot, false)));
        let picture = layout(
            device,
            &[
                texture(0, Stages::VERTEX_FRAGMENT),
                sampler(1, Stages::VERTEX_FRAGMENT),
            ],
        );
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("GPUI's primitives"),
            source: wgpu::ShaderSource::Wgsl(SHADERS.into()),
        });
        let make =
            |[vertex, fragment]: [&str; 2], groups: &[&wgpu::BindGroupLayout], opaque: bool| {
                let groups: Vec<_> = groups.iter().copied().map(Some).collect();
                pipeline(
                    device,
                    Shader {
                        module: &module,
                        vertex,
                        fragment,
                        groups: &groups,
                    },
                    FORMAT,
                    (!opaque).then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    Some(wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: Some(opaque),
                        depth_compare: Some(wgpu::CompareFunction::Greater),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                )
            };
        let boxes = [&globals, &instances];
        let sprites = [&globals, &instances, &picture];
        Self {
            quads: make(["vs_quad", "fs_quad"], &boxes, false),
            opaque_quads: make(["vs_opaque_quad", "fs_opaque_quad"], &boxes, true),
            shadows: make(["vs_shadow", "fs_shadow"], &boxes, false),
            path_tiles: make(
                ["vs_path_tile", "fs_path_tile"],
                &[&globals, &path_instances],
                false,
            ),
            underlines: make(["vs_underline", "fs_underline"], &boxes, false),
            monochrome_sprites: make(["vs_mono_sprite", "fs_mono_sprite"], &sprites, false),
            polychrome_sprites: make(["vs_poly_sprite", "fs_poly_sprite"], &sprites, false),
            globals,
            instances,
            path_instances,
            picture,
            sampler: linear_sampler(device),
            text: TextParams::new(),
        }
    }
}

pub(super) fn linear_sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    })
}

pub(super) struct Shader<'a> {
    pub module: &'a wgpu::ShaderModule,
    pub vertex: &'a str,
    pub fragment: &'a str,
    pub groups: &'a [Option<&'a wgpu::BindGroupLayout>],
}

/// Draws boxes of four corners.
pub(super) fn pipeline(
    device: &wgpu::Device,
    shader: Shader,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
    depth_stencil: Option<wgpu::DepthStencilState>,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: shader.groups,
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(shader.fragment),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader.module,
            entry_point: Some(shader.vertex),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader.module,
            entry_point: Some(shader.fragment),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

pub(super) fn layout(
    device: &wgpu::Device,
    entries: &[wgpu::BindGroupLayoutEntry],
) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries,
    })
}

/// A struct, or an array of instances.
pub(super) fn buffer(slot: usize, is_uniform: bool) -> wgpu::BindGroupLayoutEntry {
    let ty = if is_uniform {
        wgpu::BufferBindingType::Uniform
    } else {
        wgpu::BufferBindingType::Storage { read_only: true }
    };
    wgpu::BindGroupLayoutEntry {
        binding: slot as u32,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

pub(super) fn texture(slot: usize, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: slot as u32,
        visibility,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

pub(super) fn sampler(slot: usize, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: slot as u32,
        visibility,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

/// Room for what the shaders of one frame read. Everything written to it reaches the graphics card
/// before the frame does, so nothing may be overwritten until the next one.
pub(super) struct Arena {
    buffer: wgpu::Buffer,
    used: u64,
    alignment: u64,
}

impl Arena {
    pub fn new(device: &wgpu::Device) -> Self {
        let limits = device.limits();
        Self {
            buffer: allocate(device, 1 << 18),
            used: 0,
            alignment: u64::from(
                limits
                    .min_uniform_buffer_offset_alignment
                    .max(limits.min_storage_buffer_offset_alignment),
            ),
        }
    }

    pub fn start_frame(&mut self) {
        self.used = 0;
    }

    pub fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8]) -> Written {
        // Bindings can't be empty.
        let size = (bytes.len() as u64).max(16);
        let mut offset = self.used.next_multiple_of(self.alignment);
        if offset + size > self.buffer.size() {
            // What the frame has written so far lives on in its bindings.
            let larger = (self.buffer.size() * 2).max(size.next_power_of_two());
            self.buffer = allocate(device, larger);
            offset = 0;
        }
        self.used = offset + size;
        queue.write_buffer(&self.buffer, offset, bytes);
        Written {
            buffer: self.buffer.clone(),
            offset,
            size,
        }
    }
}

fn allocate(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: wgpu::BufferUsages::UNIFORM
            | wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// A part of the [`Arena`].
pub(super) struct Written {
    buffer: wgpu::Buffer,
    offset: u64,
    size: u64,
}

impl Written {
    pub fn binding(&self) -> wgpu::BindingResource<'_> {
        wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: &self.buffer,
            offset: self.offset,
            size: std::num::NonZeroU64::new(self.size),
        })
    }
}

pub(super) fn bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    resources: &[(usize, wgpu::BindingResource)],
) -> wgpu::BindGroup {
    let entries: Vec<_> = resources
        .iter()
        .map(|(slot, resource)| wgpu::BindGroupEntry {
            binding: *slot as u32,
            resource: resource.clone(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &entries,
    })
}
