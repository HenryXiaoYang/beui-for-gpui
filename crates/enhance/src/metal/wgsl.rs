//! Translates the effect shaders, which are WGSL so that every backend can share them. The build
//! script uses this too, for the passes.

use anyhow::{Context as _, Result, anyhow};
use naga::back::msl;

const PRELUDE: &str = include_str!("prelude.wgsl");
const PASSES: &str = include_str!("passes.wgsl");
const CUSTOM: &str = include_str!("custom.wgsl");
const SAMPLE: &str = include_str!("sample.wgsl");

pub(super) const QUAD_BUFFER: usize = 0;
pub(super) const PASS_BUFFER: usize = 1;
pub(super) const UNIFORMS_BUFFER: usize = 2;
pub(super) const SOURCE_TEXTURE: usize = 0;
pub(super) const MASK_TEXTURE: usize = 1;
pub(super) const BACKDROP_TEXTURE: usize = 2;
pub(super) const LINEAR_SAMPLER: usize = 0;

/// Only for the build script, which compiles them into the program.
#[allow(dead_code)]
pub(super) fn passes() -> Result<String> {
    to_msl(
        &format!("{PRELUDE}\n{PASSES}"),
        &[
            (0, buffer(QUAD_BUFFER)),
            (1, buffer(PASS_BUFFER)),
            (2, sampler(LINEAR_SAMPLER)),
            (3, texture(SOURCE_TEXTURE)),
            (4, texture(MASK_TEXTURE)),
            (5, texture(BACKDROP_TEXTURE)),
        ],
    )
}

/// `reads_layer` adds the function that reads the layer the shader is applied to.
pub(super) fn custom(source: &str, reads_layer: bool) -> Result<String> {
    let sample = if reads_layer { SAMPLE } else { "" };
    to_msl(
        &format!("{PRELUDE}\n{CUSTOM}\n{sample}\n{source}"),
        &[
            (0, buffer(QUAD_BUFFER)),
            (1, buffer(PASS_BUFFER)),
            (2, buffer(UNIFORMS_BUFFER)),
            (3, sampler(LINEAR_SAMPLER)),
            (4, texture(SOURCE_TEXTURE)),
        ],
    )
}

fn buffer(slot: usize) -> msl::BindTarget {
    msl::BindTarget {
        buffer: Some(slot as u8),
        ..Default::default()
    }
}

fn texture(slot: usize) -> msl::BindTarget {
    msl::BindTarget {
        texture: Some(slot as u8),
        ..Default::default()
    }
}

fn sampler(slot: usize) -> msl::BindTarget {
    msl::BindTarget {
        sampler: Some(msl::BindSamplerTarget::Resource(slot as u8)),
        ..Default::default()
    }
}

fn to_msl(source: &str, bindings: &[(u32, msl::BindTarget)]) -> Result<String> {
    let module = naga::front::wgsl::parse_str(source)
        .map_err(|error| anyhow!("{}", error.emit_to_string(source)))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        msl::supported_capabilities(),
    )
    .validate(&module)
    .map_err(|error| anyhow!("{}", error.emit_to_string(source)))?;
    let resources = msl::EntryPointResources {
        resources: bindings
            .iter()
            .map(|(binding, target)| {
                let binding = naga::ResourceBinding {
                    group: 0,
                    binding: *binding,
                };
                (binding, target.clone())
            })
            .collect(),
        ..Default::default()
    };
    let options = msl::Options {
        lang_version: (2, 4),
        per_entry_point_map: module
            .entry_points
            .iter()
            .map(|entry| (entry.name.clone(), resources.clone()))
            .collect(),
        fake_missing_bindings: false,
        force_loop_bounding: false,
        ..Default::default()
    };
    let (code, translation) =
        msl::write_string(&module, &info, &options, &msl::PipelineOptions::default())
            .context("translating WGSL to Metal")?;
    for name in translation.entry_point_names {
        name.context("translating a WGSL entry point")?;
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    #[test]
    fn shaders_translate() {
        super::passes().unwrap();
        super::custom("fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> { return uniforms[0] * p.x / size.x; }", false)
            .unwrap();
        super::custom(
            "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> { return sample(p + px); }",
            true,
        )
        .unwrap();
    }

    #[test]
    fn a_broken_custom_shader_reports_where() {
        let error = super::custom(
            "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> { return nope; }",
            false,
        )
        .unwrap_err();
        assert!(error.to_string().contains("nope"), "{error}");
    }
}
