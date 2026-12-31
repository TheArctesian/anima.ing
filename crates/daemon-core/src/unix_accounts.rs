//! The accounts and the groups of a computer, as `/etc/passwd` and `/etc/group` spell them (MET-019).

/// One line of `/etc/passwd`.
pub struct Account<'a> {
    pub name: &'a str,
    pub uid: u32,
    pub gid: u32,
}

fn account(line: &str) -> Option<Account<'_>> {
    let mut fields = line.split(':');
    let name = fields.next()?;
    let uid = fields.nth(1)?.trim().parse().ok()?;
    let gid = fields.next()?.trim().parse().ok()?;
    Some(Account { name, uid, gid })
}

/// The lines that read as an account; the others are passed over.
pub fn accounts(passwd: &str) -> impl Iterator<Item = Account<'_>> {
    passwd.lines().filter_map(account)
}

/// The primary group of `uid` when only that user is in it: named as the user, with no other member
/// and the primary group of no other account; `umask 002` homes rely on such a group.
/// Only the two files are read, not other NSS sources, so a file or a line that does not read
/// means no private group.
#[must_use]
pub fn private_group(uid: u32, passwd: &str, group: Option<&str>) -> Option<u32> {
    let group = group?;
    if passwd
        .lines()
        .any(|line| !line.is_empty() && account(line).is_none())
    {
        return None;
    }
    let user = accounts(passwd).find(|account| account.uid == uid)?;
    if accounts(passwd).any(|account| account.gid == user.gid && account.uid != uid) {
        return None;
    }
    let mut found = false;
    for line in group.lines().filter(|line| !line.is_empty()) {
        let mut fields = line.split(':');
        let (Some(name), Some(gid), members) = (fields.next(), fields.nth(1), fields.next()) else {
            return None;
        };
        let Ok(gid) = gid.trim().parse::<u32>() else {
            return None;
        };
        if gid != user.gid {
            continue;
        }
        let only_user = members
            .unwrap_or("")
            .split(',')
            .all(|member| member.is_empty() || member == user.name);
        if name != user.name || !only_user {
            return None;
        }
        found = true;
    }
    found.then_some(user.gid)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWD: &str = "root:x:0:0::/root:/bin/bash\nada:x:1000:1000::/home/ada:/bin/bash\nbob:x:1001:1001::/home/bob:/bin/bash\nweb:x:33:100::/:/bin/false\neve:x:1002:100::/home/eve:/bin/bash\n";
    const GROUP: &str =
        "root:x:0:\nadm:x:4:ada,bob\nada:x:1000:\nbob:x:1001:bob,ada\nusers:x:100:\n";

    #[test]
    fn met_019_a_private_group_is_the_user_s_own_named_and_shared_with_no_one() {
        assert_eq!(private_group(1000, PASSWD, Some(GROUP)), Some(1000));
        assert_eq!(
            private_group(1001, PASSWD, Some(GROUP)),
            None,
            "lists ada too"
        );
        assert_eq!(
            private_group(1002, PASSWD, Some(GROUP)),
            None,
            "users is shared"
        );
        assert_eq!(private_group(4242, PASSWD, Some(GROUP)), None, "no account");
        assert_eq!(
            private_group(1000, PASSWD, Some("root:x:0:\n")),
            None,
            "no group line"
        );
        let renamed = GROUP.replace("ada:x:1000:", "devs:x:1000:");
        assert_eq!(
            private_group(1000, PASSWD, Some(&renamed)),
            None,
            "not named as the user"
        );
        let shared = format!("{PASSWD}mallory:x:1003:1000::/:/bin/sh\n");
        assert_eq!(
            private_group(1000, &shared, Some(GROUP)),
            None,
            "another account's primary"
        );
        let twice = format!("{GROUP}staff:x:1000:bob\n");
        assert_eq!(
            private_group(1000, PASSWD, Some(&twice)),
            None,
            "another name, same gid"
        );
    }

    #[test]
    fn met_019_a_private_group_is_none_when_a_line_does_not_read_or_group_cannot_be_read() {
        assert_eq!(private_group(1000, PASSWD, None), None, "no /etc/group");
        let spaced = GROUP.replace("ada:x:1000:", "ada:x: 1000 :");
        assert_eq!(
            private_group(1000, PASSWD, Some(&spaced)),
            Some(1000),
            "trimmed"
        );
        let odd = format!("{GROUP}mallory:x:10x0:ada,mallory\n");
        assert_eq!(
            private_group(1000, PASSWD, Some(&odd)),
            None,
            "a gid that does not read"
        );
        let short = format!("{GROUP}mallory\n");
        assert_eq!(
            private_group(1000, PASSWD, Some(&short)),
            None,
            "a group line too short"
        );
        let broken = format!("{PASSWD}mallory:x:1003:1000x::/:/bin/sh\n");
        assert_eq!(
            private_group(1000, &broken, Some(GROUP)),
            None,
            "a passwd line too odd"
        );
    }
}
