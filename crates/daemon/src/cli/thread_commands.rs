//! Local thread runner and holder entry points.
use std::process::ExitCode;

#[cfg(unix)]
use super::{failure, stop};

#[cfg(unix)]
pub(super) async fn threads(daemon_dir: std::path::PathBuf) -> ExitCode {
    use anima_daemon::threads::runner;
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => return failure(&error),
    };
    let daemon = runner::login::of_the_daemon();
    match Box::pin(runner::run(&daemon_dir, &program, daemon, stop())).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failure(&error),
    }
}

#[cfg(unix)]
pub(super) fn serves_a_person(daemon_dir: &std::path::Path) -> bool {
    anima_daemon::threads::runner::serves_a_person(daemon_dir)
}

#[cfg(windows)]
pub(super) fn serves_a_person(dir: &std::path::Path) -> bool {
    anima_daemon::remote_code::personal(dir)
}
#[cfg(windows)]
pub(super) async fn threads(dir: std::path::PathBuf) -> ExitCode {
    anima_daemon::remote_code::run(dir).await
}
