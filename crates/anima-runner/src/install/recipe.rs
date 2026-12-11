//! The catalogue of the runner and the plan of one install (K12 Section 6; BOT-040, BOT-060 to
//! BOT-063): pure. Each recipe pins the SHA-256 of the script and of the program that the script
//! leaves, and the fixed environment that turns the self-update of the program off (TH193).

use std::{
    io::{self, Read as _},
    path::{Path, PathBuf},
};

use anima_runner_channel::message::Program;
use sha2::{Digest as _, Sha256};

/// One recipe of the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub program: Program,
    /// An `https` address of the vendor.
    pub source: &'static str,
    pub sha256: [u8; 32],
    pub version: &'static str,
    /// The fixed arguments of the script; never text of a person or an agent.
    pub arguments: &'static [&'static str],
    /// The program that the install leaves, below the folder of the version.
    pub binary: &'static str,
    /// The SHA-256 of that program: a different one never runs (TH193).
    pub binary_sha256: [u8; 32],
    /// The fixed environment of each run of the program that turns its self-update off, so the
    /// program that runs is the one of the pin (TH193).
    pub environment: &'static [(&'static str, &'static str)],
}

/// The catalogue of the runner (BOT-040, BOT-060). It stays empty: the entries of Claude Code and
/// Codex in `daemon_core::agents` (`BI2a`, `BI2b`) hold no pinned version and no SHA-256 of the
/// script or of the program, because the vendors give none (bots.md, the table of recipes). Task
/// `BI12` maps a verified entry here.
pub const CATALOGUE: &[Recipe] = &[];

/// The recipe of `program` in `catalogue`.
#[must_use]
pub fn recipe(catalogue: &[Recipe], program: Program) -> Option<Recipe> {
    catalogue
        .iter()
        .copied()
        .find(|recipe| recipe.program == program)
}

/// The fixed steps of one install, in the folder of its version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub recipe: Recipe,
    /// `<programs>/<program>/<version>`: also the home of the install.
    pub folder: PathBuf,
    pub binary: PathBuf,
}

fn plain_version(version: &str) -> bool {
    (1..=64).contains(&version.len())
        && !version.starts_with('.')
        && version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".+-".contains(&byte))
}

fn plain_relative(path: &str) -> bool {
    let path = Path::new(path);
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
}

fn fixed_argument(argument: &str) -> bool {
    !argument.chars().any(char::is_control)
        && !argument
            .split_whitespace()
            .any(|word| word == "sudo" || word == "su")
}

/// The plan of `recipe` below `programs`, or `None` for a recipe that breaks BOT-061 or BOT-063.
#[must_use]
pub fn plan(recipe: Recipe, programs: &Path) -> Option<Plan> {
    let sound = recipe.source.starts_with("https://")
        && !recipe.source.contains(char::is_whitespace)
        && plain_version(recipe.version)
        && recipe
            .arguments
            .iter()
            .all(|argument| fixed_argument(argument))
        && plain_relative(recipe.binary);
    let folder = programs.join(recipe.program.as_str()).join(recipe.version);
    sound.then(|| Plan {
        recipe,
        binary: folder.join(recipe.binary),
        folder,
    })
}

/// Whether the file `binary` has the SHA-256 `sha256`. It reads the file in parts, so a large
/// program never sits in memory at once; a file that cannot be read does not match.
#[must_use]
pub fn pinned(binary: &Path, sha256: &[u8; 32]) -> bool {
    let digest = || -> io::Result<[u8; 32]> {
        let mut file = std::fs::File::open(binary)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0_u8; 64 * 1024];
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 {
                return Ok(hasher.finalize().into());
            }
            hasher.update(&buffer[..read]);
        }
    };
    digest().is_ok_and(|found| &found == sha256)
}
