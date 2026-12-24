//! What a restart for an update stops on this computer, and whether the window is out of sight
//! (UPD-003, UPD-013, R-896). It reads the same states that `on_run_event` stops, so the banner and
//! the exit agree.

use std::sync::Arc;

use serde::Serialize;
use tauri::{Manager as _, Runtime, Webview};

use super::update::{UpdateError, blocking, from_main};
use crate::{builder, daemon, link, local_hub};

/// What the exit stops on this computer, from the states that `on_run_event` stops (UPD-013).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExitStop {
    /// A build step that runs; the exit cancels it (BLD-026).
    BuildStep,
    /// The device link that the app runs and no unit keeps with the app closed.
    DeviceLink,
    /// The system VPN of this computer through an exit; the window keeps it while it runs.
    VpnExit,
    /// The VPN exit that this computer shares with other devices, while they use it or its device
    /// link does not say (R-899). The exit stops the link of the app; the next start restarts a
    /// unit of the user on the new program.
    SharedExit,
    /// An install of the daemon that runs (MET-019, R-896).
    DaemonInstall,
    /// A remote desktop that this computer hosts.
    RemoteDesktop,
}

/// What the hub on this computer runs, asked of that hub itself (UPD-003, R-896).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum HubHere {
    /// No hub runs on this computer.
    Absent,
    #[serde(rename_all = "camelCase")]
    Runs { live_sessions: u32, builds: u32 },
    /// The hub did not answer: the restart may stop what it runs.
    Unknown,
}

impl HubHere {
    fn of(answer: Result<Option<local_hub::Busy>, local_hub::LocalHubError>) -> Self {
        match answer {
            Ok(None) => Self::Absent,
            Ok(Some(busy)) => Self::Runs {
                live_sessions: busy.live_sessions,
                builds: busy.builds,
            },
            Err(_) => Self::Unknown,
        }
    }
}

/// Whether the window is out of sight, what the restart for an update stops, and what the hub on
/// this computer runs (UPD-003, UPD-013).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestartFacts {
    hidden: bool,
    stops: Vec<ExitStop>,
    hub_here: HubHere,
}

/// Reads [`RestartFacts`]. A window state that the system does not give counts as shown.
#[tauri::command]
pub async fn update_restart_facts<R: Runtime>(
    webview: Webview<R>,
) -> Result<RestartFacts, UpdateError> {
    from_main(webview.label())?;
    let window = webview.window();
    let hidden = !window.is_visible().unwrap_or(true) || window.is_minimized().unwrap_or(false);
    // A read that did not end is not a count of none.
    let shares_exit = blocking(link::exit_peers)
        .await
        .is_none_or(link::ExitPeers::may_be_used);
    let stops = [
        (
            webview.state::<builder::Running>().busy(),
            ExitStop::BuildStep,
        ),
        (
            webview.state::<Arc<link::DeviceLink>>().ends_with_app(),
            ExitStop::DeviceLink,
        ),
        (
            webview.state::<link::exit::Exit>().active(),
            ExitStop::VpnExit,
        ),
        (shares_exit, ExitStop::SharedExit),
        (
            webview.state::<daemon::Installing>().busy(),
            ExitStop::DaemonInstall,
        ),
        (hosts_remote_desktop(), ExitStop::RemoteDesktop),
    ]
    .into_iter()
    .filter_map(|(stops, stop)| stops.then_some(stop))
    .collect();
    let hub_here = blocking(local_hub::busy)
        .await
        .map_or(HubHere::Unknown, HubHere::of);
    Ok(RestartFacts {
        hidden,
        stops,
        hub_here,
    })
}

/// The remote desktop that this computer hosts, which the exit closes.
#[cfg_attr(
    windows,
    expect(
        clippy::let_and_return,
        reason = "Windows hosts no remote desktop; the other systems add theirs to the value"
    )
)]
fn hosts_remote_desktop() -> bool {
    let hosts = false;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    let hosts = hosts || link::rdp::running();
    #[cfg(target_os = "linux")]
    let hosts = hosts || link::wayvnc::running();
    hosts
}

#[cfg(test)]
mod tests {
    use super::{ExitStop, HubHere};
    use crate::local_hub::{Busy, LocalHubError};

    #[test]
    fn upd_013_the_client_reads_each_stop_by_its_fixed_name() {
        let names = serde_json::to_string(&[
            ExitStop::BuildStep,
            ExitStop::DeviceLink,
            ExitStop::VpnExit,
            ExitStop::SharedExit,
            ExitStop::DaemonInstall,
            ExitStop::RemoteDesktop,
        ])
        .unwrap();
        assert_eq!(
            names,
            r#"["build-step","device-link","vpn-exit","shared-exit","daemon-install","remote-desktop"]"#
        );
    }

    #[test]
    fn upd_003_the_hub_here_is_absent_counted_or_unknown_and_never_guessed() {
        let shown = |answer| serde_json::to_string(&HubHere::of(answer)).unwrap();
        assert_eq!(shown(Ok(None)), r#"{"state":"absent"}"#);
        let busy = Busy {
            live_sessions: 2,
            builds: 1,
        };
        assert_eq!(
            shown(Ok(Some(busy))),
            r#"{"state":"runs","liveSessions":2,"builds":1}"#
        );
        for failed in [LocalHubError::Failed, LocalHubError::Busy] {
            assert_eq!(shown(Err(failed)), r#"{"state":"unknown"}"#);
        }
    }
}
