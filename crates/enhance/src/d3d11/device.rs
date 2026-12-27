//! The graphics device, which all windows share, and what is made on it.

use super::pipelines::Pipelines;
use anyhow::{Context as _, Result};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};
use windows::{
    Win32::{
        Foundation::HMODULE,
        Graphics::{Direct3D::*, Direct3D11::*, Dxgi::Common::*, Dxgi::*},
    },
    core::Interface as _,
};

pub(super) const FORMAT: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;

pub(super) struct Device {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    pub pipelines: RefCell<Pipelines>,
}

thread_local! {
    static SHARED: RefCell<Weak<Device>> = const { RefCell::new(Weak::new()) };
}

impl Device {
    /// The device of this thread's windows, or a new one if there is none or it was lost.
    pub fn shared() -> Result<Rc<Self>> {
        if let Some(device) = SHARED.with_borrow(Weak::upgrade)
            && !device.is_lost()
        {
            return Ok(device);
        }
        let (device, context) = create()?;
        let shared = Rc::new(Self {
            pipelines: RefCell::new(Pipelines::new(&device)?),
            device,
            context,
        });
        SHARED.set(Rc::downgrade(&shared));
        Ok(shared)
    }

    /// Whether the driver was updated or crashed, or the graphics card is gone.
    pub fn is_lost(&self) -> bool {
        // SAFETY: Only reads the state of a live device.
        unsafe { self.device.GetDeviceRemovedReason() }.is_err()
    }

    pub fn texture(&self, [width, height]: [usize; 2]) -> Result<Texture> {
        let description = D3D11_TEXTURE2D_DESC {
            Width: width as u32,
            Height: height as u32,
            MipLevels: 1,
            ArraySize: 1,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            ..Default::default()
        };
        let (mut texture, mut shown, mut target) = (None, None, None);
        // SAFETY: The description is complete, and the views are of the texture made from it.
        unsafe {
            self.device
                .CreateTexture2D(&description, None, Some(&mut texture))
                .context("allocating a texture")?;
            let texture = texture.as_ref().context("allocating a texture")?;
            self.device
                .CreateShaderResourceView(texture, None, Some(&mut shown))?;
            self.device
                .CreateRenderTargetView(texture, None, Some(&mut target))?;
        }
        Ok(Texture {
            size: [width, height],
            texture: texture.context("allocating a texture")?,
            shown: shown.context("viewing a texture")?,
            target: target.context("viewing a texture")?,
        })
    }
}

/// A picture that can be drawn to and read.
#[derive(Clone)]
pub(crate) struct Texture {
    pub(super) size: [usize; 2],
    pub(super) texture: ID3D11Texture2D,
    pub(super) shown: ID3D11ShaderResourceView,
    pub(super) target: ID3D11RenderTargetView,
}

fn create() -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let mut flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
    if cfg!(debug_assertions) {
        flags |= D3D11_CREATE_DEVICE_DEBUG;
    }
    let mut attempts = vec![
        (D3D_DRIVER_TYPE_HARDWARE, flags),
        // The checks need Windows' optional graphics tools.
        (D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT),
        // Draws on the processor, for computers without a usable graphics card.
        (D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_BGRA_SUPPORT),
    ];
    if std::env::var_os("BEUI_SOFTWARE_RENDERING").is_some() {
        attempts = vec![
            (D3D_DRIVER_TYPE_WARP, flags),
            (D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_BGRA_SUPPORT),
        ];
    }
    let mut result = Err(anyhow::anyhow!("no graphics device"));
    for (driver, flags) in attempts {
        result = create_with(driver, flags);
        if result.is_ok() {
            break;
        }
    }
    result
}

fn create_with(
    driver: D3D_DRIVER_TYPE,
    flags: D3D11_CREATE_DEVICE_FLAG,
) -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let (mut device, mut context) = (None, None);
    let levels = [
        D3D_FEATURE_LEVEL_11_1,
        D3D_FEATURE_LEVEL_11_0,
        D3D_FEATURE_LEVEL_10_1,
    ];
    // SAFETY: Every output is writable, and no adapter is passed for the driver type to contradict.
    unsafe {
        D3D11CreateDevice(
            None,
            driver,
            HMODULE::default(),
            flags,
            Some(&levels),
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )
    }
    .context("creating a graphics device")?;
    Ok((
        device.context("creating a graphics device")?,
        context.context("creating a graphics device")?,
    ))
}

/// The factory that made the device, which makes its swap chains too.
pub(super) fn factory(device: &ID3D11Device) -> Result<IDXGIFactory2> {
    // SAFETY: Only looks up the parents of a live device.
    unsafe {
        let adapter = device.cast::<IDXGIDevice>()?.GetAdapter()?;
        Ok(adapter.GetParent()?)
    }
}
