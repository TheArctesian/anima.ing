//! The switch "Manage applications" of this computer (task H32, HOST-027): the app asks the
//! daemon's copy in `~/.local/bin`, which runs its fixed commands as root after the password in the
//! window of the system (`anima-daemon applications on --dialog`). Linux and macOS: the applications
//! program runs there, on a Mac as the user who owns the engine (R-799). The page gets one fixed word, never a path or the daemon's own text (LOG-007).

use std::{path::Path, time::Duration};

use tauri::{Runtime, State, Webview};
use tauri_plugin_log::log;

use super::{
    DaemonError, Installing, from_main, home_folder, placement,
    run::{self, Run, RunError},
};

const STATE_ARGS: [&str; 2] = ["applications", "state"];
const STATE_DEADLINE: Duration = Duration::from_secs(10);
/// The daemon waits 40 minutes for its root shell when it installs Docker; the rest is margin.
const TURN_DEADLINE: Duration = Duration::from_mins(41);
const LONGEST: u64 = 64;

/// The words of `applications state`.
const STATES: [&str; 2] = ["on", "off"];
/// The words of `applications on --dialog` and `off --dialog`.
const ANSWERS: [&str; 13] = [
    "on",
    "off",
    "already-on",
    "already-off",
    "declined",
    "no-engine",
    "no-docker",
    "not-beside",
    "root",
    "docker-right",
    "no-dialog",
    "timed-out",
    "failed",
];
/// No copy of the daemon is in `~/.local/bin`.
const NO_DAEMON: &str = "no-daemon";
/// The copy has no command `applications`: an update of the daemon brings it.
const OLD_DAEMON: &str = "old-daemon";

/// The word of a daemon's answer when it is one of `known`.
fn word(answer: &[u8], known: &[&'static str]) -> Option<&'static str> {
    let text = std::str::from_utf8(answer).ok()?.trim();
    known.iter().copied().find(|word| *word == text)
}

fn ask(
    args: &[&str],
    deadline: Duration,
    known: &[&'static str],
    stop: &std::sync::atomic::AtomicBool,
) -> Result<&'static str, DaemonError> {
    let home = home_folder()?;
    let program = placement::destination(&home);
    if !program.is_file() {
        return Ok(NO_DAEMON);
    }
    let env = run::daemon_env(&home, |name| std::env::var_os(name));
    let asked = Run {
        program: Path::new(&program),
        args,
        input: None,
        env: &env,
        deadline,
        stop,
    };
    match run::output(&asked, LONGEST) {
        Ok(answer) => Ok(word(&answer, known).unwrap_or(OLD_DAEMON)),
        Err(RunError::Failed) => Ok(OLD_DAEMON),
        Err(RunError::TimedOut) => Err(DaemonError::TimedOut),
        Err(_) => Err(DaemonError::Failed),
    }
}

/// `on`, `off`, `no-daemon` or `old-daemon`.
#[tauri::command]
pub async fn daemon_applications_state<R: Runtime>(
    webview: Webview<R>,
) -> Result<&'static str, DaemonError> {
    from_main(webview.label())?;
    if !cfg!(any(target_os = "linux", target_os = "macos")) {
        return Err(DaemonError::Unavailable);
    }
    let work = || {
        let stop = std::sync::atomic::AtomicBool::new(false);
        ask(&STATE_ARGS, STATE_DEADLINE, &STATES, &stop)
    };
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or(Err(DaemonError::Failed))
}

/// Sets "Manage applications" on or off; one word of `anima-daemon applications`, or `no-daemon`
/// or `old-daemon`. It holds the claim of the setup of hosting, so the daemon can still be
/// updated or removed while the password window waits or Docker installs: root checks the files
/// that it copied against the ones that the daemon read before the question.
#[tauri::command]
pub async fn daemon_applications_turn<R: Runtime>(
    webview: Webview<R>,
    installing: State<'_, Installing>,
    on: bool,
) -> Result<&'static str, DaemonError> {
    from_main(webview.label())?;
    if !cfg!(any(target_os = "linux", target_os = "macos")) {
        return Err(DaemonError::Unavailable);
    }
    let claim = installing.claim_hosting()?;
    let args = ["applications", if on { "on" } else { "off" }, "--dialog"];
    let work = move || ask(&args, TURN_DEADLINE, &ANSWERS, &claim.stop);
    let result = tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or(Err(DaemonError::Failed));
    match result {
        Ok(answer) => log::info!("Manage applications, asked to turn on {on}: {answer}"),
        Err(error) => log::warn!("Manage applications did not change: {}", error.code()),
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{ANSWERS, STATES, word};

    #[test]
    fn h32_only_a_known_word_of_the_daemon_reaches_the_page() {
        assert_eq!(word(b"on\n", &STATES), Some("on"));
        assert_eq!(word(b"docker-right\n", &ANSWERS), Some("docker-right"));
        assert_eq!(word(b"already-on", &STATES), None);
        assert_eq!(word(b"/home/someone/.local/bin\n", &ANSWERS), None);
        assert_eq!(word(&[0xff, b'o', b'n'], &STATES), None);
    }
}
