use std::{net::IpAddr, path::Path};

use super::{Account, Setup, free_range, has_range, off_steps, on_steps, uid_in};
use crate::units::{launcher::Elevation, step::Step};

const HUB: [IpAddr; 2] = [
    IpAddr::V4(std::net::Ipv4Addr::new(203, 0, 113, 7)),
    IpAddr::V6(std::net::Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 7)),
];

fn setup() -> Setup<'static> {
    Setup {
        program: Path::new("/opt/anima/anima-jobs"),
        daemon_uid: 1000,
        hub: &HUB,
    }
}

fn lines(steps: &[Step]) -> Vec<String> {
    steps
        .iter()
        .map(|step| format!("{} {}", step.program, step.args.join(" ")))
        .collect()
}

#[test]
fn pro_065_the_jobs_program_is_found_by_its_user_in_the_passwd_file() {
    let passwd = "root:x:0:0:root:/root:/bin/bash\n\
                  anima-jobs-old:x:997:997::/var/lib/x:/usr/sbin/nologin\n\
                  anima-jobs:x:996:996::/var/lib/anima-jobs:/usr/sbin/nologin\n";
    assert_eq!(uid_in(passwd, "anima-jobs"), Some(996));
    assert_eq!(uid_in(passwd, "nobody"), None);
    assert_eq!(
        uid_in("anima-jobs:x:many:1::/:/bin/false\n", "anima-jobs"),
        None
    );
}

#[test]
fn pro_065_the_range_of_the_jobs_overlaps_no_range_of_a_person() {
    let users = "ada:100000:65536\nbob:165536:65536\n";
    let groups = "ada:100000:65536\ncarl:300000:1000\n";
    let start = free_range(users, groups).expect("a range");
    assert_eq!(start % 65536, 0);
    assert!(start >= 301_000);
    assert_eq!(free_range("", ""), Some(131_072));
    assert_eq!(free_range("x:4294900000:65536\n", ""), None);
    assert!(has_range(users, "bob") && !has_range(users, "anima-jobs"));
}

#[test]
fn sf_jobsadmin_on_makes_the_user_its_range_and_the_unit_with_fixed_commands_only() {
    let account = Account {
        exists: false,
        range: Some(196_608),
    };
    let shown = lines(&on_steps(Elevation::Root, &setup(), account));
    assert!(shown[0].starts_with("/usr/sbin/useradd --system"));
    assert!(shown[0].ends_with("--shell /usr/sbin/nologin anima-jobs"));
    assert_eq!(
        shown[1],
        "/usr/sbin/usermod --add-subuids 196608-262143 --add-subgids 196608-262143 anima-jobs"
    );
    assert!(shown.iter().any(|line| {
        line.ends_with("-m 0755 /opt/anima/anima-jobs /usr/local/libexec/anima/anima-jobs")
    }));
    assert!(shown.contains(
        &"/usr/local/libexec/anima/anima-jobs setup 1000 203.0.113.7 2001:db8::7".to_owned()
    ));
    assert!(shown.contains(&"/usr/bin/systemctl revert anima-jobs.service".to_owned()));
    // No file of the person but the checked program reaches root.
    assert!(!shown.iter().any(|line| line.contains("/tmp")));
    assert_eq!(
        shown.last().map(String::as_str),
        Some("/usr/bin/systemctl restart anima-jobs.service")
    );
    let again = Account {
        exists: true,
        range: None,
    };
    let shown = lines(&on_steps(Elevation::Root, &setup(), again));
    assert!(
        !shown
            .iter()
            .any(|line| line.contains("useradd") || line.contains("usermod"))
    );
}

#[test]
fn pro_066_off_stops_the_unit_first_removes_what_jobs_left_and_keeps_the_user() {
    let steps = off_steps(Elevation::Root);
    assert!(steps[0].may_fail);
    let shown = lines(&steps);
    assert_eq!(
        shown[0],
        "/usr/bin/systemctl disable --now anima-jobs.service anima-jobs-deny.path"
    );
    assert_eq!(
        shown[2],
        "/usr/bin/rm -rf --one-file-system -- /var/lib/anima-jobs /var/lib/anima-jobs-disk"
    );
    assert!(shown[3].contains("/etc/systemd/system/anima-jobs-deny.service"));
    assert!(!shown.iter().any(|line| line.contains("userdel")));
}
