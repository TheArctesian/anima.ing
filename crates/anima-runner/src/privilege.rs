//! The privileges of the runner (K12 Section 2.2). The container starts it as root with the
//! capabilities SETUID, SETGID and KILL. Before it reads a file or opens a socket, the runner
//! becomes the supervisor user with no other group, keeps only those three capabilities, clears
//! its inheritable and ambient sets so that no child inherits one, sets `no_new_privs`, and makes
//! itself not dumpable, so that no run user can read its memory or its environment.
//!
//! [`become_supervisor`] changes the calling thread only: `main` calls it before it starts the
//! runtime, while the process has one thread.

use std::io;

use rustix::{
    process::{DumpableBehavior, Gid, Uid, set_dumpable_behavior},
    thread::{
        CapabilitySet, CapabilitySets, capabilities, clear_ambient_capability_set,
        set_capabilities, set_keep_capabilities, set_no_new_privs, set_thread_groups,
        set_thread_res_gid, set_thread_res_uid,
    },
};

/// The capabilities that the supervisor keeps: to start a run as its user, and to end it.
pub const KEPT: CapabilitySet = CapabilitySet::SETUID
    .union(CapabilitySet::SETGID)
    .union(CapabilitySet::KILL);

/// A user and its group of the same number (K12 Section 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity(pub u32);

/// A step of the change that the kernel refused. It names the step, never a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PrivilegeError {
    #[error("the runner must start as root of its container")]
    NotRoot,
    #[error("the step {step} was refused ({kind:?})")]
    Step {
        step: &'static str,
        kind: io::ErrorKind,
    },
    #[error("the capabilities after the change are not the three of K12")]
    Kept,
}

fn step(step: &'static str, result: rustix::io::Result<()>) -> Result<(), PrivilegeError> {
    result.map_err(|error| PrivilegeError::Step {
        step,
        kind: io::Error::from(error).kind(),
    })
}

/// Becomes `supervisor`, with the three capabilities of [`KEPT`] and nothing to inherit.
///
/// # Errors
/// [`PrivilegeError`] when the process is not root or the kernel refuses a step; the runner then
/// stops.
pub fn become_supervisor(supervisor: Identity) -> Result<(), PrivilegeError> {
    if !rustix::process::geteuid().is_root() {
        return Err(PrivilegeError::NotRoot);
    }
    let (uid, gid) = (Uid::from_raw(supervisor.0), Gid::from_raw(supervisor.0));
    step("keep capabilities", set_keep_capabilities(true))?;
    step("groups", set_thread_groups(&[]))?;
    step("group", set_thread_res_gid(gid, gid, gid))?;
    step("user", set_thread_res_uid(uid, uid, uid))?;
    step("end of keep capabilities", set_keep_capabilities(false))?;
    let sets = CapabilitySets {
        effective: KEPT,
        permitted: KEPT,
        inheritable: CapabilitySet::empty(),
    };
    step("capabilities", set_capabilities(None, sets))?;
    step("ambient capabilities", clear_ambient_capability_set())?;
    step("no new privileges", set_no_new_privs(true))?;
    step(
        "not dumpable",
        set_dumpable_behavior(DumpableBehavior::NotDumpable),
    )?;
    let now = capabilities(None).map_err(|error| PrivilegeError::Step {
        step: "read capabilities",
        kind: io::Error::from(error).kind(),
    })?;
    if now == sets {
        Ok(())
    } else {
        Err(PrivilegeError::Kept)
    }
}

/// The capability sets of a process, from the text of `/proc/<pid>/status`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub inheritable: u64,
    pub permitted: u64,
    pub effective: u64,
    pub ambient: u64,
}

impl Held {
    /// The process holds no capability, and none can come back at an `exec`.
    #[must_use]
    pub const fn none(&self) -> bool {
        self.inheritable == 0 && self.permitted == 0 && self.effective == 0 && self.ambient == 0
    }
}

/// The sets of `CapInh`, `CapPrm`, `CapEff` and `CapAmb`.
#[must_use]
pub fn held(status: &str) -> Option<Held> {
    let set = |name: &str| {
        let line = status.lines().find_map(|line| line.strip_prefix(name))?;
        u64::from_str_radix(line.trim(), 16).ok()
    };
    Some(Held {
        inheritable: set("CapInh:")?,
        permitted: set("CapPrm:")?,
        effective: set("CapEff:")?,
        ambient: set("CapAmb:")?,
    })
}

/// What the process `pid` holds.
///
/// # Errors
/// An I/O error when the process is gone or its status cannot be read.
pub fn held_by(pid: u32) -> io::Result<Held> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status"))?;
    held(&status).ok_or_else(|| io::ErrorKind::InvalidData.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUS: &str = "Name:\tclaude\nUid:\t10100\t10100\t10100\t10100\n\
        CapInh:\t0000000000000000\nCapPrm:\t0000000000000000\nCapEff:\t0000000000000000\n\
        CapBnd:\t00000000000000e0\nCapAmb:\t0000000000000000\n";

    #[test]
    fn k12_2_2_a_run_with_empty_sets_holds_no_capability() {
        let held = held(STATUS).expect("the sets");
        assert!(held.none());
        let kept = STATUS.replace("CapEff:\t0000000000000000", "CapEff:\t00000000000000c0");
        assert!(!super::held(&kept).expect("the sets").none());
        assert_eq!(super::held("Name:\tx\n"), None);
    }

    /// The supervisor clears its inheritable and ambient sets (as here, on this thread); a child
    /// that it starts then holds no capability, whatever the sets of the host session were.
    #[test]
    fn k12_2_2_a_child_of_a_cleared_thread_holds_no_capability() {
        let now = capabilities(None).expect("the sets");
        set_capabilities(
            None,
            CapabilitySets {
                inheritable: CapabilitySet::empty(),
                ..now
            },
        )
        .expect("cleared");
        clear_ambient_capability_set().expect("cleared");
        let mut child = std::process::Command::new("sleep")
            .arg("5")
            .spawn()
            .expect("a child");
        let held = held_by(child.id()).expect("its sets");
        child.kill().expect("killed");
        child.wait().expect("reaped");
        if now.permitted.is_empty() {
            assert!(held.none(), "{held:?}");
        } else {
            assert_eq!((held.inheritable, held.ambient), (0, 0), "{held:?}");
        }
    }

    #[test]
    fn k12_2_2_the_supervisor_change_refuses_a_process_that_is_not_root() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        assert_eq!(
            become_supervisor(Identity(10_003)),
            Err(PrivilegeError::NotRoot)
        );
    }
}
