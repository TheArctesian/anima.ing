//! BI12: the native npm packages of the two catalog entries for a hosted Linux `x86_64` runner.
//! These pins cover the registry archive AND the executable. They never authorize a shell
//! installer or change the desktop checks. Verified 2026-12-12 against npm registry signatures.

use super::{CLAUDE_CODE, CODEX, Recipe};

/// Immutable inputs to the private deployer. The executable is relative to the version folder.
pub struct Package {
    pub agent: Recipe,
    pub source: &'static str,
    pub sha256: [u8; 32],
    pub version: &'static str,
    pub binary: &'static str,
    pub binary_sha256: [u8; 32],
    pub environment: &'static [(&'static str, &'static str)],
}

pub const CLAUDE_CODE_LINUX_X64: Package = Package {
    agent: CLAUDE_CODE,
    source: "https://registry.npmjs.org/@anthropic-ai/claude-code-linux-x64/-/claude-code-linux-x64-2.1.346.tgz",
    sha256: [
        153, 19, 2, 87, 35, 36, 102, 245, 248, 143, 7, 137, 89, 191, 97, 199, 227, 55, 227, 32, 12,
        60, 193, 183, 85, 47, 112, 128, 42, 23, 189, 154,
    ],
    version: "2.1.346",
    binary: "claude",
    binary_sha256: [
        183, 109, 251, 237, 27, 115, 117, 26, 84, 133, 187, 141, 68, 234, 21, 50, 88, 84, 144, 154,
        200, 32, 16, 167, 113, 67, 182, 33, 12, 34, 13, 6,
    ],
    environment: &[("DISABLE_AUTOUPDATER", "1")],
};

pub const CODEX_LINUX_X64: Package = Package {
    agent: CODEX,
    source: "https://registry.npmjs.org/@openai/codex/-/codex-0.177.4-linux-x64.tgz",
    sha256: [
        89, 225, 163, 156, 38, 254, 250, 121, 220, 117, 122, 170, 160, 189, 203, 84, 22, 214, 139,
        12, 178, 127, 15, 129, 11, 99, 246, 83, 195, 112, 145, 130,
    ],
    version: "0.177.4",
    binary: "bin/codex",
    binary_sha256: [
        58, 6, 219, 167, 29, 235, 238, 142, 34, 74, 36, 86, 118, 125, 242, 0, 129, 185, 68, 120,
        234, 229, 52, 26, 240, 90, 139, 165, 241, 50, 136, 95,
    ],
    environment: &[("CODEX_MANAGED_BY_NPM", "1")],
};

/// Native private installs. Registry P-256 signatures and SHA-512 integrity
/// checked 2026-12-17 before pinning the archive and extracted file digests. The workspace image of
/// Anima OS (`os/images/workspace-image.nix`) installs the Linux entries of this list too.
pub const NATIVE: &str = include_str!("packages/native.json");
