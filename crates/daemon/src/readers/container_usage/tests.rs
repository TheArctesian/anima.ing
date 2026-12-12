use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    time::Duration,
};

use super::*;

const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHER_ID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn host() -> tempfile::TempDir {
    let host = tempfile::tempdir().unwrap();
    write(
        host.path(),
        "sys/fs/cgroup/cgroup.controllers",
        "cpu memory",
    );
    write(host.path(), "sys/devices/system/cpu/online", "0-2,6\n");
    host
}

fn values(group: &Path, micros: u64, memory: u64, max: &str) {
    write(group, "cpu.stat", &format!("usage_usec {micros}\n"));
    write(group, "memory.current", &format!("{memory}\n"));
    write(group, "memory.max", max);
    write(group, "memory.stat", "inactive_file 10\n");
}

fn at() -> DateTime<Utc> {
    "2026-12-11T20:00:39Z".parse().unwrap()
}

fn load(root: &Path, id: &str) -> PathBuf {
    root.join("sys/fs/cgroup/docker").join(id)
}

#[test]
fn r820_reads_working_set_and_cpu_only_from_the_same_live_group() {
    let host = host();
    let root = host.path();
    let group = load(root, ID);
    let mut sampler = Sampler::default();
    let start = Instant::now();
    values(&group, 4_000_000, 50, "max\n");
    let first = sampler.read(root, 10, (at(), start)).unwrap();
    assert_eq!(first.at.timestamp() % 10, 0);
    assert_eq!(first.items[0].memory_bytes, 40);
    assert_eq!(first.items[0].memory_limit_bytes, None);
    assert_eq!(first.items[0].cpu_percent, None);

    values(&group, 6_000_000, 70, "1024\n");
    let second = sampler
        .read(root, 10, (at(), start + Duration::from_secs(2)))
        .unwrap();
    assert_eq!(
        second.items[0].cpu_percent,
        ContainerCpu::from_hundredths(2500)
    );
    assert_eq!(second.items[0].memory_limit_bytes, Some(1024));

    fs::rename(&group, group.with_extension("retired")).unwrap();
    values(&group, 200_000_000, 70, "9007199254740992\n");
    let restarted = sampler
        .read(root, 10, (at(), start + Duration::from_secs(4)))
        .unwrap();
    assert_eq!(restarted.items[0].cpu_percent, None);
    assert_eq!(restarted.items[0].memory_limit_bytes, None);
    values(&group, 20, 70, "1024\n");
    let reset = sampler
        .read(root, 10, (at(), start + Duration::from_secs(6)))
        .unwrap();
    assert_eq!(reset.items[0].cpu_percent, None);
}

#[test]
fn r820_only_the_local_supported_user_and_real_nonlinked_group_files_are_measured() {
    let host = host();
    let root = host.path();
    let groups = root.join("sys/fs/cgroup/user.slice");
    let current = groups.join("user-10.slice/user@10.service");
    let foreign = groups.join("user-11.slice/user@11.service");
    for user in [&current, &foreign] {
        fs::create_dir_all(user.join("app.slice/docker.service")).unwrap();
    }
    values(
        &current.join(format!("user.slice/docker-{ID}.scope")),
        0,
        30,
        "max",
    );
    values(
        &foreign.join(format!("user.slice/docker-{OTHER_ID}.scope")),
        0,
        100,
        "max",
    );
    let same = current.join(format!("user.slice/docker-{OTHER_ID}.scope"));
    symlink(
        foreign.join(format!("user.slice/docker-{OTHER_ID}.scope")),
        same,
    )
    .unwrap();
    let mut sampler = Sampler::default();
    let sample = sampler.read(root, 10, (at(), Instant::now())).unwrap();
    assert_eq!(
        sample
            .items
            .iter()
            .map(|one| one.id.as_str())
            .collect::<Vec<_>>(),
        [ID]
    );

    let group = current.join(format!("user.slice/docker-{ID}.scope"));
    fs::remove_file(group.join("memory.current")).unwrap();
    symlink(
        foreign.join(format!("user.slice/docker-{OTHER_ID}.scope/memory.current")),
        group.join("memory.current"),
    )
    .unwrap();
    assert_eq!(
        sampler
            .read(root, 10, (at(), Instant::now()))
            .unwrap()
            .items,
        []
    );
    fs::remove_dir(current.join("app.slice/docker.service")).unwrap();
    assert!(sampler.read(root, 10, (at(), Instant::now())).is_none());
}

#[test]
fn r820_retains_only_the_256_highest_working_sets_and_skips_oversized_files() {
    let host = host();
    let root = host.path();
    for index in 0..260u64 {
        let id = format!("{index:064x}");
        values(&load(root, &id), 0, index + 20, "max");
    }
    let highest = load(root, &format!("{:064x}", 259_u64));
    write(&highest, "cpu.stat", &" ".repeat(65_537));
    let sample = Sampler::default()
        .read(root, 10, (at(), Instant::now()))
        .unwrap();
    assert_eq!(sample.items.len(), 256);
    assert_eq!(sample.items[0].memory_bytes, 268);
    assert_eq!(sample.items[255].memory_bytes, 13);
}
