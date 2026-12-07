//! UDOC-021, UDOC-023 to UDOC-025: the page `docs/user/reference/cli.md` is generated from
//! `Cli::command()`, with the text of each `///` comment. Nobody edits it by hand.

mod page;

use std::path::{Path, PathBuf};

use anima_cli::cli::Cli;
use clap::CommandFactory as _;

use page::{Visible, visible};

/// Set to any value, the test writes the page again in place of comparing it.
const WRITE: &str = "ANIMA_WRITE_REFERENCE";

fn reference_page() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/user/reference/cli.md")
}

fn built() -> clap::Command {
    let mut command = Cli::command();
    command.build();
    command
}

/// The page describes the macOS and Linux builds: a Windows build has other commands (UDOC-024).
#[cfg(unix)]
#[test]
fn udoc_023_the_cli_reference_is_what_anima_gives() {
    let generated = page::render(&built());
    let path = reference_page();
    if std::env::var_os(WRITE).is_some() {
        std::fs::write(&path, &generated).expect("the reference page is written");
        return;
    }
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    let first = current
        .lines()
        .zip(generated.lines())
        .position(|(old, new)| old != new)
        .unwrap_or_else(|| current.lines().count().min(generated.lines().count()));
    assert!(
        current == generated,
        "docs/user/reference/cli.md is not what `anima` gives (first difference at line {}): \
         run `{WRITE}=1 cargo test -p anima-cli --test it reference::`",
        first + 1
    );
}

fn commands_without_help(command: &clap::Command) -> Vec<String> {
    visible(command)
        .into_iter()
        .filter(|Visible { command, .. }| {
            command.get_about().is_none() && command.get_long_about().is_none()
        })
        .map(|Visible { path, .. }| path)
        .collect()
}

#[test]
fn udoc_025_each_visible_command_has_help_text() {
    let missing = commands_without_help(&built());
    assert!(
        missing.is_empty(),
        "commands with no help text (write a `///` comment): {missing:?}"
    );
}
