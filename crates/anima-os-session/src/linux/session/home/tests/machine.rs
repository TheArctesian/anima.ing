//! What each part makes of the answers of the machine.
use super::*;
use crate::linux::{storage::DriveReport, workloads::Container};
use chrono::{DateTime, Utc};
use drives::{Answers, Block, Observed};
use serde_json::json;
use std::time::Duration;

fn containers(rows: &Value) -> Vec<Container> {
    let rows = rows.as_array().expect("rows").iter();
    rows.map(|row| {
        let mut whole = json!({
            "id":"0123456789ab","name":"one","image":"image","state":"running","status":"Up",
            "health":null,"ports":"","service":"","project":"","folder":"","finalForm":"","workspace":"",
        });
        for (name, value) in row.as_object().expect("row") {
            whole[name] = value.clone();
        }
        serde_json::from_value(whole).expect("container")
    })
    .collect()
}

#[test]
fn containers_become_applications_with_the_trouble_first() {
    let apps = apps::apps(&containers(&json!([
        {"project":"my app","name":"web"},
        {"project":"my app","name":"db","state":"exited"},
        {"id":"aaaaaaaaaaaa","name":"solo"},
        {"id":"bbbbbbbbbbbb","name":"odd","state":"removing"},
        {"id":"cccccccccccc","name":"loop","state":"restarting"},
        {"id":"dddddddddddd","name":"off","state":"exited"},
    ])));
    let rows: Vec<_> = apps
        .items
        .iter()
        .map(|app| (&*app.id, &*app.name, app.state))
        .collect();
    assert_eq!(
        rows,
        [
            ("container:cccccccccccc", "loop", AppState::Failing),
            ("project:my+app", "my app", AppState::PartlyRunning),
            ("container:bbbbbbbbbbbb", "odd", AppState::Unknown),
            ("container:dddddddddddd", "off", AppState::Stopped),
            ("container:aaaaaaaaaaaa", "solo", AppState::Running),
        ]
    );
    assert_eq!(
        (apps.running, apps.stopped, apps.unhealthy, apps.unknown),
        (1, 1, 2, 1)
    );
}

fn drives_of(health: &str, health_at: &str, serial: &str) -> Drives {
    let part = drives_read("2026-12-29T11:45:00Z", health, health_at, serial);
    part.value().expect("drives").clone()
}

fn drives_read(read_at: &str, health: &str, health_at: &str, serial: &str) -> Part<Drives> {
    let blocks: Vec<Block> = serde_json::from_value(json!([
        {"name":"sda","type":"disk","size":100,"model":"Disk ","serial":"A1","rota":true,
         "tran":"sata","mountpoints":[null],
         "children":[{"name":"sda1","type":"part","size":90,"mountpoints":["/persist"]}]},
        {"name":"zram0","type":"disk","size":50,"mountpoints":["[SWAP]"]},
    ]))
    .expect("blocks");
    let volumes: Vec<Observed> = serde_json::from_value(json!([
        {"uuid":"u1","model":"media","state":"mounted"},
        {"uuid":"u2","model":null,"state":"unavailable"},
        {"uuid":"u3","model":"old","state":"not-mounted"},
    ]))
    .expect("volumes");
    let report: DriveReport = serde_json::from_value(json!({
        "schema":1,"readAt":read_at,
        "drives":[{"id":"d1","model":"Disk","serial":serial,"bytes":100,"role":"data",
                   "health":health,"healthAt":health_at,"temperatureC":30}],
    }))
    .expect("report");
    let now: DateTime<Utc> = "2026-12-29T12:00:00Z".parse().expect("time");
    let answers = Answers {
        system: Space::default(),
        blocks,
        volumes: Some(volumes),
        report: Some(report),
    };
    Drives::part(answers, now)
}

#[test]
fn a_drive_shows_its_saved_health_and_not_an_old_good_one() {
    let recent = drives_of("good", "2026-12-29T11:30:00Z", "A1");
    assert_eq!(recent.disks.len(), 1, "memory is not a drive");
    let disk = &recent.disks[0];
    assert_eq!(
        (disk.health, disk.temperature),
        (DiskHealth::Good, Some(30))
    );
    assert_eq!((disk.kind.as_deref(), disk.mounted), (Some("hdd"), true));

    let old = drives_of("good", "2026-12-27T00:00:00Z", "A1");
    assert_eq!(old.disks[0].health, DiskHealth::Unknown);
    assert_eq!(old.disks[0].temperature, None);
    let future = drives_of("good", "2027-12-27T00:00:00Z", "A1");
    assert_eq!(future.disks[0].health, DiskHealth::Unknown);
    let old_fault = drives_of("replace", "2026-12-27T00:00:00Z", "A1");
    assert_eq!(old_fault.disks[0].health, DiskHealth::Replace);
}

#[test]
fn a_report_that_the_timer_did_not_renew_is_old_and_never_a_healthy_home() {
    // The drive's own time is recent, so only the time of the report can tell.
    let read = |read_at| drives_read(read_at, "good", "2026-12-29T11:30:00Z", "A1");
    let twelve_hours = read("2026-12-29T00:00:00Z");
    assert!(twelve_hours.known());
    let fourteen_hours = read("2026-12-28T22:00:00Z");
    assert!(matches!(
        fourteen_hours,
        Part::Stale {
            at: 1_798_495_200,
            ..
        }
    ));
    let mut parts = healthy();
    // The volume that is not mounted would lower the level by itself.
    parts.drives = fourteen_hours.map(|drives| Drives {
        volumes: Some(Vec::new()),
        ..drives
    });
    let home = home(parts);
    let health = home.health.value().expect("health");
    assert_eq!(health.level, shape::Level::Unknown);
    assert!(health.not_checked.contains(&"drives".to_owned()));
}

#[test]
fn a_report_from_the_future_tells_nothing_about_a_drive() {
    for read_at in ["2026-12-30T00:00:00Z", "yesterday"] {
        for health in ["good", "missing"] {
            let part = drives_read(read_at, health, "2026-12-29T11:30:00Z", "A1");
            let disks = &part.value().expect("drives").disks;
            assert_eq!(disks[0].health, DiskHealth::Unknown, "{read_at}");
            assert_eq!(disks[0].temperature, None, "{read_at}");
        }
    }
}

#[test]
fn a_reading_of_another_drive_is_not_shown_for_this_one() {
    let drives = drives_of("good", "2026-12-29T11:30:00Z", "B2");
    let rows: Vec<_> = drives
        .disks
        .iter()
        .map(|disk| (&*disk.name, disk.health))
        .collect();
    assert_eq!(
        rows,
        [("Disk", DiskHealth::Missing), ("sda", DiskHealth::Unknown)]
    );
}

#[test]
fn a_volume_that_is_not_there_comes_first() {
    let volumes = drives_of("good", "2026-12-29T11:30:00Z", "A1").volumes;
    let rows: Vec<_> = volumes
        .iter()
        .flatten()
        .map(|volume| (&*volume.name, volume.state))
        .collect();
    assert_eq!(
        rows,
        [
            ("old", VolumeState::NotMounted),
            ("u2", VolumeState::Unknown),
            ("media", VolumeState::Mounted)
        ]
    );
}

#[test]
fn a_sample_is_known_only_while_it_is_fresh() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("console.json");
    assert!(matches!(
        readings::read(&path, SystemTime::now()).expect("absent"),
        Part::Unavailable {
            reason: Reason::NotReported
        }
    ));
    let sample = json!({"schema":1,"cpu":12.5,"memoryTotal":200,"memoryUsed":50,"uptime":9});
    std::fs::write(&path, sample.to_string()).expect("sample");
    let now = SystemTime::now();
    let read = |now| readings::read(&path, now).expect("sample");
    assert!(matches!(
        read(now),
        Part::Known { value, .. } if value.memory_percent == Some(25.0)
    ));
    assert!(matches!(
        read(now + Duration::from_mins(1)),
        Part::Stale { .. }
    ));
    let link = folder.path().join("link.json");
    std::os::unix::fs::symlink(&path, &link).expect("link");
    assert!(readings::read(&link, now).is_err());
}

#[test]
fn the_updater_gives_the_part_and_one_job() {
    let staged =
        json!({"phase":"staged","version":"2","installedVersion":"1","remote":{"jobs":{}}});
    let part = updates::updates(&staged).expect("updates");
    assert_eq!(part.installed.as_deref(), Some("1"));
    assert_eq!(part.staged.as_deref(), Some("2"));
    assert_eq!(part.boot, Boot::Current);
    assert!(updates::job(&staged).is_none());
    assert!(updates::updates(&json!({"phase":"melted"})).is_none());

    let running = json!({"operation":{"phase":"downloading","bytes":25,"totalBytes":100}});
    let job = updates::job(&running).expect("job");
    assert_eq!((job.state, job.percent), (JobState::Running, Some(25.0)));
    let stopped = json!({"operation":{"phase":"interrupted"}});
    let job = updates::job(&stopped).expect("job");
    assert_eq!((job.state, job.step), (JobState::Interrupted, None));
    let failed = json!({"remote":{"jobs":{"download":"failed"}}});
    assert_eq!(updates::job(&failed).expect("job").state, JobState::Failed);
}
