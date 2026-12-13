//! A drain is a file on the private runner volume. Only the authenticated channel
//! acknowledges it, at a heartbeat with no runs. Never acknowledge an old process.

use std::{fs, os::unix::fs::MetadataExt as _, path::Path, time::SystemTime};

use crate::supervisor::runs::Surroundings;
use anima_runner_channel::{
    admission::{self, Admission, Need},
    message::Egress,
};

const MARK: &str = "idle";
const DRAIN: &str = "drain";

pub(crate) fn draining(data: &Path) -> bool {
    data.join(DRAIN).try_exists().unwrap_or(true)
}

pub fn withdraw(data: &Path) {
    drop(fs::remove_file(data.join(MARK)));
}

// The deployer may replace an executable or a drain request under the same name.
fn identity(path: &Path) -> Option<String> {
    let m = fs::metadata(path).ok()?;
    Some(format!(
        "{}:{}:{}:{}",
        m.dev(),
        m.ino(),
        m.ctime(),
        m.ctime_nsec()
    ))
}

fn stamp(data: &Path) -> Option<String> {
    let binary = identity(&std::env::current_exe().ok()?)?;
    let drain = if draining(data) {
        identity(&data.join(DRAIN))?
    } else {
        String::from("open")
    };
    Some(format!("{binary} {drain}"))
}

pub(crate) fn advertise(data: &Path, survey: Surroundings, slots: u32, idle: bool) {
    let allowed = admission::judge(
        survey.egress,
        survey.limits.as_ref(),
        slots,
        Need::PLACEHOLDER,
    );
    if idle
        && survey.egress == Egress::Restricted
        && allowed == Admission::Takes
        && let Some(stamp) = stamp(data)
    {
        drop(fs::write(
            data.join(MARK),
            format!("{} {stamp}", std::process::id()),
        ));
    } else {
        withdraw(data);
    }
}

/// A current, admitted, idle runner has acknowledged this exact maintenance request.
#[must_use]
pub fn ready(data: &Path) -> bool {
    let marker = data.join(MARK);
    let Ok(text) = fs::read_to_string(&marker) else {
        return false;
    };
    let Some((pid, recorded)) = text.split_once(' ') else {
        return false;
    };
    let Ok(pid) = pid.parse::<u32>() else {
        return false;
    };
    Path::new("/proc").join(pid.to_string()).is_dir()
        && stamp(data).as_deref() == Some(recorded)
        && fs::metadata(marker)
            .and_then(|m| m.modified())
            .is_ok_and(|last| {
                SystemTime::now()
                    .duration_since(last)
                    .is_ok_and(|elapsed| elapsed.as_secs() < 45)
            })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anima_runner_channel::message::Limits;
    #[test]
    fn idle_requires_a_new_heartbeat_after_drain_and_after_disconnect() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let mut surroundings = Surroundings {
            egress: Egress::Restricted,
            limits: Some(Limits {
                memory_mib: 2048,
                processors: 2.0,
                host_memory_mib: 4096,
                host_processors: 4,
                free_disk_mib: 4096,
            }),
        };
        advertise(root, surroundings, 2, true);
        assert!(ready(root));
        fs::write(root.join(DRAIN), b"").unwrap();
        assert!(draining(root));
        assert!(!ready(root));
        advertise(root, surroundings, 2, true);
        assert!(ready(root));
        withdraw(root);
        assert!(!ready(root));
        advertise(root, surroundings, 2, false);
        assert!(!ready(root));
        advertise(root, surroundings, 4, true);
        assert!(!ready(root));
        surroundings.egress = Egress::Unknown;
        advertise(root, surroundings, 2, true);
        assert!(!ready(root));
    }
}
