//! The daemon's side of the trust cases it shares with the desktop shell (`tests/trust-cases.txt`).

use super::plan::Target;
use super::trust::{Installer, Stat, folder_trusted};
use daemon_core::unix_accounts::private_group;

include!("../../tests/trust-cases/parse.rs");

#[test]
fn met_019_every_row_of_the_trust_table_gets_the_daemon_s_answer() {
    let cases = cases();
    assert!(cases.len() >= 20, "the table is read");
    for case in cases {
        // `install` stops when /etc/passwd cannot be read; an empty file is the nearest input.
        let passwd = case.passwd.as_deref().unwrap_or("");
        let private = private_group(case.uid, passwd, case.group_file.as_deref());
        assert_eq!(private, case.private, "{}: private group", case.name);
        let by = Installer {
            target: Target::User,
            uid: case.uid,
            private_group: private,
        };
        let stat = Stat {
            mode: case.mode,
            owner: case.owner,
            group: case.group,
            acl: case.acl,
        };
        assert_eq!(folder_trusted(stat, by), case.daemon, "{}", case.name);
        assert_eq!(
            case.differs,
            case.daemon != case.shell,
            "{}: DIFF mark",
            case.name
        );
    }
}
