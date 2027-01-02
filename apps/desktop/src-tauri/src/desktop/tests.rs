//! Linux gates do not compile `desktop/windows.rs`, so this test keeps its command list in step with `desktop.rs` (WIN1).

use std::collections::BTreeSet;

const NOT_ON_WINDOWS: [(&str, &str); 23] = [
    (
        "daemon::enrollment::daemon_enrollment",
        "stores the preference in the private Unix daemon configuration directory (TH232)",
    ),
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
        "daemon::at_start::daemon_update_state",
        "tells the settings whether that update left an older daemon; module daemon::at_start is Unix only (HMD-055)",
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
        "model_chat::model_chat_models",
        "the model address uses same-user model runtimes on macOS and Linux",
    ),
    (
        "model_chat::model_chat_accounts",
        "Chat, which uses these models, runs on macOS and Linux",
    ),
    (
        "model_chat::model_chat_send",
        "the model address uses same-user model runtimes on macOS and Linux",
    ),
    (
        "model_chat::endpoints::model_chat_endpoints",
        "local model ports require same-user peer checks on macOS and Linux",
    ),
    (
        "model_chat::manage::model_chat_manage",
        "model management requires a verified local Ollama process on macOS or Linux",
    ),
    (
        "model_chat::model_chat_cancel",
        "the model address uses same-user model runtimes on macOS and Linux",
    ),
    (
        "agent_runner::agent_thread_notify",
        "tells the person that a thread of the runner needs them; module agent_runner is Unix only (THR-011)",
    ),
    (
        "this_machine::this_machine_addresses",
        "lists the interfaces of this computer with getifaddrs of nix, which is Unix only (TRL-033)",
    ),
    (
        "voice::commands::voice_read",
        "voice control hears on a Mac only (VOC-041)",
    ),
    (
        "voice::commands::voice_microphone_ask",
        "voice control hears on a Mac only (VOC-041)",
    ),
    (
        "voice::commands::voice_speech_on",
        "voice control hears on a Mac only (VOC-041)",
    ),
    (
        "voice::commands::voice_talk",
        "voice control hears on a Mac only (VOC-041)",
    ),
    (
        "voice::commands::voice_off",
        "voice control hears on a Mac only (VOC-041)",
    ),
    (
        "voice::commands::voice_settings_open",
        "voice control hears on a Mac only (VOC-041)",
    ),
];

const ONLY_ON_WINDOWS: [(&str, &str); 0] = [];

fn commands(source: &str) -> BTreeSet<&str> {
    let start = source.find("generate_handler![").expect("a command list");
    // One command on each line, some with the attribute of their system on the line before.
    source[start..]
        .lines()
        .skip(1)
        .map(str::trim)
        .take_while(|line| !line.starts_with(']'))
        .filter(|line| !line.is_empty() && !line.starts_with("#[") && !line.starts_with("//"))
        .map(|line| line.trim_end_matches(','))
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
