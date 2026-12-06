//! The cgroup of the jobs program under its unit (K10 Section 3; PRO-066). The unit delegates its
//! cgroup, and the runtime makes the cgroup of each container beside the cgroup of the program. A
//! cgroup v2 that holds a process cannot give a controller to its children, so the program moves
//! itself to the child `supervisor` first, and then gives the memory, pids and cpu controllers to
//! the children of the unit: the limits of each container then hold.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// The child of the unit cgroup that holds the program.
pub const SUPERVISOR: &str = "supervisor";

/// The controllers that the limits of a container need.
pub const CONTROLLERS: [&str; 3] = ["memory", "pids", "cpu"];

/// The files of the limits that a cgroup of a job must set: `max` is no limit.
pub const LIMITS: [&str; 3] = ["memory.max", "pids.max", "cpu.max"];

const MOUNT: &str = "/sys/fs/cgroup";

/// The cgroup of the unit from the text of `/proc/self/cgroup` (cgroup v2 only), also when the
/// program is already in [`SUPERVISOR`].
#[must_use]
pub fn unit_of(text: &str) -> Option<PathBuf> {
    let path = text
        .lines()
        .find_map(|line| line.strip_prefix("0::"))?
        .trim();
    let path = path.strip_suffix(&format!("/{SUPERVISOR}")).unwrap_or(path);
    let path = path.trim_start_matches('/');
    (!path.is_empty() && !path.split('/').any(|part| part == ".."))
        .then(|| Path::new(MOUNT).join(path))
}

/// The controllers of [`CONTROLLERS`] that the text of `cgroup.subtree_control` does not give.
#[must_use]
pub fn missing(subtree_control: &str) -> Vec<&'static str> {
    CONTROLLERS
        .into_iter()
        .filter(|controller| {
            !subtree_control
                .split_whitespace()
                .any(|given| given == *controller)
        })
        .collect()
}

/// Moves the program to [`SUPERVISOR`] and gives the controllers to the children of the unit
/// cgroup; it returns that cgroup. The program calls it before it starts a thread.
///
/// # Errors
/// When the cgroup is not of cgroup v2, or a file of it cannot be written.
pub fn enter() -> io::Result<PathBuf> {
    let unit = unit_of(&fs::read_to_string("/proc/self/cgroup")?)
        .ok_or_else(|| io::Error::other("the program is not in a cgroup of cgroup v2"))?;
    let supervisor = unit.join(SUPERVISOR);
    match fs::create_dir(&supervisor) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }
    fs::write(
        supervisor.join("cgroup.procs"),
        std::process::id().to_string(),
    )?;
    let wanted: Vec<String> = CONTROLLERS.iter().map(|name| format!("+{name}")).collect();
    fs::write(unit.join("cgroup.subtree_control"), wanted.join(" "))?;
    Ok(unit)
}

/// Whether the children of the unit cgroup have each controller of [`CONTROLLERS`].
#[must_use]
pub fn holds(unit: &Path) -> bool {
    fs::read_to_string(unit.join("cgroup.subtree_control"))
        .is_ok_and(|text| missing(&text).is_empty())
}

/// The cgroup of a process from the text of its `/proc/<pid>/cgroup` (cgroup v2 only), when it is
/// a cgroup of a job: below `unit`, and not [`SUPERVISOR`] or below it.
#[must_use]
pub fn of_job(unit: &Path, text: &str) -> Option<PathBuf> {
    let path = text
        .lines()
        .find_map(|line| line.strip_prefix("0::"))?
        .trim()
        .trim_start_matches('/');
    if path.split('/').any(|part| part == "..") {
        return None;
    }
    let cgroup = Path::new(MOUNT).join(path);
    (cgroup.starts_with(unit) && cgroup != unit && !cgroup.starts_with(unit.join(SUPERVISOR)))
        .then_some(cgroup)
}

/// Whether a limit is set in the text of a file of [`LIMITS`].
#[must_use]
pub fn is_limit(text: &str) -> bool {
    text.split_whitespace()
        .next()
        .is_some_and(|value| value != "max")
}

/// Whether the process `pid` runs in a cgroup of a job under `unit`, and a cgroup from that one up
/// to the unit, the unit left out, sets each limit of [`LIMITS`] (SF-NEW-jobscgroup).
#[must_use]
pub fn limits_hold(unit: &Path, pid: u32) -> bool {
    let Some(cgroup) = fs::read_to_string(format!("/proc/{pid}/cgroup"))
        .ok()
        .and_then(|text| of_job(unit, &text))
    else {
        return false;
    };
    LIMITS.iter().all(|file| {
        cgroup
            .ancestors()
            .take_while(|above| *above != unit)
            .any(|above| fs::read_to_string(above.join(file)).is_ok_and(|text| is_limit(&text)))
    })
}
