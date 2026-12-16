//! Signed native packages for the hosted runner (BI12). The privileged deployer installs
//! the archives; the supervisor only accepts a known, preinstalled executable.

use anima_runner_channel::message::Program;
use daemon_core::agents::packages::{CLAUDE_CODE_LINUX_X64, CODEX_LINUX_X64, Package};
use serde_json::{Value, json};
use std::{os::unix::fs::PermissionsExt as _, path::Path};

use super::{CATALOGUE, Recipe, pinned, plan};
use crate::place::hex;

const fn package(program: Program, pin: &Package) -> Recipe {
    Recipe {
        program,
        source: pin.source,
        sha256: pin.sha256,
        version: pin.version,
        arguments: &[],
        binary: pin.binary,
        binary_sha256: pin.binary_sha256,
        environment: pin.environment,
    }
}

pub const LINUX_X64: &[Recipe] = &[
    package(Program::ClaudeCode, &CLAUDE_CODE_LINUX_X64),
    package(Program::Codex, &CODEX_LINUX_X64),
];

/// Machine-readable manifest; downloading and extracting an archive is never a supervisor task.
#[must_use]
pub fn manifest() -> Vec<Value> {
    LINUX_X64
        .iter()
        .map(|r| {
            json!({
                "program":r.program.as_str(), "version":r.version, "source":r.source,
                "sha256":hex(&r.sha256), "binary":r.binary, "binary_sha256":hex(&r.binary_sha256)
            })
        })
        .collect()
}

/// Only verified, configured executables may be advertised by a hosted runner.
#[must_use]
pub fn selected(setting: Option<&str>, data: &Path) -> Option<&'static [Recipe]> {
    match setting {
        None => Some(CATALOGUE),
        Some("linux-x64")
            if cfg!(all(target_os = "linux", target_arch = "x86_64"))
                && verified(LINUX_X64, &data.join("programs")) =>
        {
            Some(LINUX_X64)
        }
        _ => None,
    }
}

fn verified(recipes: &[Recipe], root: &Path) -> bool {
    recipes.iter().all(|r| {
        plan(*r, root).is_some_and(|p| {
            p.binary.canonicalize().is_ok_and(|path| path == p.binary)
                && std::fs::symlink_metadata(&p.binary)
                    .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o023 == 0o001)
                && pinned(&p.binary, &r.binary_sha256)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daemon_core::inventory::ToolName;
    use sha2::{Digest as _, Sha256};

    #[test]
    fn hosted_packages_correspond_to_the_two_catalog_entries() {
        assert_eq!(CLAUDE_CODE_LINUX_X64.agent.tool, ToolName::Claude);
        assert_eq!(CODEX_LINUX_X64.agent.tool, ToolName::Codex);
        let rows = manifest();
        assert_eq!(rows.len(), 2);
        for (row, program) in rows.iter().zip(Program::ALL) {
            assert_eq!(row["program"], program.as_str());
            for key in ["sha256", "binary_sha256"] {
                assert!(
                    row[key]
                        .as_str()
                        .and_then(crate::install::parse_sha256)
                        .is_some()
                );
            }
            assert_ne!(row["sha256"], row["binary_sha256"]);
        }
    }

    #[test]
    fn changed_missing_or_linked_files_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        assert_eq!(selected(None, &root), Some(CATALOGUE));
        assert_eq!(selected(Some("linux-x64"), &root), None);
        assert_eq!(selected(Some("other"), &root), None);
        let mut recipe = LINUX_X64[0];
        recipe.binary_sha256 = Sha256::digest(b"trusted").into();
        let p = plan(recipe, &root).unwrap();
        std::fs::create_dir_all(&p.folder).unwrap();
        std::fs::write(&p.binary, b"trusted").unwrap();
        std::fs::set_permissions(&p.binary, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!verified(&[recipe], &root));
        std::fs::set_permissions(&p.binary, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(verified(&[recipe], &root));
        let other = root.join("other");
        std::fs::rename(&p.binary, &other).unwrap();
        std::os::unix::fs::symlink(&other, &p.binary).unwrap();
        assert!(!verified(&[recipe], &root));
        std::fs::remove_file(&p.binary).unwrap();
        std::fs::write(&p.binary, b"changed").unwrap();
        std::fs::set_permissions(&p.binary, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!verified(&[recipe], &root));
    }
}
