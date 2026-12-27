//! INS-002, OD-16, S12 packaging Section 2.1. Tauri needs `binaries/<program>-<triple>` for each
//! Rust target it compiles; a missing file fails `tauri build`.

pub mod committed;
pub mod link;
pub mod mach_o;
pub mod on_disk;
pub mod rust_programs;
pub mod signer;
mod steps;
pub mod tree;

use std::path::{Path, PathBuf};

use super::{
    job::Target,
    plan::{Command, Program, command},
};

pub fn programs(target: Target) -> impl Iterator<Item = &'static str> {
    rust_programs::of(target)
        .map(|(_, binary)| binary)
        .chain([link::PROGRAM])
}
const STAGE: &str = "apps/desktop/src-tauri/binaries";
const UNIVERSAL: &str = "universal-apple-darwin";
const WINDOWS_TRIPLE: &str = "x86_64-pc-windows-msvc";
const LINUX_TRIPLE: &str = "x86_64-unknown-linux-gnu";
const MAC_TRIPLES: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];

/// crates/shortening is under Apache-2.0, whose section 4 asks for the licence and the NOTICE text
/// in each copy. The encoder of `anima-gateway` is under BSD-3-Clause and its assembly under ISC, which
/// ask for their notices; `PATENTS` is the patent licence that comes with it.
const LICENCES: [(&str, &str); 6] = [
    ("../../../LICENSE", "licences/LICENSE"),
    ("../../../crates/shortening/NOTICE", "licences/NOTICE"),
    (
        "../../../crates/shortening/LICENSE-APACHE",
        "licences/LICENSE-APACHE",
    ),
    (
        "../../../crates/vp8/libvpx/LICENSE",
        "licences/LICENSE-libvpx",
    ),
    (
        "../../../crates/vp8/libvpx/PATENTS",
        "licences/PATENTS-libvpx",
    ),
    (
        "../../../crates/vp8/libvpx/third_party/x86inc/LICENSE",
        "licences/LICENSE-x86inc",
    ),
];

/// The platform files of macOS and Linux name the licence files too; Windows reads them only here.
pub fn bundle_settings(target: Target) -> serde_json::Value {
    let programs: Vec<String> = programs(target)
        .map(|program| format!("binaries/{program}"))
        .collect();
    let mut resources = serde_json::Map::new();
    resources.insert("database".to_owned(), "database".into());
    for (source, target) in LICENCES {
        resources.insert(source.to_owned(), target.into());
    }
    serde_json::json!({ "externalBin": programs, "resources": resources })
}

fn triples(target: Target) -> &'static [&'static str] {
    match target {
        Target::LinuxX86_64 => &[LINUX_TRIPLE],
        Target::WindowsX86_64 => &[WINDOWS_TRIPLE],
        Target::DarwinUniversal => &MAC_TRIPLES,
    }
}

fn staged_as(clone: &Path, program: &str, triple: &str) -> PathBuf {
    let suffix = if triple.ends_with("-windows-msvc") {
        ".exe"
    } else {
        ""
    };
    clone
        .join(STAGE)
        .join(format!("{program}-{triple}{suffix}"))
}

pub fn staged(clone: &Path, target: Target, program: &str) -> PathBuf {
    match target {
        Target::LinuxX86_64 => staged_as(clone, program, LINUX_TRIPLE),
        Target::WindowsX86_64 => staged_as(clone, program, WINDOWS_TRIPLE),
        Target::DarwinUniversal => staged_as(clone, program, UNIVERSAL),
    }
}

pub fn joined(clone: &Path, target: Target, program: &str) -> Option<Command> {
    (target == Target::DarwinUniversal).then(|| {
        let mut lipo = command(Program::Lipo, clone, &["-create", "-output"]);
        lipo.args
            .push(staged(clone, target, program).into_os_string());
        for triple in MAC_TRIPLES {
            lipo.args
                .push(staged_as(clone, program, triple).into_os_string());
        }
        lipo
    })
}

/// `e_type` an executable (2) or a position-independent one (3), `e_machine` 62 (x86-64).
pub fn is_x86_64_elf(header: &[u8]) -> bool {
    matches!(header, [0x7f, b'E', b'L', b'F', 2, 1, ..])
        && matches!(header.get(16..18), Some([2 | 3, 0]))
        && header.get(18..20) == Some(&[62, 0][..])
}

/// COFF machine AMD64 and a PE32+ optional header.
pub fn is_x86_64_pe(header: &[u8]) -> bool {
    if !header.starts_with(b"MZ") {
        return false;
    }
    let Some(offset) = header
        .get(60..64)
        .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
    else {
        return false;
    };
    let Ok(offset) = usize::try_from(u32::from_le_bytes(offset)) else {
        return false;
    };
    let Some(pe) = header.get(offset..) else {
        return false;
    };
    pe.starts_with(b"PE\0\0\x64\x86") && pe.get(24..26) == Some(&[0x0b, 0x02])
}
