//! Shows frames in GPUI's windows, and finds the frame that one showed last.

use super::device::{Device, Texture};
use crate::snapshot::Picture;
use anyhow::{Context as _, Result};
use gpui::{DevicePixels, Pixels, Size, Window};
use gpui_renderer_wgpu::wgpu;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, WaylandWindowHandle, XcbWindowHandle,
};
use std::{
    cell::RefCell,
    num::NonZeroU32,
    ptr::NonNull,
    rc::{Rc, Weak},
    sync::Arc,
};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle,
    backend::{Backend, ObjectId},
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry::WlRegistry,
        wl_subcompositor::WlSubcompositor, wl_subsurface::WlSubsurface, wl_surface::WlSurface,
    },
};
use wayland_protocols::wp::viewporter::client::{
    wp_viewport::WpViewport, wp_viewporter::WpViewporter,
};
use x11rb::{
    connection::Connection as _,
    protocol::{
        Event,
        shape::{self, ConnectionExt as _},
        xproto::{self, ConnectionExt as _},
    },
    rust_connection::RustConnection,
};

/// GPUI keeps the surface of its window to itself, and a second renderer on it is an error in
/// Wayland. So this is a surface in front of it. The pointer goes through to GPUI's.
#[expect(clippy::large_enum_variant, reason = "there is one for each window")]
pub(crate) enum Layer {
    /// It shows a new frame together with the next one of GPUI's surface, which has to follow.
    Wayland {
        display: RawDisplayHandle,
        connection: Connection,
        events: RefCell<EventQueue<Ignored>>,
        surface: WlSurface,
        subsurface: WlSubsurface,
        /// `None` where windows only have whole scale factors.
        viewport: Option<WpViewport>,
    },
    X11 {
        display: RawDisplayHandle,
        /// Of its own, because GPUI takes all events from its connection and drops those of windows
        /// that it doesn't know.
        connection: Rc<RustConnection>,
        window: u32,
        visual: u32,
    },
}

/// The surfaces here ask for nothing that comes in events.
pub(crate) struct Ignored;

macro_rules! ignore_events {
    ($($object:ty: $data:ty),* $(,)?) => {
        $(impl Dispatch<$object, $data> for Ignored {
            fn event(
                _: &mut Self,
                _: &$object,
                _: <$object as Proxy>::Event,
                _: &$data,
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
            }
        })*
    };
}

ignore_events! {
    WlRegistry: GlobalListContents,
    WlCompositor: (),
    WlRegion: (),
    WlSubcompositor: (),
    WlSubsurface: (),
    WlSurface: (),
    WpViewport: (),
    WpViewporter: (),
}

impl Layer {
    /// In front of `window`, which has to live longer.
    pub fn new(window: &(impl HasWindowHandle + HasDisplayHandle + ?Sized)) -> Result<Self> {
        let display = HasDisplayHandle::display_handle(window)
            .map_err(|error| anyhow::anyhow!("getting the display: {error}"))?
            .as_raw();
        match (handle(window)?, display) {
            (RawWindowHandle::Wayland(window), RawDisplayHandle::Wayland(handle)) => {
                Self::wayland(display, handle.display, window.surface)
            }
            (RawWindowHandle::Xcb(window), RawDisplayHandle::Xcb(_)) => {
                Self::x11(display, window.window.get())
            }
            _ => anyhow::bail!("the window is neither of Wayland nor of X11"),
        }
    }

    fn wayland(
        display: RawDisplayHandle,
        connection: NonNull<std::ffi::c_void>,
        parent: NonNull<std::ffi::c_void>,
    ) -> Result<Self> {
        // SAFETY: GPUI's connection and surface live longer than this, and are only used from the
        // thread of the window.
        let (connection, parent) = unsafe {
            let backend = Backend::from_foreign_display(connection.as_ptr().cast());
            let connection = Connection::from_backend(backend);
            let id = ObjectId::from_ptr(WlSurface::interface(), parent.as_ptr().cast())?;
            let parent = WlSurface::from_id(&connection, id)?;
            (connection, parent)
        };
        let (globals, events) = registry_queue_init::<Ignored>(&connection)?;
        let queue = events.handle();
        let compositor: WlCompositor = globals.bind(&queue, 1..=4, ())?;
        let subcompositor: WlSubcompositor = globals.bind(&queue, 1..=1, ())?;
        let viewporter: Option<WpViewporter> = globals.bind(&queue, 1..=1, ()).ok();
        let surface = compositor.create_surface(&queue, ());
        let subsurface = subcompositor.get_subsurface(&surface, &parent, &queue, ());
        let nowhere = compositor.create_region(&queue, ());
        surface.set_input_region(Some(&nowhere));
        nowhere.destroy();
        let viewport = viewporter.map(|viewporter| {
            let viewport = viewporter.get_viewport(&surface, &queue, ());
            viewporter.destroy();
            viewport
        });
        subcompositor.destroy();
        connection.flush()?;
        Ok(Self::Wayland {
            display,
            connection,
            events: RefCell::new(events),
            surface,
            subsurface,
            viewport,
        })
    }

    fn x11(display: RawDisplayHandle, parent: u32) -> Result<Self> {
        // To the same screen as GPUI's.
        let (connection, _) = x11rb::connect(None)?;
        let shape = connection.get_geometry(parent)?.reply()?;
        let look = connection.get_window_attributes(parent)?.reply()?;
        let window = connection.generate_id()?;
        let options = xproto::CreateWindowAux::new()
            .border_pixel(0)
            .colormap(look.colormap)
            .event_mask(xproto::EventMask::EXPOSURE);
        connection
            .create_window(
                shape.depth,
                window,
                parent,
                0,
                0,
                shape.width,
                shape.height,
                0,
                xproto::WindowClass::INPUT_OUTPUT,
                look.visual,
                &options,
            )?
            .check()?;
        connection.shape_rectangles(
            shape::SO::SET,
            shape::SK::INPUT,
            xproto::ClipOrdering::UNSORTED,
            window,
            0,
            0,
            &[],
        )?;
        connection.map_window(window)?;
        connection.flush()?;
        Ok(Self::X11 {
            display,
            connection: Rc::new(connection),
            window,
            visual: look.visual,
        })
    }

    pub fn display(&self) -> Display {
        let (Self::Wayland { display, .. } | Self::X11 { display, .. }) = self;
        Display(*display)
    }

    pub fn surface(&self, instance: &wgpu::Instance) -> Result<wgpu::Surface<'static>> {
        let raw_window_handle = match self {
            Self::Wayland { surface, .. } => {
                let surface = NonNull::new(surface.id().as_ptr()).context("the surface is gone")?;
                WaylandWindowHandle::new(surface.cast()).into()
            }
            Self::X11 { window, visual, .. } => {
                let window = NonZeroU32::new(*window).context("the window is gone")?;
                let mut handle = XcbWindowHandle::new(window);
                handle.visual_id = NonZeroU32::new(*visual);
                handle.into()
            }
        };
        let target = wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(self.display().0),
            raw_window_handle,
        };
        // SAFETY: The renderer drops its surface before this.
        unsafe { instance.create_surface_unsafe(target) }.context("creating a surface")
    }

    fn resize(&self, size: [u32; 2], shown: Size<Pixels>) -> Result<()> {
        match self {
            Self::Wayland {
                connection,
                surface,
                viewport,
                ..
            } => {
                let [width, height] = [shown.width, shown.height].map(|it| f32::from(it) as i32);
                match viewport {
                    Some(viewport) => viewport.set_destination(width.max(1), height.max(1)),
                    None => surface.set_buffer_scale((size[0] as i32 / width.max(1)).max(1)),
                }
                connection.flush()?;
            }
            Self::X11 {
                connection, window, ..
            } => {
                let [width, height] = size;
                let options = xproto::ConfigureWindowAux::new()
                    .width(width)
                    .height(height);
                // The new frame comes over GPUI's connection, and has to find the new size.
                connection.configure_window(*window, &options)?.check()?;
            }
        }
        Ok(())
    }

    /// Tells whether a part of the window came to light since the last call. X11 forgets what was
    /// there.
    pub fn uncovered(&self) -> impl Fn() -> bool + use<> {
        let connection = match self {
            Self::Wayland { .. } => None,
            Self::X11 { connection, .. } => Some(connection.clone()),
        };
        move || {
            let next = || connection.as_ref()?.poll_for_event().ok()?;
            // All of them, so that none is left for the next frame.
            let exposed = |event: &Event| matches!(event, Event::Expose(_));
            std::iter::from_fn(next).filter(exposed).count() > 0
        }
    }

    /// Wayland tells which screen the surface is on, and would keep all of that for us.
    fn forget_events(&self) -> Result<()> {
        if let Self::Wayland { events, .. } = self {
            events.borrow_mut().dispatch_pending(&mut Ignored)?;
        }
        Ok(())
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        match self {
            Self::Wayland {
                connection,
                surface,
                subsurface,
                viewport,
                ..
            } => {
                if let Some(viewport) = viewport {
                    viewport.destroy();
                }
                subsurface.destroy();
                surface.destroy();
                connection.flush().ok();
            }
            Self::X11 {
                connection, window, ..
            } => {
                connection.destroy_window(*window).ok();
                connection.flush().ok();
            }
        }
    }
}

/// The connection to the screen, for wgpu.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Display(RawDisplayHandle);

// SAFETY: Both kinds of connection can be used from any thread.
unsafe impl Send for Display {}
// SAFETY: As above.
unsafe impl Sync for Display {}

impl HasDisplayHandle for Display {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        // SAFETY: GPUI's connection lives as long as its windows, which own what is made with it.
        Ok(unsafe { DisplayHandle::borrow_raw(self.0) })
    }
}

/// The frames that a [`Layer`] shows.
pub(crate) struct Surface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    opaque: wgpu::CompositeAlphaMode,
    transparent: wgpu::CompositeAlphaMode,
}

impl Surface {
    pub fn new(surface: wgpu::Surface<'static>, adapter: &wgpu::Adapter) -> Result<Self> {
        let can = surface.get_capabilities(adapter);
        let format = can.formats.iter().find(|format| !format.has_srgb_suffix());
        let format = *format.context("the surface has no suitable format")?;
        let alpha = |wanted: wgpu::CompositeAlphaMode| {
            let known = [wanted, wgpu::CompositeAlphaMode::Inherit].into_iter();
            let mut known = known.filter(|mode| can.alpha_modes.contains(mode));
            known.next().unwrap_or(can.alpha_modes[0])
        };
        let opaque = alpha(wgpu::CompositeAlphaMode::Opaque);
        // GPUI waits for the screen already. A second wait would halve its pace, and in a hidden
        // window it might not end.
        let modes = [wgpu::PresentMode::Mailbox, wgpu::PresentMode::Immediate];
        let present_mode = modes.into_iter().find(|it| can.present_modes.contains(it));
        Ok(Self {
            opaque,
            transparent: alpha(wgpu::CompositeAlphaMode::PreMultiplied),
            config: wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                color_space: wgpu::SurfaceColorSpace::Auto,
                // Configured with the first frame.
                width: 0,
                height: 0,
                present_mode: present_mode.unwrap_or(wgpu::PresentMode::Fifo),
                desired_maximum_frame_latency: 2,
                alpha_mode: opaque,
                view_formats: Vec::new(),
            },
            surface,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    pub fn resize(
        &mut self,
        layer: &Layer,
        device: &wgpu::Device,
        size: [usize; 2],
        shown: Size<Pixels>,
        opaque: bool,
    ) -> Result<()> {
        layer.forget_events()?;
        let [width, height] = size.map(|side| side as u32);
        let alpha_mode = if opaque {
            self.opaque
        } else {
            self.transparent
        };
        let config = &mut self.config;
        if (config.width, config.height, config.alpha_mode) != (width, height, alpha_mode) {
            layer.resize([width, height], shown)?;
            (config.width, config.height, config.alpha_mode) = (width, height, alpha_mode);
            self.surface.configure(device, config);
        }
        Ok(())
    }

    /// Where to draw the next frame, or `None` if it can't be shown.
    pub fn next(&self, device: &wgpu::Device) -> Result<Option<wgpu::SurfaceTexture>> {
        use wgpu::CurrentSurfaceTexture as Next;
        for is_last in [false, true] {
            match self.surface.get_current_texture() {
                Next::Success(texture) => return Ok(Some(texture)),
                // Some drivers never find it right.
                Next::Suboptimal(texture) if is_last => return Ok(Some(texture)),
                // It has to be let go before the surface can change.
                Next::Suboptimal(texture) => drop(texture),
                Next::Lost | Next::Outdated => {}
                Next::Timeout | Next::Occluded => return Ok(None),
                Next::Validation => anyhow::bail!("getting the next frame of the surface"),
            }
            self.surface.configure(device, &self.config);
        }
        Ok(None)
    }
}

/// The handle of a window that is on the screen, unlike one in a test.
fn handle(window: &(impl HasWindowHandle + ?Sized)) -> Result<RawWindowHandle> {
    HasWindowHandle::window_handle(window)
        .map(|handle| handle.as_raw())
        .map_err(|error| anyhow::anyhow!("getting the window's handle: {error}"))
}

/// Tells GPUI's windows apart.
pub(super) fn window_id(window: &(impl HasWindowHandle + ?Sized)) -> Result<usize> {
    match handle(window)? {
        RawWindowHandle::Wayland(handle) => Ok(handle.surface.as_ptr() as usize),
        RawWindowHandle::Xcb(handle) => Ok(handle.window.get() as usize),
        _ => anyhow::bail!("the window is neither of Wayland nor of X11"),
    }
}

/// The frame a renderer drew last, which it also draws the next one into.
pub(super) struct LastFrame {
    /// `None` for a headless renderer.
    window: Option<usize>,
    frame: RefCell<Option<(Arc<Device>, Texture)>>,
}

thread_local! {
    static FRAMES: RefCell<Vec<Weak<LastFrame>>> = const { RefCell::new(Vec::new()) };
    #[cfg(feature = "test-support")]
    static NEWEST: RefCell<Weak<LastFrame>> = const { RefCell::new(Weak::new()) };
}

impl LastFrame {
    pub fn new(window: Option<usize>) -> Rc<Self> {
        let this = Rc::new(Self {
            window,
            frame: RefCell::default(),
        });
        FRAMES.with_borrow_mut(|frames| {
            frames.retain(|frame| frame.strong_count() > 0);
            frames.push(Rc::downgrade(&this));
        });
        this
    }

    pub fn texture(&self) -> Option<Texture> {
        let frame = self.frame.borrow();
        frame.as_ref().map(|(_, texture)| texture.clone())
    }

    pub fn set(self: &Rc<Self>, gpu: Arc<Device>, texture: Texture) {
        self.frame.replace(Some((gpu, texture)));
        #[cfg(feature = "test-support")]
        NEWEST.set(Rc::downgrade(self));
    }

    pub fn clear(&self) {
        self.frame.take();
    }

    fn copy(&self) -> Result<Picture> {
        let frame = self.frame.borrow();
        let (gpu, shown) = frame
            .as_ref()
            .context("the window has not drawn anything yet")?;
        let texture = gpu.texture(shown.size)?;
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_texture(
            shown.texture.as_image_copy(),
            texture.texture.as_image_copy(),
            shown.texture.size(),
        );
        gpu.queue.submit([encoder.finish()]);
        Ok(Picture {
            size: shown.size.map(|side| side as f32),
            texture,
        })
    }
}

/// A copy of what `window` shows.
pub(crate) fn last_picture(window: &Window) -> Result<Picture> {
    let window = match window_id(window) {
        Ok(window) => window,
        // Tests lay windows out without drawing them, so the frame has to be drawn first.
        #[cfg(feature = "test-support")]
        Err(_) => {
            window.render_to_image()?;
            return NEWEST
                .with_borrow(Weak::upgrade)
                .context("the window's renderer does not draw effects")?
                .copy();
        }
        #[cfg(not(feature = "test-support"))]
        Err(error) => return Err(error),
    };
    let frame = FRAMES.with_borrow(|frames| {
        let mut frames = frames.iter().filter_map(Weak::upgrade);
        frames.find(|frame| frame.window == Some(window))
    });
    frame
        .context("the window's renderer does not draw effects")?
        .copy()
}

/// The size of a window in device pixels.
pub(crate) fn device_size(size: Size<Pixels>, scale: f32) -> Size<DevicePixels> {
    size.map(|side| DevicePixels((f32::from(side) * scale).round() as i32))
}
