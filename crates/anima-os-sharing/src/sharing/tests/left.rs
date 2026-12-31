//! What Samba, or a stranger in it, can leave in the directory of the passwords.
use std::{
    fs,
    os::unix::fs::{PermissionsExt as _, symlink},
    path::Path,
    sync::mpsc,
    time::Duration,
};

use super::{ANNA, House, State};
use crate::{people::Right, sharing::world::HOME};

/// Something wrote into the file of the passwords, such as Samba for a computer that asked it to.
#[test]
fn a_password_that_is_not_from_the_record_goes() {
    let (mut house, _) = House::with_anna();
    let path = house.path("run/keys/smbpasswd");
    let good = std::fs::read_to_string(&path).unwrap();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    // Only the time.
    std::fs::write(&path, good.replace("LCT-60000000", "LCT-61000000")).unwrap();
    house.sharing.follow().unwrap();
    assert!(house.world.is_open(&connection));
    let key = good.split(':').nth(3).unwrap();
    for wrong in [
        good.replace(key, &"0".repeat(32)),
        String::new(),
        good.replace(":60700:", ":0:"),
    ] {
        std::fs::write(&path, wrong).unwrap();
        house.sharing.follow().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), good);
    }
    assert!(!house.world.is_open(&connection));
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
}

fn pipe(at: &Path) {
    let made = std::process::Command::new("mkfifo").arg(at).status();
    assert!(made.unwrap().success());
}

/// The look ends, and Samba starts again with the passwords of the record.
#[test]
fn a_thing_that_is_no_file_goes_and_nothing_waits_for_it() {
    let things: [fn(&Path); 6] = [
        pipe,
        |at| symlink("/dev/zero", at).unwrap(),
        |at| symlink(at.with_file_name("none"), at).unwrap(),
        |at| fs::File::create(at).unwrap().set_len(1 << 40).unwrap(),
        |at| fs::create_dir_all(at.join("deep/er")).unwrap(),
        |at| {
            // The right passwords, but the name leads to another place.
            let other = at.with_file_name("other");
            fs::write(&other, fs::read(at.with_file_name("kept")).unwrap()).unwrap();
            symlink(other, at).unwrap();
        },
    ];
    for (number, thing) in things.into_iter().enumerate() {
        let (sent, ended) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut house, _) = House::with_anna();
            let path = house.path("run/keys/smbpasswd");
            let good = fs::read_to_string(&path).unwrap();
            let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
            fs::rename(&path, path.with_file_name("kept")).unwrap();
            thing(&path);
            assert_eq!(house.sharing.follow().unwrap(), State::On);
            assert!(!house.world.is_open(&connection));
            assert!(fs::symlink_metadata(&path).unwrap().is_file());
            assert_eq!(fs::read_to_string(&path).unwrap(), good);
            assert_eq!(fs::read_dir(house.path("run/keys")).unwrap().count(), 1);
            sent.send(()).unwrap();
        });
        let ended = ended.recv_timeout(Duration::from_secs(20));
        assert!(ended.is_ok(), "{number}");
    }
}

/// Something has the name of the next new file, so that no change can be written.
#[test]
fn a_name_that_is_taken_stops_no_later_change() {
    let things: [fn(&Path); 3] = [
        |at| fs::create_dir_all(at.join("deep")).unwrap(),
        pipe,
        |at| symlink("/etc/passwd", at).unwrap(),
    ];
    for thing in things {
        let (mut house, anna) = House::with_anna();
        thing(&house.path("run/keys/smbpasswd.pending"));
        // It only adds, so Samba keeps running and the directory is not emptied.
        let both = [(house.films, "write"), (house.photos, "read")];
        assert_eq!(house.set_folders(anna, &both).unwrap()["state"], "failed");
        assert!(!house.world.has_samba());
        assert_eq!(house.sharing.follow().unwrap(), State::On);
        assert_eq!(house.right(ANNA, "Photos"), Some(Right::Read));
        thing(&house.path("run/keys/smbpasswd.pending"));
        house.set_folders(anna, &[(house.films, "read")]).unwrap();
        assert_eq!(house.right(ANNA, "Films"), Some(Right::Read));
        assert_eq!(house.right(ANNA, "Photos"), None);
    }
}

#[test]
fn a_link_in_the_directory_leads_to_no_loss() {
    let (mut house, anna) = House::with_anna();
    let outside = house.path("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("file"), "keep").unwrap();
    symlink(&outside, house.path("run/keys/link")).unwrap();
    fs::create_dir(house.path("run/keys/inner")).unwrap();
    symlink(&outside, house.path("run/keys/inner/link")).unwrap();
    house.set_folders(anna, &[]).unwrap();
    assert_eq!(fs::read_to_string(outside.join("file")).unwrap(), "keep");
    // Also the passwords are gone when nothing is shared.
    assert_eq!(fs::read_dir(house.path("run/keys")).unwrap().count(), 0);
}

/// The keys were written, and the next file could not be.
#[test]
fn a_write_that_fails_leaves_no_password() {
    let (mut house, anna) = House::with_anna();
    let other = house.path("run/samba/smb.pending");
    fs::create_dir(&other).unwrap();
    let less = [(house.films, "read")];
    assert_eq!(house.set_folders(anna, &less).unwrap()["state"], "failed");
    assert_eq!(fs::read_dir(house.path("run/keys")).unwrap().count(), 0);
    fs::remove_dir(&other).unwrap();
    assert_eq!(house.sharing.follow().unwrap(), State::On);
}

/// Samba can make a directory of another account, and the unit has no right to look into it.
#[test]
fn what_cannot_be_removed_closes_all_and_asks_for_a_new_start() {
    let (mut house, anna) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.sharing.require_clean().unwrap();
    fs::remove_dir_all(house.path("run/keys")).unwrap();
    fs::write(house.path("run/keys"), "").unwrap();
    let answer = house.set_folders(anna, &[(house.films, "read")]).unwrap();
    assert_eq!(answer["state"], "failed");
    assert!(!house.world.is_open(&connection) && !house.world.has_samba());
    assert_eq!(house.sharing.follow().unwrap(), State::Failed);
    house.sharing.require_clean().unwrap_err();
    // As after the new start.
    fs::remove_file(house.path("run/keys")).unwrap();
    fs::create_dir(house.path("run/keys")).unwrap();
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    house.sharing.require_clean().unwrap();
}

/// Avahi is another account, and the others are only for root. The unit has the umask 077, which
/// counts for a whole process, so the test runs a second time in one of its own.
#[test]
fn each_file_has_the_mode_of_its_reader() {
    const AGAIN: &str = "ANIMA_TEST_WITH_UMASK";
    let (house, _) = House::with_anna();
    for (name, wanted) in [
        ("avahi.conf", 0o644),
        ("wsdd.env", 0o600),
        ("keys/smbpasswd", 0o600),
        ("samba/people", 0o600),
        ("samba/smb.conf", 0o600),
    ] {
        let file = fs::metadata(house.path("run").join(name)).unwrap();
        assert_eq!(file.permissions().mode() & 0o777, wanted, "{name}");
    }
    if std::env::var_os(AGAIN).is_none() {
        let (_, module) = module_path!().split_once("::").unwrap();
        let again = std::process::Command::new("sh")
            .args(["-c", "umask 077 && exec \"$0\" --exact \"$1\""])
            .arg(std::env::current_exe().unwrap())
            .arg(format!("{module}::each_file_has_the_mode_of_its_reader"))
            .env(AGAIN, "1")
            .output()
            .unwrap();
        let told = String::from_utf8_lossy(&again.stdout);
        assert!(told.contains("1 passed"), "{told}");
    }
}
