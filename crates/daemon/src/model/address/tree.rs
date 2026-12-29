//! The processes of one server as the file names them, so that a reader can check who listens.

use serde::Serialize;

use crate::model::server::Running;

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub(super) enum Tree {
    #[cfg(target_os = "linux")]
    Linux { cgroup: std::path::PathBuf },
    #[cfg(not(target_os = "linux"))]
    Mac { processes: Vec<Process> },
}

#[cfg(not(target_os = "linux"))]
#[derive(Clone, PartialEq, Eq, Serialize)]
pub(super) struct Process {
    pub(super) pid: i32,
    pub(super) started: String,
}

impl Tree {
    pub(super) fn of(running: &Running) -> Option<Self> {
        if !running.known.contains(&running.leader) {
            return None;
        }
        #[cfg(target_os = "linux")]
        {
            let cgroup = running.cgroup.as_ref()?.clone();
            Some(Self::Linux { cgroup })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let mut processes: Vec<Process> = running
                .known
                .iter()
                .map(|identity| Process {
                    pid: identity.pid,
                    started: identity.start.clone(),
                })
                .collect();
            processes.sort_unstable_by_key(|identity| identity.pid);
            Some(Self::Mac { processes })
        }
    }
}
