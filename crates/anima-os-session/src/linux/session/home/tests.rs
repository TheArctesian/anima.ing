mod backups;
mod contract;
mod machine;
mod parts;

use super::{
    shape::{
        Admission, Agents, App, AppState, Apps, Boot, Disk, DiskHealth, Drives, Job, JobState,
        Jobs, Parts, Readings, Scope, Space, Updates, Volume, VolumeState, Work,
    },
    *,
};

const AT: u64 = 1_798_560_000;

fn part<T>(value: T) -> Part<T> {
    Part::Known { at: AT, value }
}

/// A machine on which every part was read and nothing is wrong.
fn healthy() -> Parts {
    Parts {
        readings: part(Readings {
            cpu: Some(12.5),
            memory_percent: Some(41.0),
            memory_used: Some(41),
            memory_total: Some(100),
            uptime: Some(60),
        }),
        apps: part(Apps {
            running: 1,
            stopped: 0,
            unhealthy: 0,
            unknown: 0,
            items: vec![App {
                id: "project:jellyfin".to_owned(),
                name: "jellyfin".to_owned(),
                state: AppState::Running,
            }],
            more: 0,
        }),
        drives: part(drives()),
        agents: part(Agents {
            working: 0,
            waiting: 0,
            complete: false,
        }),
        jobs: part(jobs()),
        updates: part(Updates {
            installed: Some("20261217033000".to_owned()),
            staged: None,
            checked_at: Some(AT),
            boot: Boot::Current,
        }),
        work: part(Work {
            admission: Admission::Open,
        }),
        backups: Part::Unsupported,
    }
}

fn drives() -> Drives {
    let space = Space {
        used: Some(40),
        available: Some(60),
        total: Some(100),
    };
    Drives {
        system: space.clone(),
        volumes: Some(vec![Volume {
            name: "media".to_owned(),
            state: VolumeState::Mounted,
            space,
        }]),
        disks: vec![Disk {
            name: "sda".to_owned(),
            kind: Some("hdd".to_owned()),
            bytes: Some(100),
            mounted: true,
            health: DiskHealth::Good,
            temperature: Some(30),
        }],
        more: 0,
    }
}

fn jobs() -> Jobs {
    Jobs {
        active: vec![Job {
            id: "one".to_owned(),
            kind: "check".to_owned(),
            subject: Some("sda".to_owned()),
            state: JobState::Running,
            step: Some("checking".to_owned()),
            percent: Some(62.0),
            since: Some(AT),
        }],
        attention: Vec::new(),
        more: 0,
        scope: Scope::Machine,
        complete: true,
    }
}

fn home(parts: Parts) -> Home {
    Home::of(parts, &seen(true), "homebox".to_owned(), AT)
}

fn seen(waiting_counted: bool) -> Seen {
    Seen {
        waiting_counted,
        backup_needs: Vec::new(),
    }
}

fn level(parts: Parts) -> shape::Level {
    home(parts).health.value().expect("health").level
}

fn failed_part<T>() -> Part<T> {
    Part::Unavailable {
        reason: Reason::Failed,
    }
}
