//! Entries of the binary beside the operator commands: the internal ones that the daemon or the
//! app starts, and the screen-sharing switch (LVS-W4).

use std::io::IsTerminal as _;
use std::process::ExitCode;

use anima_daemon::config::home::Home;
use anima_daemon::keys::{self, store::KeyStore};
use anima_daemon::token_store::TokenStore;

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
        "hosting-worker" if rest.is_empty() => Some(anima_daemon::runtime::hosting_worker().await),
        #[cfg(target_os = "linux")]
        "screen-sharing-host" => Some(anima_daemon::screen_sharing::wayvnc::run(rest).await),
        _ => None,
    }
}

/// `anima-daemon hub`: the hub of the enrolment, for a setup that must not take the daemon of
/// another hub (HM-T70). A configuration without a token is what `uninstall` leaves.
pub fn hub(home: &Home) -> ExitCode {
    if !home.dir().exists() {
        return ExitCode::SUCCESS;
    }
    match home.read_config() {
        Ok(Some(config)) => {
            if !matches!(TokenStore::open(home).load(), Ok(None)) {
                println!("{}", config.hub.as_text());
            }
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(error) => crate::failure(&error),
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

/// `anima-daemon voice-models <on | again | off | show>`: its answer on standard output.
#[cfg(unix)]
pub fn voice_models(home: &Home, turn: &anima_daemon::model::voice::command::Turn) -> ExitCode {
    let env = |name: &str| std::env::var(name).ok();
    match anima_daemon::model::voice::command::run(home, turn, env) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// `anima-daemon key read <name>`: the value to standard output, never to a terminal.
pub fn key_read(name: &str, home: &Home) -> ExitCode {
    let mut out = std::io::stdout().lock();
    let to_terminal = out.is_terminal();
    let asked = (name, chrono::Utc::now());
    match keys::read(&KeyStore::open(home), asked, (&mut out, to_terminal)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => crate::failure(&error),
    }
}
