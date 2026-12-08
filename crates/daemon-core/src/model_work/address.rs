//! The local model-address list (model-request contract, Section 6).

use std::path::{Path, PathBuf};

pub const FILE: &str = "servers.json";
pub const DIRECTORY: &str = "model-address";
pub const VERSION: u8 = 1;
pub const MAX_BYTES: usize = 64 << 10;
pub const MAX_SERVERS: usize = 16;
pub const MAX_COPIES: usize = 64;

/// The checked path still needs a same-user, no-follow open. An explicit daemon home takes
/// precedence over the OS's per-user runtime directory.
#[must_use]
pub fn file(daemon_home: Option<&Path>, runtime_root: Option<&Path>) -> Option<PathBuf> {
    let (root, child) = match daemon_home {
        Some(root) => (root, Path::new("")),
        None => (runtime_root?, Path::new("anima-daemon")),
    };
    root.is_absolute()
        .then(|| root.join(child).join(DIRECTORY).join(FILE))
}
