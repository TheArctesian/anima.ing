//! Restart ladder for one hosted application.
//!
//! Layer 1 is the Docker restart policy already recorded for the application and the
//! health wait of HOST-033. Layer 2 keeps the downtime threshold and does not move the
//! workload (ETH-004, phase 5B).

use crate::Health;
use crate::configuration::Mode;

/// Platform default: 15 minutes of continuous downtime.
pub const DOWNTIME_DEFAULT_SECONDS: u64 = 15 * 60;

/// The only minimum for a per-app override.
///
/// The founder called 15 minutes the floor and also described on-demand applications
/// that need seconds. This task does not decide that floor. Change this constant when
/// the floor is decided.
pub const DOWNTIME_MINIMUM_SECONDS: u64 = 1;

/// The longest override the ladder accepts. A longer value reads as the default.
pub const DOWNTIME_MAXIMUM_SECONDS: u64 = 24 * 60 * 60;

/// One way a workload can leave a failed machine. Only health-check restart is wired.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FailoverMethod {
    /// Observe health on this machine. Docker handles exits under each service policy.
    HealthCheckRestart,
    /// A second server stays ready. Not wired.
    HotStandby,
    /// Several copies serve together. Not wired.
    ActiveActive,
    /// A snapshot of a stateful application is restored elsewhere. Not wired.
    SnapshotRestore,
    /// A heartbeat outside Anima notices a silent machine. Not wired.
    ExternalWatchdog,
}

/// One row of the failover catalogue.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailoverReference {
    /// The method.
    pub method: FailoverMethod,
    /// One line: when to use it.
    pub summary: &'static str,
    /// Whether this build acts on the method.
    pub wired: bool,
}

/// What Layer 1 and Layer 2 do with the workload. Neither rolls back nor moves it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LadderAction {
    /// At least one recorded service policy allows restart on exit. Missing evidence also yields false.
    pub supervisor_restarts_exit: bool,
    /// HOST-033 shows health and does not restore earlier images.
    pub rolls_back: bool,
    /// Layer 2 does not start the workload on another machine.
    pub moves_workload: bool,
}

/// What the agent, the command and the MCP tool read for one application.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestartLadder {
    /// The per-app override, when it is inside the minimum and the maximum.
    pub downtime_override_seconds: Option<u64>,
    /// The override when set, otherwise [`DOWNTIME_DEFAULT_SECONDS`].
    pub downtime_threshold_seconds: u64,
    /// True when no accepted override is set.
    pub downtime_threshold_is_default: bool,
    /// The supported method, independent of whether an applicable policy was recorded.
    pub active_failover: FailoverMethod,
    /// Restart, rollback and move.
    pub action: LadderAction,
    /// The five methods. One is wired.
    pub methods: &'static [FailoverReference],
}

const METHODS: &[FailoverReference] = &[
    FailoverReference {
        method: FailoverMethod::HealthCheckRestart,
        summary: "Docker may restart an exited container under its service policy. Health status alone does not trigger a restart. The downtime threshold is informational.",
        wired: true,
    },
    FailoverReference {
        method: FailoverMethod::HotStandby,
        summary: "Keep a second server ready and switch only when this application opts in.",
        wired: false,
    },
    FailoverReference {
        method: FailoverMethod::ActiveActive,
        summary: "Run copies together and balance traffic or fail over by DNS.",
        wired: false,
    },
    FailoverReference {
        method: FailoverMethod::SnapshotRestore,
        summary: "Restore a snapshot of a stateful application onto another machine.",
        wired: false,
    },
    FailoverReference {
        method: FailoverMethod::ExternalWatchdog,
        summary: "Let a heartbeat outside Anima restart or page when this machine is silent.",
        wired: false,
    },
];

/// Whether this declaration allows Docker to restart a container after an exit.
#[must_use]
pub const fn restarts_exit(mode: Mode) -> bool {
    matches!(mode, Mode::Always | Mode::UnlessStopped | Mode::OnFailure)
}

/// The effective ladder. An override outside the minimum or the maximum is absent.
#[must_use]
pub fn ladder(per_app: Option<u64>, supervisor_restarts_exit: bool) -> RestartLadder {
    let accepted = per_app
        .filter(|seconds| (DOWNTIME_MINIMUM_SECONDS..=DOWNTIME_MAXIMUM_SECONDS).contains(seconds));
    RestartLadder {
        downtime_override_seconds: accepted,
        downtime_threshold_seconds: accepted.unwrap_or(DOWNTIME_DEFAULT_SECONDS),
        downtime_threshold_is_default: accepted.is_none(),
        active_failover: FailoverMethod::HealthCheckRestart,
        action: LadderAction {
            supervisor_restarts_exit,
            rolls_back: false,
            moves_workload: false,
        },
        methods: METHODS,
    }
}

/// HOST-033 returns the same health. The ladder does not roll back or move the workload.
#[must_use]
pub fn held(health: Health) -> Health {
    let reading = ladder(None, false);
    if reading.action.moves_workload || reading.action.rolls_back {
        Health::NotWaited
    } else {
        health
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DOWNTIME_DEFAULT_SECONDS, DOWNTIME_MAXIMUM_SECONDS, DOWNTIME_MINIMUM_SECONDS,
        FailoverMethod, Health, Mode, held, ladder, restarts_exit,
    };

    #[test]
    fn the_default_is_fifteen_minutes_and_an_override_replaces_it() {
        let platform = ladder(None, false);
        assert_eq!(
            platform.downtime_threshold_seconds,
            DOWNTIME_DEFAULT_SECONDS
        );
        assert!(platform.downtime_threshold_is_default);
        assert_eq!(platform.downtime_override_seconds, None);

        let jellyfin = ladder(Some(30), false);
        assert_eq!(jellyfin.downtime_override_seconds, Some(30));
        assert_eq!(jellyfin.downtime_threshold_seconds, 30);
        assert!(!jellyfin.downtime_threshold_is_default);

        let explicit_default = ladder(Some(DOWNTIME_DEFAULT_SECONDS), true);
        assert!(!explicit_default.downtime_threshold_is_default);
        assert!(explicit_default.action.supervisor_restarts_exit);
    }

    #[test]
    fn an_override_outside_the_minimum_or_the_maximum_reads_as_the_default() {
        for seconds in [0, DOWNTIME_MAXIMUM_SECONDS + 1] {
            let reading = ladder(Some(seconds), false);
            assert_eq!(reading.downtime_override_seconds, None, "{seconds}");
            assert_eq!(reading.downtime_threshold_seconds, DOWNTIME_DEFAULT_SECONDS);
            assert!(reading.downtime_threshold_is_default);
        }
        let floor = ladder(Some(DOWNTIME_MINIMUM_SECONDS), false);
        assert_eq!(floor.downtime_threshold_seconds, DOWNTIME_MINIMUM_SECONDS);
        let ceiling = ladder(Some(DOWNTIME_MAXIMUM_SECONDS), false);
        assert_eq!(ceiling.downtime_threshold_seconds, DOWNTIME_MAXIMUM_SECONDS);
    }

    #[test]
    fn only_health_check_restart_is_wired_and_layer_two_does_not_move() {
        let reading = ladder(Some(30), true);
        assert_eq!(reading.active_failover, FailoverMethod::HealthCheckRestart);
        assert!(!reading.action.rolls_back);
        assert!(!reading.action.moves_workload);
        assert_eq!(reading.methods.len(), 5);
        assert_eq!(
            reading
                .methods
                .iter()
                .filter(|method| method.wired)
                .map(|method| method.method)
                .collect::<Vec<_>>(),
            vec![FailoverMethod::HealthCheckRestart]
        );
        assert!(restarts_exit(Mode::UnlessStopped));
        assert!(restarts_exit(Mode::Always));
        assert!(restarts_exit(Mode::OnFailure));
        assert!(!restarts_exit(Mode::No));
        assert_eq!(held(Health::Unhealthy), Health::Unhealthy);
        assert_eq!(held(Health::Healthy), Health::Healthy);
    }
}
