//! The rules of the report of the Anima OS updater (R-905): what K1 serves of an accepted
//! `osUpdate` member, from when and until when a device is expected offline (AOS-046), when a
//! report adds an entry to the update history (AOS-034), and the releases of the fleet. Pure: the
//! hub's clock is a parameter (CQ-021).

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::BatchOsUpdate;

use super::model::{
    DeviceOsUpdate, OsRestartNotice, OsUnattended, OsUpdateOutcome, OsUpdateResult, OsUpdateWindow,
};

/// Three push intervals with no batch: the device is stale (MET-018). The stale mark of `metrics`
/// uses the same time; this domain cannot read it, because `metrics` writes the reports here.
const STALE_AFTER: TimeDelta = TimeDelta::seconds(30);

/// An entry that a report adds to the history of its device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewEntry {
    pub at: DateTime<Utc>,
    pub version: String,
    pub result: OsUpdateResult,
    pub previous: Option<String>,
}

/// What K1 serves of `report`, received at `received_at`. A time out of range, which the K8 check
/// refuses before a report is kept, leaves its member out.
#[must_use]
pub fn served(report: &BatchOsUpdate, received_at: DateTime<Utc>) -> DeviceOsUpdate {
    DeviceOsUpdate {
        release: report.release.clone(),
        staged: report.staged.clone(),
        channel: report.channel.map(Into::into),
        checked_at: report.checked_at.and_then(time),
        boot: report.boot.into(),
        hub_confirmed: report.hub_confirmed,
        last: report.last.as_ref().and_then(|last| {
            Some(OsUpdateOutcome {
                version: last.version.clone(),
                result: last.result.into(),
                at: time(last.at)?,
            })
        }),
        unattended: report.unattended.as_ref().map(|unattended| OsUnattended {
            enabled: unattended.enabled,
            window: unattended.window.as_ref().map(|window| OsUpdateWindow {
                start: window.start.clone(),
                minutes: i32::from(window.minutes),
            }),
            waiting_on: unattended
                .waiting_on
                .as_ref()
                .map(|holds| holds.iter().copied().map(Into::into).collect()),
        }),
        restart: report.restart.as_ref().and_then(|notice| {
            Some(OsRestartNotice {
                reason: notice.reason.into(),
                deadline: time(notice.deadline)?,
            })
        }),
        received_at,
    }
}

/// The deadline of the restart notice of `report` while the device is silent and the deadline is
/// after `now`; then the device is Expected offline (AOS-046, MW-005, DEV-006) and NOT-010 waits
/// for it. Silent: no batch came for the stale time of MET-018 after `report.received_at`, the
/// batch that carried the notice, as each accepted batch replaces or clears the report. So a
/// device that pushes is never Expected offline, also when each batch renews its notice, and a
/// silent one is Expected offline at most until its deadline, which the K8 check keeps at most 30
/// minutes after that batch.
#[must_use]
pub fn expected_offline_until(
    report: &DeviceOsUpdate,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    if now - report.received_at <= STALE_AFTER {
        return None;
    }
    report
        .restart
        .as_ref()
        .map(|notice| notice.deadline)
        .filter(|deadline| *deadline > now)
}

/// The entry that `report` adds to the history, given the newest entry of the device and the
/// installed release that the hub knew before: one when its `last` has a version or a result that
/// differs from the newest entry, so that a result that the device repeats is kept once.
#[must_use]
pub fn history_entry(
    newest: Option<(&str, OsUpdateResult)>,
    known_release: Option<&str>,
    report: &BatchOsUpdate,
) -> Option<NewEntry> {
    let last = report.last.as_ref()?;
    let result = OsUpdateResult::from(last.result);
    if newest == Some((last.version.as_str(), result)) {
        return None;
    }
    Some(NewEntry {
        at: time(last.at)?,
        version: last.version.clone(),
        result,
        previous: known_release
            .filter(|release| *release != last.version)
            .map(str::to_owned),
    })
}

/// The count of the installed releases of `reports`, and the oldest of them when there is more
/// than one (AOS-034). A release is 14 digits of its UTC time, so text order is time order.
#[must_use]
pub fn releases<'a>(
    reports: impl IntoIterator<Item = &'a DeviceOsUpdate>,
) -> (usize, Option<String>) {
    let mut installed: Vec<&str> = reports
        .into_iter()
        .filter_map(|report| report.release.as_deref())
        .collect();
    installed.sort_unstable();
    installed.dedup();
    let oldest = (installed.len() > 1).then(|| installed[0].to_owned());
    (installed.len(), oldest)
}

fn time(seconds: i64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(seconds, 0)
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};
    use daemon_core::wire::BatchOsUpdate;

    use super::{OsUpdateResult, expected_offline_until, history_entry, releases, served};

    const RELEASE: &str = "20261217033000";

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_797_478_800, 0).unwrap()
    }

    fn report(result: &str, deadline: Option<i64>) -> BatchOsUpdate {
        let mut report = serde_json::json!({
            "release": "20261216033000", "boot": "current",
            "last": { "version": RELEASE, "result": result, "at": 1_797_391_800 },
        });
        if let Some(deadline) = deadline {
            report["restart"] = serde_json::json!({ "reason": "update", "deadline": deadline });
        }
        serde_json::from_value(report).unwrap()
    }

    /// AOS-046, MW-005, NOT-010: the device is expected offline only once it is stale (MET-018)
    /// after the batch of its notice, and only while its deadline is ahead.
    #[test]
    fn aos_046_expected_offline_starts_at_the_stale_time_and_ends_at_the_deadline() {
        let deadline = now() + TimeDelta::minutes(10);
        let kept = served(&report("current", Some(deadline.timestamp())), now());
        assert_eq!(expected_offline_until(&kept, now()), None, "it pushes");
        let stale = now() + TimeDelta::seconds(30);
        assert_eq!(expected_offline_until(&kept, stale), None, "not yet stale");
        let silent = stale + TimeDelta::seconds(1);
        assert_eq!(expected_offline_until(&kept, silent), Some(deadline));
        assert_eq!(expected_offline_until(&kept, deadline), None);
        assert_eq!(
            expected_offline_until(&kept, deadline + TimeDelta::seconds(1)),
            None
        );
        let ready = served(&report("current", None), now());
        assert_eq!(
            expected_offline_until(&ready, silent),
            None,
            "no notice: ready"
        );
    }

    /// AOS-034: a result is kept once, and the release before it is named only when it differs.
    #[test]
    fn aos_034_a_result_enters_the_history_once() {
        let rolled = report("rolled_back", None);
        let entry = history_entry(None, Some("20261216033000"), &rolled).unwrap();
        assert_eq!(entry.result, OsUpdateResult::RolledBack);
        assert_eq!(entry.previous.as_deref(), Some("20261216033000"));
        assert_eq!(
            history_entry(Some((RELEASE, OsUpdateResult::RolledBack)), None, &rolled),
            None
        );
        let again = history_entry(
            Some((RELEASE, OsUpdateResult::Held)),
            Some(RELEASE),
            &rolled,
        );
        assert_eq!(
            again.unwrap().previous,
            None,
            "the same release is not its own previous"
        );
        let unknown = report("a_later_word", None);
        let entry = history_entry(Some((RELEASE, OsUpdateResult::RolledBack)), None, &unknown);
        assert_eq!(entry.unwrap().result, OsUpdateResult::Failed);
        let mut quiet = report("current", None);
        quiet.last = None;
        assert_eq!(history_entry(None, None, &quiet), None);
    }

    /// AOS-034: the fleet names its oldest release only when it runs more than one.
    #[test]
    fn aos_034_the_oldest_release_is_named_only_for_a_mixed_fleet() {
        let one = served(&report("current", None), now());
        let mut other = one.clone();
        other.release = Some(RELEASE.to_owned());
        let mut unknown = one.clone();
        unknown.release = None;
        assert_eq!(releases([&one, &one, &unknown]), (1, None));
        assert_eq!(
            releases([&other, &one, &unknown]),
            (2, Some("20261216033000".to_owned()))
        );
        assert_eq!(releases([]), (0, None));
    }
}
