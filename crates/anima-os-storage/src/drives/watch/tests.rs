use super::*;
use std::os::unix::fs::symlink;

const NEVER: [u64; 0] = [];

fn look(members: &[(u64, bool, u64)], connected: usize) -> Look {
    let members = members
        .iter()
        .map(|(number, works, errors)| {
            let member = Member {
                works: *works,
                errors: *errors,
            };
            (*number, member)
        })
        .collect();
    Look { members, connected }
}

fn good() -> Look {
    look(&[(1, true, 0), (2, true, 0)], 2)
}

fn minutes(count: u64) -> Duration {
    Duration::from_secs(count * 60)
}

/// The time of the saved reading, as a number that a new one raises.
fn saved(count: u64) -> impl Fn() -> Option<SystemTime> {
    move || Some(SystemTime::UNIX_EPOCH + Duration::from_secs(count))
}

/// In which of these minutes a reading is asked for.
fn asked(watch: &mut Watch, look: &Look, range: std::ops::Range<u64>, file: u64) -> Vec<u64> {
    range
        .filter(|minute| watch.wants(look, minutes(*minute), saved(file)))
        .collect()
}

#[test]
fn nothing_new_asks_for_nothing() {
    let mut watch = Watch::default();
    assert_eq!(asked(&mut watch, &good(), 0..1000, 1), NEVER);
}

#[test]
fn one_drive_is_not_watched() {
    let mut watch = Watch::default();
    assert_eq!(asked(&mut watch, &look(&[(1, true, 0)], 1), 0..5, 1), NEVER);
    assert_eq!(
        asked(&mut watch, &look(&[(1, true, 9)], 1), 5..90, 1),
        NEVER
    );
    // A second one is news.
    assert_eq!(asked(&mut watch, &good(), 90..99, 1), [90]);
}

#[test]
fn a_lost_drive_asks_once_and_so_does_its_return() {
    let unplugged = look(&[(1, true, 0), (2, true, 0)], 1);
    let missing = look(&[(1, true, 0), (2, false, 0)], 2);
    for lost in [unplugged, missing] {
        let mut watch = Watch::default();
        assert_eq!(asked(&mut watch, &good(), 0..3, 1), NEVER);
        assert!(watch.wants(&lost, minutes(3), saved(1)));
        assert_eq!(asked(&mut watch, &lost, 4..1000, 2), NEVER);
        assert_eq!(asked(&mut watch, &good(), 1000..1005, 2), [1000]);
    }
}

#[test]
fn a_drive_that_was_lost_before_the_watch_began_asks_once() {
    let mut watch = Watch::default();
    let lost = look(&[(1, true, 0), (2, false, 0)], 1);
    assert!(watch.wants(&lost, minutes(0), saved(1)));
    assert_eq!(asked(&mut watch, &lost, 1..1000, 2), NEVER);
}

#[test]
fn the_first_error_asks_at_once_and_more_of_them_once_an_hour() {
    let mut watch = Watch::default();
    assert!(!watch.wants(&good(), minutes(0), saved(0)));
    let minutes: Vec<_> = (1..150)
        .filter(|minute| {
            let worse = look(&[(1, true, 0), (2, true, *minute)], 2);
            watch.wants(&worse, minutes(*minute), saved(*minute))
        })
        .collect();
    assert_eq!(minutes, [1, 61, 121]);
}

#[test]
fn a_lost_drive_does_not_wait_behind_its_errors() {
    let mut watch = Watch::default();
    assert!(!watch.wants(&good(), minutes(0), saved(0)));
    let errors = look(&[(1, true, 0), (2, true, 4)], 2);
    assert!(watch.wants(&errors, minutes(1), saved(1)));
    let lost = look(&[(1, true, 0), (2, true, 4)], 1);
    assert!(watch.wants(&lost, minutes(2), saved(2)));
}

#[test]
fn a_reading_that_fails_is_tried_three_times_and_no_more() {
    let mut watch = Watch::default();
    let lost = look(&[(1, true, 0), (2, false, 0)], 1);
    assert_eq!(asked(&mut watch, &lost, 0..1000, 1), [0, 10, 20]);
}

#[test]
fn the_kernel_tells_about_a_member_and_a_link_that_leads_nowhere() {
    let folder = std::env::temp_dir().join(format!("anima-look-{}", std::process::id()));
    let member = |number: &str, missing: &str, errors: &str| {
        let member = folder.join("devinfo").join(number);
        fs::create_dir_all(&member).expect("a folder");
        fs::write(member.join("missing"), missing).expect("a file");
        fs::write(member.join("writeable"), "1\n").expect("a file");
        fs::write(member.join("error_stats"), errors).expect("a file");
    };
    member("1", "0\n", "write_errs 1\nread_errs 2\nflush_errs 0\n");
    member("2", "1\n", "invalid\n");
    fs::create_dir_all(folder.join("devices")).expect("a folder");
    symlink(&folder, folder.join("devices/vda2")).expect("a link");
    symlink(folder.join("gone"), folder.join("devices/vdb2")).expect("a link");
    let found = look::at(&folder);
    fs::remove_dir_all(&folder).expect("an empty folder");
    assert_eq!(found, Some(look(&[(1, true, 3), (2, false, 0)], 1)));
    assert_eq!(look::at(&folder), None);
}

#[test]
fn the_system_is_the_last_btrfs_mount_at_its_place() {
    let mounts = "30 1 0:25 /@persist /persist rw,relatime shared:1 - btrfs /dev/vda2 rw,degraded\n\
        31 30 8:1 / /persist/volumes/x rw - ext4 /dev/sda1 rw\n";
    assert_eq!(look::source(mounts, "/persist"), Some("/dev/vda2"));
    assert_eq!(look::source(mounts, "/persist/volumes/x"), None);
}
