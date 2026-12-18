//! The fetch process becomes the account of the daemon by itself, as its first step (S1 of the U28
//! review). Root starts it as root, with no output and an empty environment, so no process of the
//! account exists before these steps end:
//!
//! 1. a new session, so the process has no controlling terminal: it cannot open `/dev/tty`, so
//!    it cannot type into the operator's root shell (`TIOCSTI`) or write to the operator's screen;
//! 2. no groups, then the group, then the user of the account. Each step is a system call for one
//!    thread, so the process must have one thread (it is checked). Then the process makes itself
//!    "not dumpable", so the account cannot trace it or read its memory: the change of the user
//!    does so only while `fs.suid_dumpable` is 0. It checks that it holds no capability in its
//!    effective and permitted sets (U11 final pass, B9);
//! 3. no new privileges, and the signal `SIGKILL` when root ends; if root ended already, the
//!    process ends at once.
//!
//! The workspace forbids `unsafe`, so `Command::pre_exec` is not used: these calls are the safe
//! calls of rustix in the new process.

use std::io;

use rustix::process::{DumpableBehavior, Gid, Pid, Signal, Uid};

/// The account of the daemon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Account {
    pub uid: u32,
    pub gid: u32,
}

/// Starts a new session: the process has no controlling terminal after it.
///
/// # Errors
/// The error of `setsid` (a process that leads its process group cannot start a session).
pub fn leave_terminal() -> io::Result<()> {
    rustix::process::setsid()?;
    Ok(())
}

/// Leaves the terminal, then takes `account` for good, then ends with root: the steps of the
/// module, in their order. `root` is the process id of root, which started this one.
///
/// # Errors
/// `PermissionDenied` for the account of root, a second thread or a root that ended; else the
/// error of the first call that fails. The caller then ends at once.
pub fn take_on(account: Account, root: u32) -> io::Result<()> {
    if account.uid == 0 || account.gid == 0 || !one_thread() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    leave_terminal()?;
    let gid = Gid::from_raw(account.gid);
    let uid = Uid::from_raw(account.uid);
    rustix::thread::set_thread_groups(&[])?;
    rustix::thread::set_thread_res_gid(gid, gid, gid)?;
    rustix::thread::set_thread_res_uid(uid, uid, uid)?;
    if rustix::process::getuid() != uid || rustix::process::geteuid() != uid {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    rustix::process::set_dumpable_behavior(DumpableBehavior::NotDumpable)?;
    if !no_capabilities() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    rustix::thread::set_no_new_privs(true)?;
    // After the change of the user: the kernel clears this signal when the credentials change.
    rustix::process::set_parent_process_death_signal(Some(Signal::KILL))?;
    if i64::from(Pid::as_raw(rustix::process::getppid())) != i64::from(root) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

/// Whether this process has one thread (`Threads:` of `/proc/self/status`).
fn one_thread() -> bool {
    std::fs::read_to_string("/proc/self/status").is_ok_and(|status| {
        status
            .lines()
            .any(|line| line.split_whitespace().eq(["Threads:", "1"]))
    })
}

/// Whether this process holds no capability in its effective and its permitted set.
fn no_capabilities() -> bool {
    std::fs::read_to_string("/proc/self/status").is_ok_and(|status| holds_no_capability(&status))
}

/// Whether the text of `/proc/<pid>/status` gives an empty effective and permitted capability set
/// (`CapEff:` and `CapPrm:` are 0). A text with no such line, or another form, is `false`.
#[must_use]
pub fn holds_no_capability(status: &str) -> bool {
    ["CapEff:", "CapPrm:"].iter().all(|name| {
        status.lines().any(|line| {
            let mut words = line.split_whitespace();
            words.next() == Some(*name)
                && words
                    .next()
                    .is_some_and(|set| u64::from_str_radix(set, 16) == Ok(0))
                && words.next().is_none()
        })
    })
}
