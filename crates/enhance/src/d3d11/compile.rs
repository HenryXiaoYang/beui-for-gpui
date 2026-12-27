//! Compiles HLSL with the compiler that comes with Windows. The build script uses this too.

use anyhow::{Context as _, Result, bail};
use windows::{
    Win32::Graphics::Direct3D::{Fxc::*, ID3DBlob},
    core::{PCSTR, s},
};

#[derive(Clone, Copy)]
pub(crate) enum Stage {
    /// Only for the build script.
    #[allow(dead_code)]
    Vertex,
    Pixel,
}

pub(crate) fn compile(source: &str, entry: &str, stage: Stage) -> Result<Vec<u8>> {
    // Shader model 4.1 runs on every graphics card that GPUI supports.
    let target = match stage {
        Stage::Vertex => s!("vs_4_1"),
        Stage::Pixel => s!("ps_4_1"),
    };
    let entry_name = format!("{entry}\0");
    let (mut code, mut messages) = (None, None);
    // SAFETY: The source comes with its length, the names end with a zero, and the outputs are
    // writable.
    let result = unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            None,
            None,
            None,
            PCSTR(entry_name.as_ptr()),
            target,
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut messages),
        )
    };
    if let Err(error) = result {
        let messages = messages.map_or_else(|| error.to_string(), |blob| text(&blob));
        bail!("compiling {entry}: {messages}");
    }
    Ok(bytes(&code.context("the compiler returned nothing")?).to_vec())
}

fn bytes(blob: &ID3DBlob) -> &[u8] {
    // SAFETY: The blob owns this many bytes for as long as it lives.
    unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize()) }
}

fn text(blob: &ID3DBlob) -> String {
    String::from_utf8_lossy(bytes(blob))
        .trim_end_matches('\0')
        .to_owned()
}
