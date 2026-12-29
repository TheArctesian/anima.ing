//! Whether a file or folder the unit relies on can be changed only by root or the installing user (MET-019).

use super::plan::Target;

/// With a POSIX ACL the group bits of the mode are the ACL's mask, which named users and groups get too.
/// macOS ACLs (`chmod +a`) do not show in the mode and are not read.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stat {
    pub mode: u32,
    pub owner: u32,
    pub group: u32,
    pub acl: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Installer {
    pub target: Target,
    pub uid: u32,
    pub private_group: Option<u32>,
}

fn group_write_safe(stat: Stat, by: Installer) -> bool {
    stat.mode & 0o020 == 0
        || (stat.owner == by.uid && by.private_group == Some(stat.group) && !stat.acl)
}

/// The desktop shell keeps a copy of the user rule that may be stricter, not looser (`tests/trust-cases.txt`).
pub(super) fn folder_trusted(stat: Stat, by: Installer) -> bool {
    match by.target {
        Target::User => {
            let owner = stat.owner == by.uid || stat.owner == 0;
            let sticky = stat.mode & 0o1000 != 0;
            owner && (sticky || (stat.mode & 0o002 == 0 && group_write_safe(stat, by)))
        }
        Target::System => stat.owner == 0 && stat.mode & 0o022 == 0,
    }
}

pub(super) fn binary_trusted(stat: Stat, by: Installer) -> bool {
    match by.target {
        Target::User => {
            (stat.owner == by.uid || stat.owner == 0)
                && stat.mode & 0o002 == 0
                && group_write_safe(stat, by)
        }
        Target::System => stat.owner == 0 && stat.mode & 0o022 == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn stat(mode: u32, owner: u32, group: u32) -> Stat {
        Stat {
            mode,
            owner,
            group,
            acl: false,
        }
    }

    const ADA: Installer = Installer {
        target: Target::User,
        uid: 1000,
        private_group: Some(1000),
    };

    #[test]
    fn met_019_an_acl_makes_group_write_untrusted_even_in_the_private_group() {
        let with_acl = Stat {
            acl: true,
            ..stat(0o040_775, 1000, 1000)
        };
        assert!(
            !folder_trusted(with_acl, ADA),
            "setfacl -m u:nobody:rwx shows as 0775"
        );
        let binary = Stat {
            acl: true,
            ..stat(0o100_775, 1000, 1000)
        };
        assert!(!binary_trusted(binary, ADA));
        let masked = Stat {
            acl: true,
            ..stat(0o040_755, 1000, 1000)
        };
        assert!(
            folder_trusted(masked, ADA),
            "a mask without write lets no one else write"
        );
    }

    #[test]
    fn met_019_a_binary_from_umask_002_is_trusted_and_one_others_can_write_is_not() {
        assert!(
            binary_trusted(stat(0o100_775, 1000, 1000), ADA),
            "cargo under umask 002"
        );
        assert!(!binary_trusted(stat(0o100_775, 1000, 4), ADA), "group adm");
        assert!(binary_trusted(stat(0o100_755, 1000, 4), ADA));
        assert!(binary_trusted(stat(0o100_755, 0, 0), ADA));
        assert!(!binary_trusted(stat(0o100_777, 1000, 1000), ADA));
        assert!(!binary_trusted(stat(0o100_755, 1001, 1001), ADA));
        let root = Installer {
            target: Target::System,
            uid: 0,
            private_group: Some(0),
        };
        assert!(binary_trusted(stat(0o100_755, 0, 0), root));
        assert!(!binary_trusted(stat(0o100_775, 0, 0), root));
        assert!(!binary_trusted(stat(0o100_755, 1000, 1000), root));
    }

    #[test]
    fn met_019_a_folder_others_can_replace_in_is_not_trusted_and_the_system_unit_wants_root_s() {
        assert!(folder_trusted(stat(0o040_755, 1000, 1000), ADA));
        assert!(
            folder_trusted(stat(0o041_777, 0, 0), ADA),
            "sticky, like /tmp"
        );
        assert!(!folder_trusted(stat(0o040_777, 0, 0), ADA));
        assert!(!folder_trusted(stat(0o040_702, 1000, 1000), ADA));
        assert!(
            !folder_trusted(stat(0o040_755, 1001, 1001), ADA),
            "another user's"
        );
        assert!(
            !folder_trusted(stat(0o041_777, 1001, 1001), ADA),
            "another user's sticky folder: its owner may still rename what is in it"
        );
        let root = Installer {
            target: Target::System,
            uid: 0,
            private_group: Some(0),
        };
        assert!(folder_trusted(stat(0o040_755, 0, 0), root));
        assert!(
            !folder_trusted(stat(0o040_755, 1000, 0), root),
            "not root's"
        );
        assert!(
            !folder_trusted(stat(0o040_775, 0, 0), root),
            "group may write"
        );
        assert!(
            !folder_trusted(stat(0o041_777, 0, 0), root),
            "sticky is not enough"
        );
    }
}
