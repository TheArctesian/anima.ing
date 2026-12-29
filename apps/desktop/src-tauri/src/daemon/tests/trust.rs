//! The folder rule, held to the daemon's answers by the table `crates/daemon/tests/trust-cases.txt`.

use daemon_core::unix_accounts::private_group;

use crate::daemon::trust::{Stat, User, folder_trusted};

include!("../../../../../../crates/daemon/tests/trust-cases/parse.rs");

#[test]
fn met_019_every_row_of_the_trust_table_gets_the_shell_s_answer() {
    let cases = cases();
    assert!(cases.len() >= 20, "the table is read");
    for case in cases {
        let private = case
            .passwd
            .as_deref()
            .and_then(|passwd| private_group(case.uid, passwd, case.group_file.as_deref()));
        assert_eq!(private, case.private, "{}: private group", case.name);
        let by = User {
            uid: case.uid,
            private_group: private,
        };
        let stat = Stat {
            mode: case.mode,
            owner: case.owner,
            group: case.group,
            acl: case.acl,
        };
        assert_eq!(folder_trusted(stat, by), case.shell, "{}", case.name);
    }
}

#[test]
fn met_019_the_shell_never_trusts_what_the_daemon_refuses() {
    for case in cases() {
        assert!(
            !case.shell || case.daemon,
            "{}: the shell is looser than the daemon's install check",
            case.name
        );
        assert_eq!(
            case.differs,
            case.daemon != case.shell,
            "{}: DIFF mark",
            case.name
        );
    }
}
