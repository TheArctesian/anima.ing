//! Start the daemon and its per-user runner, and handle process shutdown.

use std::path::PathBuf;
use std::process::ExitCode;

use anima_daemon::config::home::Home;
#[cfg(unix)]
use anima_daemon::units;
use anima_daemon::{report, runtime};

use super::thread_commands::{serves_a_person, threads};
use super::{failure, stop};

/// The system unit and a hosted hub start no agent (THR-128).
pub(super) async fn run(home: &Home, hosted_hub: Option<PathBuf>) -> ExitCode {
    // SF-259: a newer unit restarts this daemon here. The daemon of a hosted hub has no unit.
    #[cfg(unix)]
    if hosted_hub.is_none() {
        units::refresh::at_start(home);
    }
    let runner = (hosted_hub.is_none() && serves_a_person(home.dir()))
        .then(|| tokio::spawn(threads(home.dir().to_owned())));
    let outcome = match runtime::run(home, hosted_hub, stop()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            report::run_ended(&error);
            failure(&error)
        }
    };
    if let Some(runner) = runner {
        runner.abort();
    }
    outcome
}
