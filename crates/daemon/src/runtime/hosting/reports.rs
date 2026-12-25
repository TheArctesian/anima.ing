//! The wire states of a host action, with no isolated job resources.
use anima_applications_wire::Health;
use daemon_core::wire::{
    ApplicationHealth, Cleanup, DaemonToken, Held, Removed, Reported, StopReason, WorkReport,
    WorkResult, WorkState,
};

use crate::hub::{
    HubClient,
    answer::{Answer, Cause},
};

pub(super) const fn phase(item: Held, state: WorkState) -> WorkReport {
    WorkReport {
        id: item.id,
        attempt: item.attempt,
        state,
        log: None,
        result: None,
        progress: None,
    }
}

pub(super) fn terminal(
    item: Held,
    state: WorkState,
    cause: Option<&str>,
    seconds: u64,
) -> WorkReport {
    let outcome = if state == WorkState::Done {
        "succeeded"
    } else {
        state.as_str()
    };
    WorkReport {
        result: Some(WorkResult {
            outcome: outcome.to_owned(),
            cause: cause.map(str::to_owned),
            seconds,
            health: None,
            removed: None,
            data_not_restored: None,
            admission: None,
            model: None,
            cleanup: Cleanup {
                isolation: "none".to_owned(),
                checkout: "none".to_owned(),
                secrets: "none".to_owned(),
                keychain: "none".to_owned(),
            },
        }),
        ..phase(item, state)
    }
}

pub(super) fn applied(item: Held, health: &Health, seconds: u64) -> WorkReport {
    let mut report = terminal(item, WorkState::Done, None, seconds);
    if let Some(result) = &mut report.result {
        result.health = Some(match health {
            Health::Healthy => ApplicationHealth::Healthy,
            Health::Unhealthy => ApplicationHealth::Unhealthy,
            Health::NoCheck => ApplicationHealth::NoCheck,
            Health::NotWaited => ApplicationHealth::NotWaited,
        });
    }
    report
}

/// The end of an `application_back`: its health, and whether a volume kept data of the newer
/// version (K10 Section 7).
pub(super) fn went_back(
    item: Held,
    (health, data_not_restored): (&Health, bool),
    seconds: u64,
) -> WorkReport {
    let mut report = applied(item, health, seconds);
    if let Some(result) = &mut report.result {
        result.data_not_restored = Some(data_not_restored);
    }
    report
}

pub(super) fn removed(item: Held, removed: Removed, seconds: u64) -> WorkReport {
    let mut report = terminal(item, WorkState::Done, None, seconds);
    if let Some(result) = &mut report.result {
        result.removed = Some(removed);
    }
    report
}

pub(super) fn stopped(item: Held, reason: StopReason, seconds: u64) -> WorkReport {
    let cause = (reason == StopReason::Expired).then_some("limit_seconds");
    terminal(item, WorkState::Stopped, cause, seconds)
}

pub(super) async fn send(
    hub: &HubClient,
    token: &DaemonToken,
    report: &WorkReport,
) -> Answer<Reported> {
    send_with_configuration(hub, token, (report, None)).await
}

pub(super) async fn send_with_configuration(
    hub: &HubClient,
    token: &DaemonToken,
    (report, configuration): (
        &WorkReport,
        Option<&daemon_core::wire::application_configuration::Projection>,
    ),
) -> Answer<Reported> {
    let Ok(mut body) = serde_json::to_value(report) else {
        return Answer::Failed(Cause::Unreadable);
    };
    if let Some(configuration) = configuration {
        let Ok(projection) = serde_json::to_value(configuration) else {
            return Answer::Failed(Cause::Unreadable);
        };
        body["applicationConfiguration"] = projection;
    }
    hub.report_work(token, &body).await
}

#[cfg(test)]
mod tests {
    use daemon_core::wire::{Freed, Held, Removed};
    use uuid::Uuid;

    #[test]
    fn h6_a_removal_reports_what_it_took_away_in_the_form_of_k10_section_7() {
        let held = Held {
            id: Uuid::now_v7(),
            attempt: 1,
        };
        let removed = Removed {
            containers: Freed { count: 2, bytes: 0 },
            images: Some(Freed { count: 1, bytes: 0 }),
            ..Removed::default()
        };
        let report = serde_json::to_value(super::removed(held, removed, 3)).unwrap();
        assert_eq!(report["state"], "done");
        assert_eq!(report["result"]["outcome"], "succeeded");
        assert_eq!(
            report["result"]["removed"],
            serde_json::json!({
                "containers": { "count": 2, "bytes": 0 },
                "networks": { "count": 0, "bytes": 0 },
                "images": { "count": 1, "bytes": 0 }
            })
        );
    }

    #[test]
    fn h19_a_way_back_reports_its_health_and_that_data_was_not_restored() {
        let held = Held {
            id: Uuid::now_v7(),
            attempt: 1,
        };
        let health = anima_applications_wire::Health::NoCheck;
        let report = serde_json::to_value(super::went_back(held, (&health, true), 20)).unwrap();
        assert_eq!(report["state"], "done");
        assert_eq!(report["result"]["health"], "no_check");
        assert_eq!(report["result"]["dataNotRestored"], true);
    }
}
