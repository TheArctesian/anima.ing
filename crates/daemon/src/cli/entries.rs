//! Entries of the binary beside the operator commands: the internal ones that the daemon or the
//! app starts, and the screen-sharing switch (LVS-W4).

use std::process::ExitCode;

/// The entries that the daemon or the app starts, not the operator.
#[cfg_attr(
    windows,
    expect(unused_variables, reason = "both internal entries are Unix only")
)]
#[cfg_attr(
    not(target_os = "linux"),
    expect(
        clippy::unused_async,
        reason = "only the Linux screen-sharing host awaits a result; main awaits the dispatcher on every platform"
    )
)]
pub async fn internal(args: &[String]) -> Option<ExitCode> {
    let (first, rest) = args.split_first()?;
    match first.as_str() {
        #[cfg(unix)]
        "local-terminal-helper" => Some(anima_daemon::threads::local_terminal::helper(rest)),
        #[cfg(target_os = "linux")]
        "screen-sharing-host" => Some(anima_daemon::screen_sharing::wayvnc::run(rest).await),
        _ => None,
    }
}

/// `anima-daemon screen-sharing <on | off | state>`: one line on standard output (LVS-W4).
#[cfg(target_os = "linux")]
pub async fn screen_sharing(turn: anima_daemon::screen_sharing::switch::Turn) -> ExitCode {
    let env = |name: &str| std::env::var(name).ok();
    match anima_daemon::screen_sharing::switch::turn(turn, env).await {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// HMD-055 parses stdout as a single version line. Send the optional revision to stderr.
pub fn version() -> ExitCode {
    println!("{}", anima_daemon::cli::version_line());
    if let Some(revision) = option_env!("ANIMA_DAEMON_COMMIT") {
        eprintln!("source revision {revision}");
    }
    ExitCode::SUCCESS
}
