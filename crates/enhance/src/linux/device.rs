//! The graphics device, which all windows share, and what is made on it.

use super::{
    pipelines::Pipelines,
    window::{Layer, Surface},
};
use anyhow::Result;
use gpui::{DevicePixels, Size};
use gpui_renderer_wgpu::{CompositorGpuHint, WgpuContext, WgpuSurfaceConfig, wgpu};
use std::{
    cell::RefCell,
    sync::{Arc, OnceLock, Weak},
};

/// Every graphics card draws to and reads this one.
pub(super) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub(super) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub(crate) struct Device {
    /// `None` when there is no window to draw to.
    pub context: Option<WgpuContext>,
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
    /// Of pictures in the atlas.
    pub picture_format: wgpu::TextureFormat,
    pub pipelines: Pipelines,
}

thread_local! {
    static SHARED: RefCell<Weak<Device>> = const { RefCell::new(Weak::new()) };
}

impl Device {
    /// The device of this thread's windows, or a new one if there is none or it was lost, and the
    /// surface of `layer` on it. `card` is the name of the graphics card that GPUI chose.
    pub fn for_window(
        layer: &Layer,
        size: Size<DevicePixels>,
        card: Option<&str>,
        recovers: bool,
    ) -> Result<(Arc<Self>, Surface)> {
        if let Some(shared) = SHARED.with_borrow(Weak::upgrade)
            && !shared.is_lost()
            && let Some(context) = &shared.context
        {
            let surface = layer.surface(&context.instance)?;
            context.check_compatible_with_surface(&surface)?;
            let surface = Surface::new(surface, &context.adapter)?;
            return Ok((shared, surface));
        }
        let instance = WgpuContext::instance(Some(Box::new(layer.display())));
        let surface = layer.surface(&instance)?;
        let config = WgpuSurfaceConfig {
            size,
            transparent: true,
            preferred_present_mode: None,
        };
        let hint = card.and_then(|card| find_card(&instance, card));
        // Right after a loss the processor may be all there is, and would keep the window.
        let context = if recovers {
            WgpuContext::new_rejecting_software(instance, &surface, &config, hint)?
        } else {
            WgpuContext::new(instance, &surface, &config, hint)?
        };
        anyhow::ensure!(
            !context.uses_texture_instance_data(),
            "the graphics card has no storage buffers for vertices"
        );
        let (device, queue) = (context.device.clone(), context.queue.clone());
        let surface = Surface::new(surface, &context.adapter)?;
        let shared = Arc::new(Self {
            pipelines: Pipelines::new(&device),
            picture_format: context.color_texture_format(),
            context: Some(context),
            device,
            queue,
        });
        SHARED.set(Arc::downgrade(&shared));
        Ok((shared, surface))
    }

    /// One for all threads, because each takes a while to make.
    #[cfg(feature = "test-support")]
    pub fn headless() -> Result<Arc<Self>> {
        static HEADLESS: parking_lot::Mutex<Weak<Device>> = parking_lot::Mutex::new(Weak::new());
        let mut shared = HEADLESS.lock();
        if let Some(device) = shared.upgrade() {
            return Ok(device);
        }
        let instance = WgpuContext::instance(None);
        let options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        };
        let adapter = gpui::block_on(instance.request_adapter(&options))?;
        let description = wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        };
        let (device, queue) = gpui::block_on(adapter.request_device(&description))?;
        let device = Arc::new(Self {
            context: None,
            pipelines: Pipelines::new(&device),
            picture_format: wgpu::TextureFormat::Bgra8Unorm,
            device: Arc::new(device),
            queue: Arc::new(queue),
        });
        *shared = Arc::downgrade(&device);
        Ok(device)
    }

    /// Whether the driver crashed or the graphics card is gone.
    pub fn is_lost(&self) -> bool {
        self.context.as_ref().is_some_and(WgpuContext::device_lost)
    }

    /// What went wrong since the last call with the same `seen`.
    pub fn error(&self, seen: &mut u64) -> Option<String> {
        self.context.as_ref()?.errors().observe_error(seen)
    }

    pub fn texture(&self, [width, height]: [usize; 2]) -> Result<Texture> {
        let most = self.device.limits().max_texture_dimension_2d as usize;
        anyhow::ensure!(
            width <= most && height <= most,
            "a layer of {width} by {height} pixels, at most {most} fit"
        );
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: extent([width, height]),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Ok(Texture {
            size: [width, height],
            view: texture.create_view(&Default::default()),
            texture,
            device: self.device.clone(),
            depth: Arc::default(),
        })
    }
}

/// How GPUI's choice between graphics cards is passed on, so that both draw with the same one.
fn find_card(instance: &wgpu::Instance, name: &str) -> Option<CompositorGpuHint> {
    let adapters = gpui::block_on(instance.enumerate_adapters(wgpu::Backends::VULKAN));
    let mut infos = adapters.iter().map(wgpu::Adapter::get_info);
    let info = infos.find(|info| info.name == name)?;
    Some(CompositorGpuHint {
        vendor_id: info.vendor,
        device_id: info.device,
    })
}

pub(super) fn extent([width, height]: [usize; 2]) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: width as u32,
        height: height as u32,
        depth_or_array_layers: 1,
    }
}

/// A picture that can be drawn to and read.
#[derive(Clone)]
pub(crate) struct Texture {
    pub(super) size: [usize; 2],
    pub(super) texture: wgpu::Texture,
    pub(super) view: wgpu::TextureView,
    pub(super) device: Arc<wgpu::Device>,
    /// Made when a scene is drawn to it first, and kept with it, so that both are released together.
    depth: Arc<OnceLock<wgpu::TextureView>>,
}

/// Looks whether the last frame is done, when it is dropped. Only then does wgpu let go of the textures
/// that the frame used.
pub(crate) struct Forgotten(Arc<wgpu::Device>);

impl Drop for Forgotten {
    fn drop(&mut self) {
        if let Err(error) = self.0.poll(wgpu::PollType::Poll) {
            log::debug!("releasing textures: {error}");
        }
    }
}

impl Texture {
    pub fn forget(&self) -> Forgotten {
        Forgotten(self.device.clone())
    }

    pub(super) fn depth(&self) -> &wgpu::TextureView {
        self.depth.get_or_init(|| {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: extent(self.size),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            texture.create_view(&Default::default())
        })
    }
}

/// Of all renderers of this process that draw without a window.
#[cfg(feature = "test-support")]
pub(crate) fn memory() -> Option<u64> {
    let gpu = Device::headless().ok()?;
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
    let report = gpu.device.generate_allocator_report()?;
    Some(report.total_allocated_bytes)
}
