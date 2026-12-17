//! Linux TCP ownership by reversed address pair, socket inode and the recorded runtime cgroup.

use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;

use tokio::fs;
use tokio::io::AsyncReadExt as _;

use super::{Endpoint, RuntimeTree, canonical};

const CGROUP_ROOT: &str = "/sys/fs/cgroup";
const MAX_TABLE: u64 = 4 * 1024 * 1024;
const MAX_PROCESS_FILE: u64 = 64 * 1024;
const MAX_GROUPS: usize = 128;
const MAX_PROCESSES: usize = 512;
const MAX_DESCRIPTORS: usize = 8192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Socket {
    uid: u32,
    inode: u64,
}

pub(super) async fn uid(endpoint: Endpoint) -> Option<u32> {
    Some(socket(endpoint).await?.uid)
}

pub(super) async fn runtime(endpoint: Endpoint, tree: &RuntimeTree) -> bool {
    let RuntimeTree::Cgroup(group) = tree;
    let Some(matched) = socket(endpoint).await else {
        return false;
    };
    if matched.uid != rustix::process::geteuid().as_raw() {
        return false;
    }
    let root = Path::new(CGROUP_ROOT);
    if group == root
        || !group.starts_with(root)
        || fs::canonicalize(group).await.ok().as_ref() != Some(group)
    {
        return false;
    }
    let Some((pid, start)) = holder(group, matched.inode).await.ok().flatten() else {
        return false;
    };
    socket(endpoint).await == Some(matched)
        && owns(pid, group, matched.inode)
            .await
            .is_ok_and(|seen| seen.as_deref() == Some(&start))
}

async fn text(path: impl AsRef<Path>, max: u64) -> io::Result<String> {
    let file = fs::File::open(path).await?;
    let mut text = String::new();
    let read = file.take(max + 1).read_to_string(&mut text).await?;
    if u64::try_from(read).map_or(true, |read| read > max) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(text)
}

async fn socket(endpoint: Endpoint) -> Option<Socket> {
    // The procfs iterator can miss or duplicate rows under concurrent
    // connection churn. Discard a failed scan in full. Never merge evidence
    // from different scans or retry a returned ownership mismatch.
    for _ in 0..2 {
        if let Some(entry) = scan(endpoint).await {
            return Some(entry);
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    scan(endpoint).await
}

async fn scan(endpoint: Endpoint) -> Option<Socket> {
    let mut found = None;
    for (path, v6) in [("/proc/net/tcp", false), ("/proc/net/tcp6", true)] {
        let table = match text(path, MAX_TABLE).await {
            Ok(table) => table,
            Err(error)
                if v6 && endpoint.local.is_ipv4() && error.kind() == io::ErrorKind::NotFound =>
            {
                continue;
            }
            Err(_) => return None,
        };
        if let Some(entry) = in_table(&table, v6, endpoint).ok()?
            && found.replace(entry).is_some()
        {
            return None;
        }
    }
    found
}

fn in_table(table: &str, v6: bool, endpoint: Endpoint) -> io::Result<Option<Socket>> {
    let bad_row = || io::Error::from(io::ErrorKind::InvalidData);
    let mut lines = table.lines();
    if !lines
        .next()
        .is_some_and(|line| line.contains("local_address"))
    {
        return Err(bad_row());
    }
    let mut found = None;
    for line in lines {
        let mut fields = line.split_whitespace();
        let local = fields
            .nth(1)
            .and_then(|field| address(field, v6))
            .ok_or_else(bad_row)?;
        let remote = fields
            .next()
            .and_then(|field| address(field, v6))
            .ok_or_else(bad_row)?;
        if local != endpoint.local || remote != endpoint.remote || fields.next() != Some("01") {
            continue;
        }
        let uid = fields
            .nth(3)
            .and_then(|uid| uid.parse().ok())
            .ok_or_else(bad_row)?;
        let inode = fields
            .nth(1)
            .and_then(|inode| inode.parse().ok())
            .ok_or_else(bad_row)?;
        if inode == 0 || found.replace(Socket { uid, inode }).is_some() {
            return Err(bad_row());
        }
    }
    Ok(found)
}

fn address(field: &str, v6: bool) -> Option<SocketAddr> {
    let (host, port) = field.rsplit_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let ip = if v6 {
        if host.len() != 32 {
            return None;
        }
        let mut bytes = [0; 16];
        for (index, part) in bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let at = index * 8;
            let word = u32::from_str_radix(host.get(at..at + 8)?, 16).ok()?;
            *part = word.to_ne_bytes();
        }
        Ipv6Addr::from(bytes).into()
    } else {
        if host.len() != 8 {
            return None;
        }
        let word = u32::from_str_radix(host, 16).ok()?;
        Ipv4Addr::from(word.to_ne_bytes()).into()
    };
    Some(canonical(SocketAddr::new(ip, port)))
}

async fn holder(group: &Path, inode: u64) -> io::Result<Option<(u32, String)>> {
    let mut groups = vec![group.to_owned()];
    let mut pids = std::collections::BTreeSet::new();
    let mut at = 0;
    let mut found = None;
    while let Some(folder) = groups.get(at).cloned() {
        at += 1;
        let processes = text(folder.join("cgroup.procs"), MAX_PROCESS_FILE).await?;
        for line in processes.lines() {
            let pid: u32 = line.parse().map_err(io::Error::other)?;
            if pid == 0 || pids.len() >= MAX_PROCESSES || !pids.insert(pid) {
                return Ok(None);
            }
            if let Some(start) = owns(pid, group, inode).await?
                && found.replace((pid, start)).is_some()
            {
                return Ok(None);
            }
        }
        let mut entries = fs::read_dir(folder).await?;
        while let Some(entry) = entries.next_entry().await? {
            if entry.file_type().await?.is_dir() {
                if groups.len() >= MAX_GROUPS {
                    return Ok(None);
                }
                groups.push(entry.path());
            }
        }
    }
    Ok(found)
}

async fn owns(pid: u32, group: &Path, inode: u64) -> io::Result<Option<String>> {
    let process = format!("/proc/{pid}");
    let before = start(&process).await?;
    if !member(&process, group).await? {
        return Ok(None);
    }
    let target = format!("socket:[{inode}]");
    let mut descriptors = fs::read_dir(Path::new(&process).join("fd")).await?;
    for _ in 0..MAX_DESCRIPTORS {
        let Some(fd) = descriptors.next_entry().await? else {
            return Ok(None);
        };
        match fs::read_link(fd.path()).await {
            Ok(link) if link.as_os_str() == target.as_str() => {
                let after = start(&process).await?;
                return Ok((before == after && member(&process, group).await?).then_some(after));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// Field 22 in proc stat. The executable name can contain whitespace and parentheses.
async fn start(process: &str) -> io::Result<String> {
    text(Path::new(process).join("stat"), MAX_PROCESS_FILE)
        .await?
        .rsplit_once(')')
        .and_then(|(_, fields)| fields.split_whitespace().nth(19))
        .filter(|ticks| ticks.bytes().all(|byte| byte.is_ascii_digit()))
        .map(str::to_owned)
        .ok_or_else(|| io::ErrorKind::InvalidData.into())
}

async fn member(process: &str, group: &Path) -> io::Result<bool> {
    let cgroups = text(Path::new(process).join("cgroup"), MAX_PROCESS_FILE).await?;
    let Some(path) = cgroups.lines().find_map(|line| line.strip_prefix("0::/")) else {
        return Err(io::ErrorKind::InvalidData.into());
    };
    Ok(Path::new(CGROUP_ROOT).join(path).starts_with(group))
}

#[cfg(test)]
mod tests;
