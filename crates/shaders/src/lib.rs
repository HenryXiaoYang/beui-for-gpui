//! Translates the effect shaders, which are WGSL so that every backend can share them. Build scripts use
//! this too, for what doesn't have to wait until an app runs.
#![cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]

#[cfg(target_os = "windows")]
mod compile;

#[cfg(not(target_os = "linux"))]
use anyhow::Context as _;
use anyhow::{Result, anyhow};
#[cfg(target_os = "windows")]
pub use compile::{Compiled, Stage, compile, compile_custom};
use naga::{Module, valid::ModuleInfo};
use std::hash::{Hash as _, Hasher as _};

const PRELUDE: &str = include_str!("prelude.wgsl");
const PASSES: &str = include_str!("passes.wgsl");
const CUSTOM: &str = include_str!("custom.wgsl");
const SAMPLE: &str = include_str!("sample.wgsl");

// The slots of the bindings in the shaders: buffers, textures and samplers count separately.
pub const QUAD_BUFFER: usize = 0;
pub const PASS_BUFFER: usize = 1;
pub const UNIFORMS_BUFFER: usize = 2;
pub const SOURCE_TEXTURE: usize = 0;
pub const MASK_TEXTURE: usize = 1;
pub const BACKDROP_TEXTURE: usize = 2;
pub const LINEAR_SAMPLER: usize = 0;
/// Of the numbers that [`take_table`] takes out of a shader.
#[cfg(target_os = "windows")]
pub const TABLE_BUFFER: usize = 3;
/// The same in WGSL, where all bindings are counted together.
#[cfg(target_os = "linux")]
pub const TABLE_BUFFER: usize = 5;

#[derive(Clone, Copy)]
#[cfg_attr(target_os = "linux", allow(dead_code))]
enum Slot {
    Buffer(usize),
    Texture(usize),
    Sampler(usize),
}

/// The passes in the language of the system's graphics API.
pub fn passes() -> Result<String> {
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
pub fn custom(source: &str, reads_layer: bool) -> Result<String> {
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

/// Tells custom shaders apart, in one build of an app.
pub fn key(source: &str, reads_layer: bool) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    (source, reads_layer).hash(&mut hasher);
    hasher.finish()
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
    backend::write(source, &module, &info, bindings)
}

#[cfg(target_os = "macos")]
mod backend {
    use super::*;
    use naga::back::msl;

    pub use msl::supported_capabilities as capabilities;

    pub fn write(
        _: &str,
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

#[cfg(target_os = "linux")]
mod backend {
    use super::*;

    pub fn capabilities() -> naga::valid::Capabilities {
        naga::valid::Capabilities::empty()
    }

    /// wgpu takes WGSL as it is.
    pub fn write(
        source: &str,
        _: &Module,
        _: &ModuleInfo,
        _: impl Iterator<Item = (naga::ResourceBinding, Slot)>,
    ) -> Result<String> {
        Ok(source.to_owned())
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
        _: &str,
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

/// Takes a constant such as `const TABLE: array<array<u32, 100>, 100>` out of translated code, which
/// then reads it from a buffer, and returns its numbers. Direct3D's compiler takes many seconds for
/// a shader with a large constant, and fails above 4096 numbers.
///
/// shortcut: only the first table, of rows of `u32`. Extend it once a shader has another kind.
#[cfg(target_os = "windows")]
pub fn take_table(code: &str) -> Option<(String, Vec<u32>)> {
    const FEW: usize = 1024;
    let line = code.lines().find(|line| {
        line.starts_with("static const uint ") && line.contains("] = ") && line.len() > FEW
    })?;
    let (declared, value) = line.split_once(" = ")?;
    let declared = declared.strip_prefix("static const uint ")?;
    let [name, rows, columns] = declared
        .split(['[', ']'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()[..]
    else {
        return None;
    };
    let (rows, columns): (usize, usize) = (rows.parse().ok()?, columns.parse().ok()?);
    let numbers: Vec<u32> = value
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter_map(|word| word.strip_suffix('u')?.parse().ok())
        .collect();
    if numbers.len() != rows * columns || numbers.len() < FEW {
        return None;
    }

    let mut rest = code.replace(
        line,
        &format!("Buffer<uint> {name} : register(t{TABLE_BUFFER});"),
    );
    let read = format!("{name}[");
    let mut out = String::with_capacity(rest.len());
    while let Some(at) = rest.find(&read) {
        let (row, after) = bracketed(&rest[at + name.len()..])?;
        let (column, after) = bracketed(after)?;
        out += &rest[..at];
        out += &format!("{name}[({row}) * {columns} + ({column})]");
        rest = after.to_owned();
    }
    Some((out + &rest, numbers))
}

/// Takes a constant such as `const TABLE = array<array<u32, 100>, 100>(..)` out of a shader, which then
/// reads it from a buffer, and returns its numbers. Drivers copy a constant for every pixel that
/// reads it.
///
/// shortcut: only the first table, of rows of `u32`. Extend it once a shader has another kind.
#[cfg(target_os = "linux")]
pub fn take_table(source: &str) -> Option<(String, Vec<u32>)> {
    use naga::{Expression, Literal};
    const FEW: usize = 1024;
    let module = naga::front::wgsl::parse_str(source).ok()?;
    let expressions = &module.global_expressions;
    let rows = |constant: &naga::Constant| match &expressions[constant.init] {
        Expression::Compose { components, .. } => Some(components.clone()),
        _ => None,
    };
    let cells = |row| match &expressions[row] {
        Expression::Compose { components, .. } => Some(components.clone()),
        _ => None,
    };
    let number = |cell| match expressions[cell] {
        Expression::Literal(Literal::U32(number)) => Some(number),
        _ => None,
    };
    module.constants.iter().find_map(|(handle, constant)| {
        let rows = rows(constant)?;
        let width = cells(*rows.first()?)?.len();
        if rows.len() * width < FEW {
            return None;
        }
        let mut numbers = Vec::with_capacity(rows.len() * width);
        for row in &rows {
            let cells = cells(*row)?;
            for cell in cells {
                numbers.push(number(cell)?);
            }
        }
        let name = constant.name.as_deref()?;
        let declared = module.constants.get_span(handle).to_range()?;
        let table = format!(
            "@group(0) @binding({TABLE_BUFFER}) var<storage, read> {name}: array<array<u32, {width}>, {}>;",
            rows.len()
        );
        let [before, after] = [source.get(..declared.start)?, source.get(declared.end..)?];
        Some((format!("{before}{table}{after}"), numbers))
    })
}

/// What is between the bracket that `code` starts with and the one that closes it, and what follows.
#[cfg(target_os = "windows")]
fn bracketed(code: &str) -> Option<(&str, &str)> {
    let mut depth = 0;
    for (at, c) in code.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some((code.get(1..at)?, &code[at + 1..]));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    #[test]
    fn a_table_becomes_a_buffer() {
        let row = |y: u32| {
            (0..40)
                .map(|x| format!("{}u,", y * 40 + x))
                .collect::<String>()
        };
        let rows: String = (0..30).map(|y| format!("array({}),", row(y))).collect();
        let source = format!(
            "const TABLE = array<array<u32, 40>, 30>({rows});
fn at(x: u32, y: u32) -> u32 {{ return TABLE[y][x]; }}"
        );
        let (code, numbers) = super::take_table(&source).unwrap();
        assert_eq!(
            code,
            "@group(0) @binding(5) var<storage, read> TABLE: array<array<u32, 40>, 30>;
fn at(x: u32, y: u32) -> u32 { return TABLE[y][x]; }"
        );
        assert_eq!(numbers, (0..1200).collect::<Vec<_>>());
        assert!(super::take_table("const FEW = array(1u, 2u);").is_none());
    }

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
