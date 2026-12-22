//! Proposes newer pinned versions of the entries of the catalogue (HOST-067, task H318). It reads
//! the registries with no account and no pull, runs no code of a recipe and starts no container.
//! `--list` prints the proposals as JSON and writes nothing. `--write --entry <id>` changes the
//! files of that one entry and `pins.json`, and prints what it wrote. Nothing merges by itself.

mod registry;

use std::{env, path::PathBuf, process::ExitCode};

use catalogue::proposals::{self, CommandError, Options, Request};

const USAGE: &str = "usage: propose --list [--entry <id>] [--major] [--catalogue <folder>]
       propose --write --entry <id> [--major] [--catalogue <folder>]";

#[derive(Debug, thiserror::Error)]
enum ProposeError {
    #[error("{USAGE}")]
    Usage,
    #[error(transparent)]
    Command(#[from] CommandError),
    #[error(transparent)]
    Setup(#[from] registry::SetupError),
}

#[derive(Debug, Default)]
struct Arguments {
    list: bool,
    write: bool,
    major: bool,
    entry: Option<String>,
    /// The folder of the crate, with `entries/`, `linuxserver/pins.json` and `holds.json`.
    catalogue: Option<PathBuf>,
}

fn arguments(given: &[String]) -> Result<Arguments, ProposeError> {
    let mut arguments = Arguments::default();
    let mut given = given.iter().skip(1);
    while let Some(argument) = given.next() {
        match argument.as_str() {
            "--list" => arguments.list = true,
            "--write" => arguments.write = true,
            "--major" => arguments.major = true,
            "--entry" => arguments.entry = Some(given.next().ok_or(ProposeError::Usage)?.clone()),
            "--catalogue" => {
                arguments.catalogue = Some(given.next().ok_or(ProposeError::Usage)?.into());
            }
            _ => return Err(ProposeError::Usage),
        }
    }
    if arguments.list == arguments.write || (arguments.write && arguments.entry.is_none()) {
        return Err(ProposeError::Usage);
    }
    Ok(arguments)
}

fn run(given: &[String]) -> Result<String, ProposeError> {
    let arguments = arguments(given)?;
    let folder =
        (arguments.catalogue.clone()).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let request = Request {
        entry: arguments.entry.as_deref(),
        options: Options {
            major: arguments.major,
        },
    };
    let mut network = registry::Network::new()?;
    let text = if arguments.write {
        let today = chrono::Utc::now().date_naive().to_string();
        let written = proposals::write(&folder, request, &mut network, &today)?;
        serde_json::to_string_pretty(&written)
    } else {
        serde_json::to_string_pretty(&proposals::list(&folder, request, &mut network)?)
    };
    Ok(text.expect("a report of texts, numbers and lists is JSON") + "\n")
}

fn main() -> ExitCode {
    let given: Vec<String> = env::args().collect();
    match run(&given) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("propose: {error}");
            ExitCode::FAILURE
        }
    }
}
