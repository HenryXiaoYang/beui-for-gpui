// Derived from gpui_platform_apple 0.3.0 (build.rs), Copyright Zed Industries, Inc., licensed
// under Apache-2.0. Changed to also translate and compile the effect passes.

#![allow(clippy::disallowed_methods, reason = "build scripts are exempt")]

fn main() {
    #[cfg(target_os = "macos")]
    apple_build::run();
    #[cfg(target_os = "windows")]
    windows_build::run();
    #[cfg(target_os = "linux")]
    linux_build();
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
#[allow(dead_code)] // The rest of it translates custom shaders, while an app runs.
#[path = "src/shaders.rs"]
mod shaders;

/// Where the source of a dependency is.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn crate_dir(name: &str) -> std::path::PathBuf {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1"])
        .current_dir(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .output()
        .expect("failed to run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("failed to parse cargo metadata");
    let manifest_path = metadata["packages"]
        .as_array()
        .expect("missing packages in cargo metadata")
        .iter()
        .find(|package| package["name"].as_str() == Some(name))
        .and_then(|package| package["manifest_path"].as_str())
        .unwrap_or_else(|| panic!("failed to find {name} in cargo metadata"));
    std::path::Path::new(manifest_path)
        .parent()
        .expect("a manifest is in a folder")
        .to_path_buf()
}

/// The shaders of GPUI's primitives are used as they are.
#[cfg(target_os = "linux")]
fn linux_build() {
    println!("cargo:rerun-if-changed=build.rs");
    let sources = crate_dir("gpui_renderer_wgpu").join("src");
    let files = ["shaders.wgsl", "shaders_storage.wgsl"].map(|name| {
        let file = sources.join(name);
        println!("cargo:rerun-if-changed={}", file.display());
        std::fs::read_to_string(file).unwrap()
    });
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("primitives.wgsl"), files.join("\n")).unwrap();
}

#[cfg(target_os = "windows")]
#[path = "src/d3d11/compile.rs"]
mod compile;

#[cfg(target_os = "windows")]
mod windows_build {
    use super::compile::{Stage, compile};
    use std::{env, fs, path::PathBuf};

    /// The primitives of GPUI's scene, whose shaders are used as they are.
    const PRIMITIVES: [&str; 7] = [
        "quad",
        "opaque_quad",
        "shadow",
        "path_tile",
        "underline",
        "monochrome_sprite",
        "polychrome_sprite",
    ];
    const PASSES: [&str; 5] = [
        "composite",
        "blur",
        "resample",
        "color_matrix",
        "drop_shadow",
    ];

    pub fn run() {
        for file in ["build.rs", "src/shaders.rs", "src/d3d11/compile.rs"] {
            println!("cargo:rerun-if-changed={file}");
        }
        println!("cargo:rerun-if-changed=src/shaders");
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let write = |name: String, source: &str, entry: &str, stage| {
            let code = compile(source, entry, stage).unwrap_or_else(|error| panic!("{error:#}"));
            fs::write(out.join(name), code).unwrap();
        };

        let primitives = super::crate_dir("gpui_renderer_d3d11").join("src/shaders.hlsl");
        println!("cargo:rerun-if-changed={}", primitives.display());
        let primitives = fs::read_to_string(primitives).unwrap();
        for name in PRIMITIVES {
            write(
                format!("{name}.vs"),
                &primitives,
                &format!("{name}_vertex"),
                Stage::Vertex,
            );
            write(
                format!("{name}.ps"),
                &primitives,
                &format!("{name}_fragment"),
                Stage::Pixel,
            );
        }

        let passes = super::shaders::passes().expect("the effect passes do not translate");
        write("effect.vs".into(), &passes, "quad_vertex", Stage::Vertex);
        for name in PASSES {
            write(format!("effect_{name}.ps"), &passes, name, Stage::Pixel);
        }
    }
}

#[cfg(target_os = "macos")]
mod apple_build {
    use std::ffi::{OsStr, OsString};
    use std::{env, path::PathBuf};

    use cbindgen::Config;

    pub fn run() {
        let header_path = generate_shader_bindings();

        println!("cargo:rerun-if-changed=src/metal/shaders.metal");
        let shaders = std::fs::read_to_string("src/metal/shaders.metal").unwrap();
        let include = ["-include".as_ref(), header_path.as_os_str()];
        compile_metal_shaders("shaders", &shaders, &include);

        println!("cargo:rerun-if-changed=src/shaders.rs");
        println!("cargo:rerun-if-changed=src/shaders/prelude.wgsl");
        println!("cargo:rerun-if-changed=src/shaders/passes.wgsl");
        let passes = super::shaders::passes().expect("the effect passes do not translate");
        compile_metal_shaders("passes", &passes, &[]);
    }

    fn generate_shader_bindings() -> PathBuf {
        let output_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("scene.h");

        let gpui_dir = super::crate_dir("gpui");

        let mut config = Config {
            include_guard: Some("SCENE_H".into()),
            language: cbindgen::Language::C,
            no_includes: true,
            ..Default::default()
        };
        config.export.include.extend([
            "Bounds".into(),
            "Corners".into(),
            "Edges".into(),
            "Size".into(),
            "Pixels".into(),
            "Hsla".into(),
            "ContentMask".into(),
            "Uniforms".into(),
            "AtlasTile".into(),
            "GlobalInputIndex".into(),
            "PathTileInputIndex".into(),
            "PathTile".into(),
            "PathCurve".into(),
            "PathPaint".into(),
            "ShadowInputIndex".into(),
            "Shadow".into(),
            "QuadInputIndex".into(),
            "Underline".into(),
            "UnderlineInputIndex".into(),
            "Quad".into(),
            "BorderStyle".into(),
            "SpriteInputIndex".into(),
            "MonochromeSprite".into(),
            "PolychromeSprite".into(),
            "SurfaceInputIndex".into(),
            "SurfaceBounds".into(),
            "TransformationMatrix".into(),
        ]);
        config.no_includes = true;
        config.enumeration.prefix_with_name = true;

        let mut builder = cbindgen::Builder::new();

        let crate_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

        // Source files from gpui that define types used in shaders
        let gpui_src_paths = [
            gpui_dir.join("src/scene.rs"),
            gpui_dir.join("src/geometry.rs"),
            gpui_dir.join("src/color.rs"),
            gpui_dir.join("src/window.rs"),
            gpui_dir.join("src/platform.rs"),
        ];

        // Source files from this crate
        let local_src_paths = [crate_dir.join("src/metal/layout.rs")];

        for src_path in gpui_src_paths.iter().chain(local_src_paths.iter()) {
            println!("cargo:rerun-if-changed={}", src_path.display());
            builder = builder.with_src(src_path);
        }

        builder
            .with_config(config)
            .generate()
            .expect("Unable to generate bindings")
            .write_to_file(&output_path);

        output_path
    }

    fn compile_metal_shaders(name: &str, source: &str, arguments: &[&OsStr]) {
        use std::process::{self, Command};

        println!("cargo:rerun-if-env-changed=SDKROOT");
        println!("cargo:rerun-if-env-changed=DEVELOPER_DIR");

        // Build scripts run on the host, so the target platform must come from
        // Cargo's environment rather than `cfg!`. The target environment, not the
        // target name, identifies simulators: `x86_64-apple-ios` has no `-sim` suffix.
        let target_os = env::var("CARGO_CFG_TARGET_OS")
            .expect("Cargo sets CARGO_CFG_TARGET_OS for build scripts");
        let target_env = env::var("CARGO_CFG_TARGET_ENV")
            .expect("Cargo sets CARGO_CFG_TARGET_ENV for build scripts");
        let (sdk, minimum_version_argument) = match (target_os.as_str(), target_env.as_str()) {
            ("macos", _) => ("macosx", "-mmacosx-version-min=12.0"),
            ("ios", "sim") => ("iphonesimulator", "-mios-simulator-version-min=15.0"),
            ("ios", "") => ("iphoneos", "-mios-version-min=15.0"),
            _ => {
                println!(
                    "cargo::error=unsupported Metal shader target: target_os={target_os}, target_env={target_env}"
                );
                process::exit(1);
            }
        };

        let sdk = if target_os == "macos" {
            env::var_os("SDKROOT").unwrap_or_else(|| OsString::from(sdk))
        } else {
            OsString::from(sdk)
        };

        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let air_output_path = out_dir.join(format!("{name}.air"));
        let metallib_output_path = out_dir.join(format!("{name}.metallib"));

        // The metal compiler records the resolved absolute path of its input
        // unconditionally. Compile a copy staged in OUT_DIR so the recorded
        // location is the build's canonical output directory, never the
        // checkout (corgi rejects artifacts that embed the build path).
        let staged_shader_path = out_dir.join(format!("{name}.metal"));
        std::fs::write(&staged_shader_path, source).unwrap();

        // When targeting macOS 12+, both `metal` and `metallib` also record
        // their working directory in the metallib. Run them from OUT_DIR so
        // that path isn't the checkout either.
        let output = Command::new("xcrun")
            .current_dir(&out_dir)
            .arg("-sdk")
            .arg(&sdk)
            .args([
                "metal",
                "-gline-tables-only",
                minimum_version_argument,
                "-MO",
                "-c",
            ])
            .arg(&staged_shader_path)
            .args(arguments)
            .arg("-o")
            .arg(&air_output_path)
            .output()
            .unwrap();

        if !output.status.success() {
            println!(
                "cargo::error=metal shader compilation failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            process::exit(1);
        }

        let output = Command::new("xcrun")
            .current_dir(&out_dir)
            .arg("-sdk")
            .arg(&sdk)
            .arg("metallib")
            .arg(&air_output_path)
            .arg("-o")
            .arg(metallib_output_path)
            .output()
            .unwrap();

        if !output.status.success() {
            println!(
                "cargo::error=metallib compilation failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            process::exit(1);
        }

        // Nothing reads the .air intermediate after this point.
        std::fs::remove_file(&air_output_path).unwrap();
    }
}
