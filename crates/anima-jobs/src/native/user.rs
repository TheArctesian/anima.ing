//! The build user of a Mac (PRO-022, PRO-068): a user of its own group, not root, not the user of
//! the daemon, not an administrator. Each of its processes starts with its own group only, as the
//! standard library drops each other group when root starts a program as a different user.

use std::{
    os::unix::process::CommandExt as _,
    process::{Command, Stdio},
};

use daemon_core::work::native::{BUILD_USER, HOME, PATH};

/// The groups of a Mac that the build user must not have as its group: `wheel`, `staff` (the group
/// of the people and of their home folders) and `admin`.
const GROUPS_OF_PEOPLE: [u32; 3] = [0, 20, 80];

/// The names of the same groups, for the check of membership.
const NAMES_OF_GROUPS_OF_PEOPLE: [&str; 3] = ["wheel", "staff", "admin"];

const DSEDITGROUP: &str = "/usr/sbin/dseditgroup";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildUser {
    pub uid: u32,
    pub gid: u32,
}

impl BuildUser {
    /// The build user of this Mac; `None` when the admin step did not make it, or when it is root,
    /// the user of the daemon, or a user of a group of the people.
    #[must_use]
    pub fn find(daemon_uid: u32) -> Option<Self> {
        let user = nix::unistd::User::from_name(BUILD_USER).ok()??;
        let (uid, gid) = (user.uid.as_raw(), user.gid.as_raw());
        let holds = uid != 0 && uid != daemon_uid && !GROUPS_OF_PEOPLE.contains(&gid);
        holds.then_some(Self { uid, gid })
    }

    /// Whether the build user is a member of a group of the people, also through a nested group,
    /// as `staff` can hold `localaccounts`: a program that launchd or `sudo`
    /// starts as the build user gets each such group. A check that cannot run says yes, so that the
    /// machine takes no job.
    pub async fn has_group_of_people(self) -> bool {
        for group in NAMES_OF_GROUPS_OF_PEOPLE {
            let mut check = tokio::process::Command::new(DSEDITGROUP);
            check
                .args(["-o", "checkmember", "-m", BUILD_USER, group])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .kill_on_drop(true);
            if check.status().await.map_or(true, |status| status.success()) {
                return true;
            }
        }
        false
    }

    /// A program that runs as the build user, with its own group only, no input, and an
    /// environment of only its home folder, its name and the fixed search path.
    #[must_use]
    pub fn command(self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .uid(self.uid)
            .gid(self.gid)
            .env_clear()
            .env("PATH", PATH)
            .env("HOME", HOME)
            .env("USER", BUILD_USER)
            .env("LOGNAME", BUILD_USER)
            .env("LANG", "en_US.UTF-8")
            .stdin(Stdio::null());
        command
    }
}
