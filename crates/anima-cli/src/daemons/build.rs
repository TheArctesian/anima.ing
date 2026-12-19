//! The words for a daemon's build: its version, commit, architecture and how it is replaced
//! (R-897, ROL-051, K8 Section 8.4). Pure: each command passes the fields of its own document.

use crate::output::{Cell, Table, Tone};

/// The fields of a K1 `DaemonBuild`, with the updater as its K1 name.
pub struct Build<'a> {
    pub version_known: bool,
    pub commit: Option<&'a str>,
    pub architecture: &'a str,
    pub updater: String,
}

/// Adds the rows of a daemon's build to `table`: `version` and `build` as its last batch gave
/// them. A daemon older than R-897 has no build; it has no update function either (ROL-044).
pub fn rows(table: &mut Table, version: Option<&str>, build: Option<&Build<'_>>) {
    table.pair("Daemon version", version_cell(version, build));
    if let Some(build) = build {
        table.pair(
            "Daemon commit",
            build
                .commit
                .map_or_else(|| Cell::toned("unknown", Tone::Muted), Cell::from),
        );
        table.pair("Daemon architecture", build.architecture);
    }
    table.pair(
        "Daemon updates",
        updates_cell(build.map_or("NONE", |b| b.updater.as_str())),
    );
}

fn version_cell(version: Option<&str>, build: Option<&Build<'_>>) -> Cell {
    match (version, build) {
        (Some(version), _) => Cell::from(version),
        (None, Some(build)) if !build.version_known => {
            Cell::toned("unknown: built with no release version", Tone::Bad)
        }
        (None, _) => Cell::toned("not reported", Tone::Muted),
    }
}

/// The client's words for a K1 `DaemonUpdater` (K8 Section 8.4).
#[must_use]
pub fn updates_words(updater: &str) -> &'static str {
    match updater {
        "UNIT" => "can update itself",
        "ANIMA_OS" => "Updated with Anima OS",
        _ => "Needs a manual installation",
    }
}

fn updates_cell(updater: &str) -> Cell {
    let tone = match updater {
        "UNIT" => Tone::Good,
        "ANIMA_OS" => Tone::Muted,
        _ => Tone::Bad,
    };
    Cell::toned(updates_words(updater), tone)
}
