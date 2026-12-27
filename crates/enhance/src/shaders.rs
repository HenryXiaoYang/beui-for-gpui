//! Translates the effect shaders, which are WGSL so that every backend can share them. The build
//! script uses this too, for the passes.

use anyhow::{Context as _, Result, anyhow};
use naga::{Module, valid::ModuleInfo};

const PRELUDE: &str = include_str!("shaders/prelude.wgsl");
const PASSES: &str = include_str!("shaders/passes.wgsl");
const CUSTOM: &str = include_str!("shaders/custom.wgsl");
const SAMPLE: &str = include_str!("shaders/sample.wgsl");

// The slots of the bindings in the shaders: buffers, textures and samplers count separately.
pub(crate) const QUAD_BUFFER: usize = 0;
pub(crate) const PASS_BUFFER: usize = 1;
pub(crate) const UNIFORMS_BUFFER: usize = 2;
pub(crate) const SOURCE_TEXTURE: usize = 0;
pub(crate) const MASK_TEXTURE: usize = 1;
pub(crate) const BACKDROP_TEXTURE: usize = 2;
pub(crate) const LINEAR_SAMPLER: usize = 0;

#[derive(Clone, Copy)]
enum Slot {
    Buffer(usize),
    Texture(usize),
    Sampler(usize),
}

/// The passes in the language of the system's graphics API. Only for the build script, which
/// compiles them into the program.
#[allow(dead_code)]
pub(crate) fn passes() -> Result<String> {
    translate(
        &format!("{PRELUDE}\n{PASSES}"),
        &[
            (0, Slot::Buffer(QUAD_BUFFER)),
            (1, Slot::Buffer(PASS_BUFFER)),
            (2, Slot::Sampler(LINEAR_SAMPLER)),
            (3, Slot::Texture(SOURCE_TEXTURE)),
            (4, Slot::Texture(MASK_TEXTURE)),
            (5, Slot::Texture(BACKDROP_TEXTURE)),
        ],
    )
}

/// `reads_layer` adds the function that reads the layer the shader is applied to.
pub(crate) fn custom(source: &str, reads_layer: bool) -> Result<String> {
    let sample = if reads_layer { SAMPLE } else { "" };
    translate(
        &format!("{PRELUDE}\n{CUSTOM}\n{sample}\n{source}"),
        &[
            (0, Slot::Buffer(QUAD_BUFFER)),
            (1, Slot::Buffer(PASS_BUFFER)),
            (2, Slot::Buffer(UNIFORMS_BUFFER)),
            (3, Slot::Sampler(LINEAR_SAMPLER)),
            (4, Slot::Texture(SOURCE_TEXTURE)),
        ],
    )
}

fn translate(source: &str, bindings: &[(u32, Slot)]) -> Result<String> {
    let module = naga::front::wgsl::parse_str(source)
        .map_err(|error| anyhow!("{}", error.emit_to_string(source)))?;
    let info =
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), backend::capabilities())
            .validate(&module)
            .map_err(|error| anyhow!("{}", error.emit_to_string(source)))?;
    let bindings = bindings.iter().map(|&(binding, slot)| {
        let binding = naga::ResourceBinding { group: 0, binding };
        (binding, slot)
    });
    backend::write(&module, &info, bindings)
}

#[cfg(target_os = "macos")]
mod backend {
    use super::*;
    use naga::back::msl;

    pub use msl::supported_capabilities as capabilities;

    pub fn write(
        module: &Module,
        info: &ModuleInfo,
        bindings: impl Iterator<Item = (naga::ResourceBinding, Slot)>,
    ) -> Result<String> {
        let resources = msl::EntryPointResources {
            resources: bindings
                .map(|(binding, slot)| {
                    let mut target = msl::BindTarget::default();
                    match slot {
                        Slot::Buffer(slot) => target.buffer = Some(slot as u8),
                        Slot::Texture(slot) => target.texture = Some(slot as u8),
                        Slot::Sampler(slot) => {
                            target.sampler = Some(msl::BindSamplerTarget::Resource(slot as u8));
                        }
                    }
                    (binding, target)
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
            msl::write_string(module, info, &options, &msl::PipelineOptions::default())
                .context("translating WGSL to Metal")?;
        for name in translation.entry_point_names {
            name.context("translating a WGSL entry point")?;
        }
        Ok(code)
    }
}

#[cfg(target_os = "windows")]
mod backend {
    use super::*;
    use naga::back::hlsl;

    pub fn capabilities() -> naga::valid::Capabilities {
        naga::valid::Capabilities::empty()
    }

    pub fn write(
        module: &Module,
        info: &ModuleInfo,
        bindings: impl Iterator<Item = (naga::ResourceBinding, Slot)>,
    ) -> Result<String> {
        let binding_map = bindings.map(|(binding, slot)| {
            let (Slot::Buffer(register) | Slot::Texture(register) | Slot::Sampler(register)) = slot;
            let target = hlsl::BindTarget {
                register: register as u32,
                ..Default::default()
            };
            (binding, target)
        });
        let options = hlsl::Options {
            shader_model: hlsl::ShaderModel::V5_0,
            binding_map: binding_map.collect(),
            fake_missing_bindings: false,
            force_loop_bounding: false,
            // All samplers are one, and `one_sampler` drops the table this would name.
            sampler_buffer_binding_map: [(
                hlsl::SamplerIndexBufferKey { group: 0 },
                hlsl::BindTarget::default(),
            )]
            .into(),
            ..Default::default()
        };
        let mut code = String::new();
        let pipeline = hlsl::PipelineOptions::default();
        let translation = hlsl::Writer::new(&mut code, &options, &pipeline)
            .write(module, info, None)
            .context("translating WGSL to HLSL")?;
        for name in translation.entry_point_names {
            name.context("translating a WGSL entry point")?;
        }
        Ok(one_sampler(&code))
    }

    /// Naga finds samplers through a table of 2048, which only Direct3D 12 has room for.
    fn one_sampler(code: &str) -> String {
        let mut out = String::with_capacity(code.len());
        for line in code.lines() {
            if line.contains("SamplerHeap[2048]") || line.contains("SamplerIndexArray :") {
                continue;
            }
            match line.strip_prefix("static const SamplerState ") {
                Some(sampler) => {
                    let name = sampler.split([' ', '=']).next().unwrap_or_default();
                    out += &format!("SamplerState {name} : register(s{LINEAR_SAMPLER});");
                }
                None => out += line,
            }
            out.push('\n');
        }
        out
    }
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
