//! The reads of the Updates group and of `Device.update` (K8 Section 8.4, ROL-051): the state of a
//! machine is made from its stored facts, the rollouts and the held releases, as the answer to its
//! next push would be.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::{
    super::{
        Error,
        aim::{Planned, aiming},
        instruction::{Aim, instruction},
        model::{Machine, Release},
        release::{hub_release, target_text},
        state::{Aimed, state},
        store::{self, Held, Recorded},
    },
    types::{
        DaemonRelease, DaemonVersionCount, DeviceUpdate, DeviceUpdateState, MissingRelease,
        ReleaseHostRead, RolloutView, UpdateSetting, UpdateWindow, Updates, state_of,
    },
};
use crate::{fleet::maintenance::Weekday, ids::DeviceId};

/// What each machine's state reads besides its own facts.
pub(super) struct Fleet {
    pub(super) held: Vec<Held>,
    pub(super) planned: Vec<Planned>,
}

impl Fleet {
    pub(super) async fn read(db: &PgPool) -> Result<Self, Error> {
        Ok(Self {
            held: store::held(db).await?,
            planned: store::newest(db)
                .await?
                .iter()
                .map(store::RecordedRollout::planned)
                .collect(),
        })
    }
}

/// The update of `device` at `now`; `recorded` is `None` before its first batch.
#[must_use]
pub(super) fn device_update(
    device: DeviceId,
    (recorded, token_ended): (Option<&Recorded>, bool),
    fleet: &Fleet,
    now: DateTime<Utc>,
) -> DeviceUpdate {
    let machine = recorded.map_or(
        Machine {
            device,
            installed: None,
            reach: super::super::model::Reach::NotConnected,
            with_hub: false,
            held: false,
            said: None,
        },
        |recorded| recorded.machine(now, token_ended),
    );
    let releases: Vec<Release> = fleet.held.iter().map(|held| held.release).collect();
    let again = recorded
        .and_then(|recorded| recorded.again.as_ref())
        .map(|again| again.version);
    let aiming = aiming(device, machine.installed, again, &fleet.planned);
    let told = aiming
        .aim
        .and_then(|aim| instruction(&machine, aim, &releases))
        .map(|told| told.version);
    let before = recorded
        .and_then(|recorded| recorded.told)
        .filter(|before| Some(*before) != told);
    let target = machine.said.and_then(|said| said.target);
    let newest = releases
        .iter()
        .filter(|release| Some(release.target) == target)
        .map(|release| release.version)
        .max();
    let aimed = Aimed {
        now: told.or(match aiming.aim {
            Some(Aim::Forward { version, .. }) => Some(version),
            _ => None,
        }),
        before,
        waits_for_step: aiming.waits_for_step,
        newest,
    };
    let anima_os = recorded.is_some_and(|recorded| recorded.anima_os) && !token_ended;
    let (state, cause) = if anima_os {
        (DeviceUpdateState::UpdatedWithAnimaOs, None)
    } else {
        state_of(state(&machine, aimed))
    };
    DeviceUpdate {
        state,
        cause,
        told: told.map(|version| version.to_string()),
        available: newest.map(|version| version.to_string()),
        tries: machine
            .said
            .and_then(|said| said.last)
            .map(|tried| i32::from(tried.tries)),
        held: machine.held,
    }
}

#[must_use]
pub(super) fn setting_view(setting: &store::Setting) -> UpdateSetting {
    UpdateSetting {
        automatically: setting.automatically.into(),
        window: setting.window.as_ref().map(|window| UpdateWindow {
            days: window.days.iter().copied().map(Weekday::from).collect(),
            start: window.start.format("%H:%M").to_string(),
            hours: i32::from(window.hours),
            time_zone: window.time_zone.name().to_owned(),
        }),
    }
}

/// The Updates group; `keeps` is false for a hub with no folder of releases.
pub(super) async fn updates(db: &PgPool, keeps: bool) -> Result<Updates, Error> {
    let (setting, host) = store::read(db).await?;
    let mut held = store::held(db).await?;
    held.sort_by(|a, b| {
        let target = |one: &Held| target_text(one.release.target);
        target(a)
            .cmp(target(b))
            .then(b.release.version.cmp(&a.release.version))
    });
    let mut counts: BTreeMap<Option<String>, i32> = BTreeMap::new();
    for machine in store::machines(db).await? {
        let version = machine.installed.map(|version| version.to_string());
        *counts.entry(version).or_default() += 1;
    }
    let mut versions_in_use: Vec<DaemonVersionCount> = counts
        .into_iter()
        .map(|(version, machines)| DaemonVersionCount { version, machines })
        .collect();
    versions_in_use.sort_by_key(|count| std::cmp::Reverse(count.machines));
    let rollout = store::newest(db)
        .await?
        .iter()
        .find(|rollout| rollout.finished_at.is_none())
        .map(RolloutView::from);
    Ok(Updates {
        hub_version: hub_release().map(|version| version.to_string()),
        releases: held
            .iter()
            .map(|one| DaemonRelease {
                version: one.release.version.to_string(),
                target: target_text(one.release.target).to_owned(),
                restore_needed: one.restore_needed,
            })
            .collect(),
        versions_in_use,
        rollout,
        setting: setting_view(&setting),
        release_host: host.filter(|_| keeps).map(|read| ReleaseHostRead {
            at: read.at,
            fault: read.fault.map(Into::into),
            missing: read
                .missing
                .iter()
                .map(|wanted| MissingRelease {
                    version: wanted.version.to_string(),
                    target: target_text(wanted.target).to_owned(),
                })
                .collect(),
        }),
    })
}
