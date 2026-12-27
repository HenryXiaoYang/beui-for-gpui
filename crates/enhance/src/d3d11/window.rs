//! Shows frames in GPUI's windows, and finds the frame that one showed last.

use super::device::{Device, FORMAT, Texture, factory};
use crate::snapshot::Picture;
use anyhow::{Context as _, Result};
use gpui::{DevicePixels, Size, Window, size};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};
use windows::{
    Win32::{
        Foundation::{HWND, RECT},
        Graphics::{
            Direct3D11::{ID3D11Device, ID3D11Texture2D},
            DirectComposition::*,
            Dxgi::{Common::*, *},
        },
        UI::WindowsAndMessaging::GetClientRect,
    },
    core::Interface as _,
};

/// Windows can put two surfaces into a window. GPUI's renderer has the lower one, and this is the
/// one in front of it. GPUI never draws, because its window doesn't hear of any scene.
pub(super) struct Surface {
    window: HWND,
    swap_chain: IDXGISwapChain1,
    size: Size<DevicePixels>,
    /// Showing the swap chain ends with these.
    _composition: (
        IDCompositionDevice,
        IDCompositionTarget,
        IDCompositionVisual,
    ),
}

impl Surface {
    pub fn new(device: &ID3D11Device, window: HWND) -> Result<Self> {
        let size = client_size(window)?.unwrap_or(size(DevicePixels(1), DevicePixels(1)));
        let description = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.width.0 as u32,
            Height: size.height.0 as u32,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 3,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        // SAFETY: The window is open, the description is complete, and the objects are kept as long
        // as the swap chain is shown.
        unsafe {
            let swap_chain = factory(device)?
                .CreateSwapChainForComposition(device, &description, None)
                .context("creating a swap chain")?;
            let composition: IDCompositionDevice =
                DCompositionCreateDevice(&device.cast::<IDXGIDevice>()?)?;
            let target = composition
                .CreateTargetForHwnd(window, true)
                .context("the window already has something in front of GPUI")?;
            let visual = composition.CreateVisual()?;
            visual.SetContent(&swap_chain)?;
            target.SetRoot(&visual)?;
            composition.Commit()?;
            Ok(Self {
                window,
                swap_chain,
                size,
                _composition: (composition, target, visual),
            })
        }
    }

    /// `None` while the window is minimized.
    pub fn client_size(&self) -> Result<Option<Size<DevicePixels>>> {
        client_size(self.window)
    }

    pub fn present(&mut self, gpu: &Device, frame: &Texture) -> Result<()> {
        let [width, height] = frame.size;
        let size = size(DevicePixels(width as i32), DevicePixels(height as i32));
        // SAFETY: Nothing holds on to a buffer of the swap chain, and the frame has their size.
        unsafe {
            if self.size != size {
                self.swap_chain
                    .ResizeBuffers(
                        0,
                        width as u32,
                        height as u32,
                        DXGI_FORMAT_UNKNOWN,
                        DXGI_SWAP_CHAIN_FLAG(0),
                    )
                    .context("resizing a swap chain")?;
                self.size = size;
            }
            let buffer: ID3D11Texture2D = self.swap_chain.GetBuffer(0)?;
            gpu.context.CopyResource(&buffer, &frame.texture);
            self.swap_chain.Present(0, DXGI_PRESENT(0)).ok()?;
        }
        Ok(())
    }
}

fn client_size(window: HWND) -> Result<Option<Size<DevicePixels>>> {
    let mut area = RECT::default();
    // SAFETY: Writes to `area`.
    unsafe { GetClientRect(window, &mut area) }.context("measuring a window")?;
    let size = size(DevicePixels(area.right), DevicePixels(area.bottom));
    Ok((area.right > 0 && area.bottom > 0).then_some(size))
}

/// The handle of a window that is on the screen, unlike one in a test.
pub(crate) fn handle(window: &(impl HasWindowHandle + ?Sized)) -> Result<HWND> {
    let handle = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("getting the window's handle: {error}"))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(HWND(handle.hwnd.get() as _)),
        _ => anyhow::bail!("the window is not one of Windows"),
    }
}

/// The frame a renderer drew last, which it also draws the next one into.
pub(super) struct LastFrame {
    /// `None` for a headless renderer.
    window: Option<HWND>,
    frame: RefCell<Option<(Rc<Device>, Texture)>>,
}

thread_local! {
    static FRAMES: RefCell<Vec<Weak<LastFrame>>> = const { RefCell::new(Vec::new()) };
    #[cfg(feature = "test-support")]
    static NEWEST: RefCell<Weak<LastFrame>> = const { RefCell::new(Weak::new()) };
}

impl LastFrame {
    pub fn new(window: Option<HWND>) -> Rc<Self> {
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

    pub fn set(self: &Rc<Self>, gpu: Rc<Device>, texture: Texture) {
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
        // SAFETY: Both textures have the same size and format.
        unsafe { gpu.context.CopyResource(&texture.texture, &shown.texture) };
        Ok(Picture {
            size: shown.size.map(|side| side as f32),
            texture,
        })
    }
}

/// A copy of what `window` shows.
pub(crate) fn last_picture(window: &Window) -> Result<Picture> {
    let window = match handle(window) {
        Ok(handle) => handle,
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
