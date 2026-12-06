//! Linux gates do not compile `desktop/windows.rs`, so this test keeps its command list in step with `desktop.rs` (WIN1).

use std::collections::BTreeSet;

const NOT_ON_WINDOWS: &[(&str, &str)] = &[
    (
        "daemon::manage_applications::daemon_applications_state",
        "reads Manage applications of this computer; the applications program runs on Linux only (H32)",
    ),
    (
        "daemon::manage_applications::daemon_applications_turn",
        "sets Manage applications of this computer; the applications program runs on Linux only (H32)",
    ),
    (
        "agent_threads::watch::agent_threads_watch",
        "native session watching uses Unix file identity; Windows retains interval refresh (THR-058)",
    ),
    (
        "daemon::at_start::daemon_update_notice",
        "tells the page what the update of the daemon at the start did; module daemon::at_start is Unix only (HMD-055)",
    ),
    (
        "daemon::keychain::daemon_keychain_waits",
        "reads the mark of a daemon that waits in the macOS Keychain; module daemon::keychain is Unix only (R-322)",
    ),
    (
        "system_settings::sharing_settings_open",
        "opens the sharing settings of macOS or Linux; module system_settings is Unix only",
    ),
    (
        "agent_runner::agent_runner_call",
        "calls the thread runner of this computer over its Unix socket; module agent_runner is Unix only (THR-011)",
    ),
    (
        "agent_runner::agent_runner_watch",
        "watches the thread runner of this computer over its Unix socket; module agent_runner is Unix only (THR-011)",
    ),
    (
        "web_view::local::capture::web_view_local_capture",
        "captures a local Code preview with the macOS WKWebView snapshot API (TH68)",
    ),
    (
        "web_view::local::element::web_view_local_element",
        "selects a local Code preview region in the macOS WKWebView isolated content world (TH68)",
    ),
    (
        "dictation::code_dictation",
        "Code dictation uses macOS Speech and an on-device microphone session (TH69)",
    ),
    (
        "model_chat::model_chat_models",
        "the model address uses same-user model runtimes on macOS and Linux",
    ),
    (
        "model_chat::model_chat_send",
        "the model address uses same-user model runtimes on macOS and Linux",
    ),
    (
        "model_chat::model_chat_cancel",
        "the model address uses same-user model runtimes on macOS and Linux",
    ),
    (
        "agent_runner::agent_thread_notify",
        "tells the person that a thread of the runner needs them; module agent_runner is Unix only (THR-011)",
    ),
];

const ONLY_ON_WINDOWS: [(&str, &str); 0] = [];

fn commands(source: &str) -> BTreeSet<&str> {
    let start = source.find("generate_handler![").expect("a command list");
    source[start..]
        .lines()
        .skip(1)
        .map(str::trim)
        .take_while(|line| *line != "]")
        .filter(|line| !line.starts_with("#["))
        .filter_map(|line| line.strip_suffix(','))
        .collect()
}

#[test]
fn win1_windows_registers_each_desktop_command_but_the_named_exceptions() {
    let desktop = commands(include_str!("../desktop.rs"));
    let windows = commands(include_str!("windows.rs"));
    let missing: Vec<_> = desktop
        .difference(&windows)
        .filter(|path| !NOT_ON_WINDOWS.iter().any(|(name, _)| name == *path))
        .collect();
    let extra: Vec<_> = windows
        .difference(&desktop)
        .filter(|path| !ONLY_ON_WINDOWS.iter().any(|(name, _)| name == *path))
        .collect();
    assert!(
        missing.is_empty(),
        "register these in desktop/windows.rs, or name them in NOT_ON_WINDOWS with the reason: {missing:?}"
    );
    assert!(
        extra.is_empty(),
        "register these in desktop.rs, or name them in ONLY_ON_WINDOWS with the reason: {extra:?}"
    );
}
