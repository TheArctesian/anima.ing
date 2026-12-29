//! What needs a person, and the health that follows from it. The client has the same rules
//! (`server-home/needs-you.ts` and `health.ts`), and the shared sample tests both.
use super::{
    Seen,
    part::Part,
    shape::{
        Admission, Boot, DiskHealth, Drives, Health, Job, Level, Need, Needs, Page, Parts,
        Severity, Space, VolumeState,
    },
};

const SPACE_LOW_ABOVE_PERCENT: u128 = 85;

pub fn needs(parts: &Parts, seen: &Seen) -> Needs {
    let mut items = drive_needs(parts.drives.value());
    items.extend(work_needs(parts, seen));
    items.extend(seen.backup_needs.iter().cloned());
    // Stable, so the worst needs come first and the others keep the order of the client.
    items.sort_by_key(|need| need.severity);
    let volumes = parts
        .drives
        .value()
        .is_some_and(|drives| drives.volumes.is_some());
    Needs {
        items,
        more: 0,
        complete: seen.waiting_counted
            && matches!(parts.backups, Part::Known { .. } | Part::Unsupported)
            && volumes
            && required(parts).iter().all(|(_, known)| *known)
            && parts.agents.known()
            && parts.work.known()
            && parts.jobs.known()
            && parts.jobs.value().is_some_and(|jobs| jobs.complete),
    }
}

fn drive_needs(drives: Option<&Drives>) -> Vec<Need> {
    let Some(drives) = drives else {
        return Vec::new();
    };
    let disks = |health| {
        let disks = drives.disks.iter();
        disks.filter(|disk| disk.health == health).count()
    };
    let unmounted = drives
        .volumes
        .iter()
        .flatten()
        .filter(|volume| volume.state == VolumeState::NotMounted)
        .count();
    let gone = disks(DiskHealth::Replace) + disks(DiskHealth::Missing);
    let low = usize::from(space_low(&drives.system));
    let need = |id, severity, count| need(id, severity, Page::Drives, count);
    [
        need("drive-replace", Severity::Problem, gone),
        need("drive-watch", Severity::Warning, disks(DiskHealth::Watch)),
        need("volume-not-mounted", Severity::Warning, unmounted),
        need("space-low", Severity::Warning, low),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn work_needs(parts: &Parts, seen: &Seen) -> Vec<Need> {
    let updates = parts.updates.value();
    let returned = updates.is_some_and(|updates| updates.boot == Boot::Fallback);
    let ready = updates.is_some_and(|updates| updates.staged.is_some());
    let held = parts.work.value().map(|work| work.admission) == Some(Admission::Held);
    let trouble = parts.apps.value().map_or(0, |apps| apps.unhealthy);
    // The need of the backups already tells of these jobs, but never of a restore.
    let covered = ["backup", "backup-test", "backup-cleanup"];
    let told = |job: &Job| !seen.backup_needs.is_empty() && covered.contains(&&*job.kind);
    let attention = parts.jobs.value().map_or(0, |jobs| {
        jobs.attention.iter().filter(|job| !told(job)).count()
    });
    let waiting = parts.agents.value().map_or(0, |agents| agents.waiting);
    let (problem, warning, info) = (Severity::Problem, Severity::Warning, Severity::Info);
    [
        need("app-trouble", problem, Page::Apps, trouble),
        need("update-returned", warning, Page::Updates, returned.into()),
        need("job-attention", warning, Page::Jobs, attention),
        need("work-held", warning, Page::Agents, held.into()),
        need("agent-waiting", info, Page::Agents, waiting),
        need("update-ready", info, Page::Updates, ready.into()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn need(id: &str, severity: Severity, page: Page, count: usize) -> Option<Need> {
    (count > 0).then(|| Need {
        id: id.to_owned(),
        severity,
        page,
        count,
    })
}

/// `ok` only when nothing is wrong and each required part was read now.
pub fn health(parts: &Parts, needs: &Needs, now: u64) -> Health {
    let lowering = needs
        .items
        .iter()
        .filter(|need| need.severity != Severity::Info);
    let worst = lowering.clone().map(|need| match need.severity {
        Severity::Problem => Level::Problem,
        Severity::Warning | Severity::Info => Level::Attention,
    });
    let missing: Vec<_> = required(parts)
        .into_iter()
        .filter(|(_, known)| !known)
        .map(|(name, _)| name)
        .collect();
    let app_unknown = parts.apps.value().is_some_and(|apps| apps.unknown > 0);
    let floor = if missing.is_empty() && !app_unknown {
        Level::Ok
    } else {
        Level::Unknown
    };
    let mut not_checked = missing;
    let drives = parts.drives.value();
    let gaps = [
        ("app-state", app_unknown),
        (
            "drive-health",
            drives.is_some_and(|drives| {
                drives.disks.is_empty()
                    || drives
                        .disks
                        .iter()
                        .any(|disk| disk.health == DiskHealth::Unknown)
            }),
        ),
        (
            "data-volumes",
            drives.is_some_and(|drives| {
                drives.volumes.as_ref().is_none_or(|volumes| {
                    volumes
                        .iter()
                        .any(|volume| volume.state == VolumeState::Unknown)
                })
            }),
        ),
        (
            "backups",
            !matches!(&parts.backups, Part::Known { value, .. } if value.current(now)),
        ),
    ];
    not_checked.extend(gaps.iter().filter(|(_, open)| *open).map(|(name, _)| *name));
    Health {
        level: worst.max().unwrap_or(Level::Ok).max(floor),
        reasons: lowering.map(|need| need.id.clone()).collect(),
        not_checked: not_checked.into_iter().map(str::to_owned).collect(),
    }
}

fn required(parts: &Parts) -> [(&'static str, bool); 4] {
    [
        ("readings", parts.readings.known()),
        ("apps", parts.apps.known()),
        ("drives", parts.drives.known()),
        ("updates", parts.updates.known()),
    ]
}

fn space_low(space: &Space) -> bool {
    match (space.used, space.total) {
        (Some(used), Some(total)) => {
            u128::from(used) * 100 > u128::from(total) * SPACE_LOW_ABOVE_PERCENT
        }
        _ => false,
    }
}
