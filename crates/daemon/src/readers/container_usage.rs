//! Read only the supported Docker cgroup v2 layouts (K8 Section 4, R-820).

use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read as _,
    os::{
        fd::{AsFd, OwnedFd},
        unix::fs::MetadataExt as _,
    },
    path::Path,
    time::Instant,
};

use chrono::{DateTime, Utc};
use daemon_core::{
    readings::container::{cpu_usage_micros, inactive_file_bytes},
    wire::{
        ContainerCpu, ContainerUsage, ContainerUsageBatch, MAX_CONTAINER_MEMORY,
        MAX_CONTAINER_USAGE,
    },
};
use rustix::fs::{Dir, Mode, OFlags, open, openat};

const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const FILE: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::NONBLOCK)
    .union(OFlags::CLOEXEC);
const MAX_FILE: u64 = 64 * 1024;

#[derive(Default)]
pub(crate) struct Sampler {
    previous: HashMap<Group, Counter>,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Layout {
    Systemd,
    Docker,
    Rootless,
}

#[derive(Eq, Hash, PartialEq)]
struct Group {
    layout: Layout,
    id: String,
    device: u64,
    inode: u64,
}

struct Counter {
    at: Instant,
    micros: u64,
}

impl Sampler {
    pub(crate) fn read(
        &mut self,
        root: &Path,
        uid: u32,
        at: DateTime<Utc>,
        now: Instant,
    ) -> Option<ContainerUsageBatch> {
        let result = self.read_supported(root, uid, at, now);
        if result.is_none() {
            self.previous.clear();
        }
        result
    }

    fn read_supported(
        &mut self,
        root: &Path,
        uid: u32,
        at: DateTime<Utc>,
        now: Instant,
    ) -> Option<ContainerUsageBatch> {
        let root = open(root, DIRECTORY, Mode::empty()).ok()?;
        let groups = directory(&root, "sys/fs/cgroup")?;
        let marker: File = openat(&groups, "cgroup.controllers", FILE, Mode::empty())
            .ok()?
            .into();
        if !marker.metadata().ok()?.is_file() {
            return None;
        }
        let layouts = supported(&groups, uid);
        if layouts.is_empty() {
            return None;
        }
        let processors = directory(&root, "sys/devices/system/cpu")
            .and_then(|folder| read(&folder, "online"))
            .and_then(|bytes| processors(&bytes))?;
        let at = DateTime::from_timestamp(at.timestamp().div_euclid(10) * 10, 0)?;
        let mut current = HashMap::new();
        let mut items = Vec::new();
        let mut seen = HashSet::new();
        let mut duplicates = HashSet::new();
        for (layout, folder) in layouts {
            let mut entries = Dir::read_from(&folder).ok()?;
            for entry in &mut entries {
                let entry = entry.ok()?;
                let Ok(name) = entry.file_name().to_str() else {
                    continue;
                };
                let Some(id) = container_id(layout, name) else {
                    continue;
                };
                if !seen.insert(id.to_owned()) {
                    duplicates.insert(id.to_owned());
                }
                let Some((group, micros, mut item)) = observation(&folder, layout, name, id) else {
                    continue;
                };
                item.cpu_percent = self
                    .previous
                    .get(&group)
                    .and_then(|previous| cpu(previous, micros, processors, now));
                current.insert(group, Counter { at: now, micros });
                items.push(item);
            }
        }
        items.retain(|one| !duplicates.contains(&one.id));
        current.retain(|group, _| !duplicates.contains(&group.id));
        self.previous = current;
        items.sort_unstable_by(|left, right| {
            right
                .memory_bytes
                .cmp(&left.memory_bytes)
                .then_with(|| left.id.cmp(&right.id))
        });
        items.truncate(MAX_CONTAINER_USAGE);
        Some(ContainerUsageBatch { at, items })
    }
}

fn directory(parent: &impl AsFd, path: &str) -> Option<OwnedFd> {
    let mut parts = path.split('/');
    let mut dir = openat(parent, parts.next()?, DIRECTORY, Mode::empty()).ok()?;
    for part in parts {
        dir = openat(&dir, part, DIRECTORY, Mode::empty()).ok()?;
    }
    Some(dir)
}

fn supported(groups: &OwnedFd, uid: u32) -> Vec<(Layout, OwnedFd)> {
    let mut found = Vec::with_capacity(3);
    if let Some(system) = directory(groups, "system.slice")
        && directory(&system, "docker.service").is_some()
    {
        found.push((Layout::Systemd, system));
    }
    if let Some(docker) = directory(groups, "docker") {
        found.push((Layout::Docker, docker));
    }
    let user_path = format!("user.slice/user-{uid}.slice/user@{uid}.service");
    if let Some(user) = directory(groups, &user_path)
        && (directory(&user, "app.slice/docker.service").is_some()
            || directory(&user, "docker.service").is_some())
        && let Some(slice) = directory(&user, "user.slice")
    {
        found.push((Layout::Rootless, slice));
    }
    found
}

fn container_id(layout: Layout, name: &str) -> Option<&str> {
    let id = if layout == Layout::Docker {
        name
    } else {
        name.strip_prefix("docker-")?.strip_suffix(".scope")?
    };
    (id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    .then_some(id)
}

fn observation(
    parent: &OwnedFd,
    layout: Layout,
    name: &str,
    id: &str,
) -> Option<(Group, u64, ContainerUsage)> {
    let folder = File::from(directory(parent, name)?);
    let stat = folder.metadata().ok()?;
    let usage = cpu_usage_micros(&read(&folder, "cpu.stat")?)?;
    let memory = number(&read(&folder, "memory.current")?)?;
    let inactive = u128::from(inactive_file_bytes(&read(&folder, "memory.stat")?)?);
    let memory = memory.saturating_sub(inactive);
    let limit = read(&folder, "memory.max")?;
    let memory_limit_bytes = if limit.trim_ascii() == b"max" {
        None
    } else {
        u64::try_from(number(&limit)?)
            .ok()
            .filter(|bytes| *bytes <= MAX_CONTAINER_MEMORY)
    };
    let memory_bytes = u64::try_from(memory)
        .ok()
        .filter(|bytes| *bytes <= MAX_CONTAINER_MEMORY)?;
    let group = Group {
        layout,
        id: id.to_owned(),
        device: stat.dev(),
        inode: stat.ino(),
    };
    let item = ContainerUsage {
        id: id.to_owned(),
        cpu_percent: None,
        memory_bytes,
        memory_limit_bytes,
    };
    Some((group, usage, item))
}

fn read(parent: &impl AsFd, name: &str) -> Option<Vec<u8>> {
    let file: File = openat(parent, name, FILE, Mode::empty()).ok()?.into();
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1).read_to_end(&mut bytes).ok()?;
    (u64::try_from(bytes.len()).ok()? <= MAX_FILE).then_some(bytes)
}

fn number(bytes: &[u8]) -> Option<u128> {
    let bytes = bytes.trim_ascii();
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

/// Count Linux's sorted, disjoint CPU-list ranges without consulting this process's quota.
fn processors(bytes: &[u8]) -> Option<u64> {
    let text = std::str::from_utf8(bytes.trim_ascii()).ok()?;
    let mut end = None;
    let mut count = 0;
    for range in text.split(',') {
        let (first, last) = range.split_once('-').unwrap_or((range, range));
        let first = first.parse::<u32>().ok()?;
        let last = last.parse::<u32>().ok()?;
        if last < first || end.is_some_and(|previous| first <= previous) {
            return None;
        }
        count += u64::from(last - first) + 1;
        end = Some(last);
    }
    Some(count)
}

fn cpu(previous: &Counter, micros: u64, processors: u64, now: Instant) -> Option<ContainerCpu> {
    let period = now.checked_duration_since(previous.at)?.as_micros();
    let total = period.checked_mul(u128::from(processors))?;
    let used = u128::from(micros.checked_sub(previous.micros)?);
    let percent = (used * 10_000 + total / 2).checked_div(total)?.min(10_000);
    ContainerCpu::from_hundredths(u16::try_from(percent).ok()?)
}

#[cfg(test)]
mod tests;
