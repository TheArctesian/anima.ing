//! Builds `libvpx/` from the lists and headers that `vendor.py` made in `config/`. On x86-64 the fast parts are
//! assembly, which needs `nasm`; without it the same encoder is built from C alone and takes three to four times longer.

use std::path::{Path, PathBuf};
use std::{env, fs};

const LIBVPX: &str = "libvpx";
/// The C files that use newer instructions than each x86-64 has. libvpx calls them only on a processor that has them.
const NEWER: [(&str, &str); 3] = [
    ("_ssse3.c", "-mssse3"),
    ("_sse4.c", "-msse4.1"),
    ("_avx2.c", "-mavx2"),
];
const DECODER: [&str; 3] = [
    "vp8/decoder/",
    "vp8/vp8_dx_iface.c",
    "vpx/src/vpx_decoder.c",
];

fn main() {
    for path in [LIBVPX, "config", "src/shim.c"] {
        println!("cargo::rerun-if-changed={path}");
    }
    println!("cargo::rerun-if-env-changed=NASM");
    match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => match assembled("x86_64") {
            Ok(objects) => build("x86_64", &objects),
            Err(reason) => {
                println!(
                    "cargo::warning=no usable nasm, so video takes three to four times longer to encode: {reason}"
                );
                build("generic", &[]);
            }
        },
        Ok("aarch64") => build("arm64", &[]),
        _ => build("generic", &[]),
    }
}

/// The sources of libvpx for a configuration that end in `extension`.
fn sources(config: &str, extension: &str) -> Vec<PathBuf> {
    let list = Path::new("config").join(config).join("sources.txt");
    let with_decoder = env::var_os("CARGO_FEATURE_DECODER").is_some();
    fs::read_to_string(&list)
        .unwrap_or_else(|error| panic!("{}: {error}", list.display()))
        .lines()
        .filter(|source| source.ends_with(extension))
        .filter(|source| with_decoder || !DECODER.iter().any(|part| source.starts_with(part)))
        .map(|source| Path::new(LIBVPX).join(source))
        .collect()
}

fn assembled(config: &str) -> Result<Vec<PathBuf>, String> {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR")).join("assembly");
    nasm_rs::Build::new()
        .files(sources(config, ".asm"))
        .include(LIBVPX)
        .include(Path::new("config").join(config))
        .out_dir(out)
        .compile_objects()
}

/// The options that libvpx has for its own release build.
fn compiler(config: &str) -> cc::Build {
    let mut compiler = cc::Build::new();
    compiler
        .include(LIBVPX)
        .include(Path::new("config").join(config))
        .define("NDEBUG", None)
        .opt_level(3);
    compiler
}

fn build(config: &str, assembly: &[PathBuf]) {
    let mut plain = compiler(config);
    plain.warnings(false);
    let mut objects = Vec::new();
    for source in sources(config, ".c") {
        let name = source.to_string_lossy().into_owned();
        match NEWER.iter().find(|(suffix, _)| name.ends_with(suffix)) {
            Some((_, option)) => objects.extend(
                compiler(config)
                    .warnings(false)
                    .flag_if_supported(option)
                    .file(source)
                    .compile_intermediates(),
            ),
            None => {
                plain.file(source);
            }
        }
    }
    let mut shim = compiler(config);
    if env::var_os("CARGO_FEATURE_DECODER").is_some() {
        shim.define("WITH_DECODER", None);
    }
    objects.extend(shim.file("src/shim.c").compile_intermediates());
    plain
        .objects(objects)
        .objects(assembly)
        .compile("anima_vp8");
}
