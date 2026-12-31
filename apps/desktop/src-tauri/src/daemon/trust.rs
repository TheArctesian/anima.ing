//! Whether a folder on the daemon binary's path can be changed only by root or the installing user (MET-019).
//! The folder rule copies the daemon's user-unit rule (`crates/daemon/src/units/trust.rs`), as the shell cannot depend on the daemon crate, and is never looser: the shell hands the code to the binary before the daemon's own check runs.
//! It is stricter for sticky folders that others or a shared group can write; `crates/daemon/tests/trust-cases.txt` pins both rules (rows `DIFF`).

/// With a POSIX access ACL the group bits of the mode are the ACL's mask, which named users and groups get too.
#[derive(Clone, Copy, Debug)]
pub struct Stat {
    pub mode: u32,
    pub owner: u32,
    pub group: u32,
    pub acl: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct User {
    pub uid: u32,
    pub private_group: Option<u32>,
}

fn group_write_safe(stat: Stat, by: User) -> bool {
    stat.mode & 0o020 == 0
        || (stat.owner == by.uid && by.private_group == Some(stat.group) && !stat.acl)
}

/// Whether a folder may hold, or lie above, the binary the user's unit starts at each login.
pub fn folder_trusted(stat: Stat, by: User) -> bool {
    (stat.owner == by.uid || stat.owner == 0)
        && stat.mode & 0o002 == 0
        && group_write_safe(stat, by)
}
