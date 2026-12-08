//! The private, scoped MCP transport for fresh local Codex roots (TH82, THR-127).

mod broker;
mod operation;
mod report_words;
mod stdio;

pub(super) use broker::{Broker, Request};
pub(super) use operation::Operation;
pub(super) use report_words::ReportWords;
pub use stdio::run;

use std::{path::Path, time::Duration};

const FOLDER: &str = "tree-credentials";
const SOCKET: &str = "tree.sock";
const TOKEN_BYTES: usize = 32;
const REQUEST_TIME: Duration = Duration::from_secs(3);

fn socket(dir: &Path) -> std::path::PathBuf {
    dir.join(SOCKET)
}
