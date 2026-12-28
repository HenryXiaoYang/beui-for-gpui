//! Collects the shaders of the components, so that the first frame with one doesn't have to wait until its
//! shader is compiled. For Windows, whose compiler needs up to a second for one, this compiles them.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    shaders::run();
}

#[cfg(target_os = "windows")]
#[path = "src/components/shader_background/source.rs"]
mod background;

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod shaders {
    use std::{
        env, fs,
        path::{Path, PathBuf},
        thread,
    };

    pub fn run() {
        let mut sources = Vec::new();
        find(Path::new("src"), &mut sources);
        let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let entries = thread::scope(|scope| {
            let threads: Vec<_> = sources
                .iter()
                .map(|source| scope.spawn(move || entry(source, out)))
                .collect();
            let entries = threads.into_iter().map(|thread| thread.join().unwrap());
            entries.collect::<String>()
        });
        fs::write(out.join("shaders.rs"), format!("&[{entries}]")).unwrap();
    }

    /// Collects the shaders in files and strings of the components that are turned on. One that this
    /// misses is compiled when it is drawn first.
    fn find(folder: &Path, sources: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap();
            let is_component = folder.ends_with("components");
            let feature = format!("CARGO_FEATURE_{}", name.to_uppercase());
            if is_component && env::var_os(feature).is_none() {
                continue;
            }
            if is_component && name == "shader_background" {
                #[cfg(target_os = "windows")]
                if path.is_dir() {
                    backgrounds(&path, sources);
                }
            } else if path.is_dir() {
                find(&path, sources);
            } else {
                let text = read(&path);
                sources.extend(
                    // Shaders have no quotes in them.
                    text.split('"')
                        .filter(|part| part.contains("fn pixel("))
                        .map(str::to_owned),
                );
            }
        }
    }

    /// The same as `Kind::source`, from the settings in `variants.rs`.
    #[cfg(target_os = "windows")]
    fn backgrounds(folder: &Path, sources: &mut Vec<String>) {
        println!("cargo:rerun-if-changed={}", folder.display());
        let settings = fs::read_to_string(folder.join("variants.rs")).unwrap();
        let (_, variants) = settings.split_once("\nvariants! {").unwrap();
        let (variants, _) = variants.split_once("\n}").unwrap();
        for variant in variants.split("(\"").skip(1) {
            let (file, settings) = variant.split_once('"').unwrap();
            let mut uniforms = Vec::new();
            let mut are_colors = None;
            for line in settings.lines().map(str::trim) {
                if line.starts_with("//") {
                    continue;
                }
                are_colors = match line.split(':').next() {
                    Some("colors") => Some(true),
                    Some("numbers" | "choices") => Some(false),
                    _ => are_colors,
                };
                let name = line.split([' ', ':']).next().unwrap();
                if let Some(is_color) = are_colors
                    && line.contains(" = ")
                {
                    uniforms.push((name, is_color));
                }
            }
            let body = fs::read_to_string(folder.join(format!("paper/{file}.wgsl"))).unwrap();
            sources.push(super::background::source(&body, &uniforms));
        }
    }

    fn read(path: &Path) -> String {
        let text = fs::read(path).unwrap();
        let text = String::from_utf8(text).unwrap_or_default();
        if text.contains("fn pixel(") {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        text
    }

    /// The shader and whether it reads a layer.
    #[cfg(target_os = "macos")]
    fn entry(source: &str, _: &Path) -> String {
        // Nothing says whether it does. One that reads a layer fails without the functions for that.
        let translates = |reads_layer| beui_shaders::custom(source, reads_layer).is_ok();
        let Some(reads_layer) = [false, true].into_iter().find(|it| translates(*it)) else {
            println!(
                "cargo:warning=a shader does not translate: {:.60}",
                source.trim()
            );
            return String::new();
        };
        format!("({source:?}, {reads_layer}),")
    }

    #[cfg(target_os = "windows")]
    fn entry(source: &str, out: &Path) -> String {
        // Nothing says whether it does. One that reads a layer fails without the functions for that.
        let compiled = [false, true].into_iter().find_map(|reads_layer| {
            let compiled = beui_shaders::compile_custom(source, reads_layer).ok()?;
            Some((beui_shaders::key(source, reads_layer), compiled))
        });
        let Some((key, compiled)) = compiled else {
            println!(
                "cargo:warning=a shader does not compile: {:.60}",
                source.trim()
            );
            return String::new();
        };
        fs::write(out.join(format!("{key:016x}.code")), compiled.code).unwrap();
        fs::write(out.join(format!("{key:016x}.table")), compiled.table).unwrap();
        format!(
            "beui_enhance::CompiledShader {{ key: {key}, code: include_bytes!(\"{key:016x}.code\"), \
             table: include_bytes!(\"{key:016x}.table\") }},"
        )
    }
}
