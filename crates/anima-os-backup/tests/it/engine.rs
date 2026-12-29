//! The same requests against the real restic. They run when `ANIMA_TEST_RESTIC` names it.
//! `ANIMA_TEST_SMALL_PLACE` names an empty folder on a file system of about 40 MB.
use std::{
    fs::{self, File},
    os::unix::fs::{PermissionsExt as _, symlink},
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

use anima_os_backup::{Drive, Location, Reason};

use crate::real::{MB, Real, needed, random_file, tree};

#[test]
fn a_second_copy_adds_only_what_changed_and_one_file_comes_back() {
    let Some(real) = Real::new("second copy, list, check, one file") else {
        return;
    };
    let repository = real.0.repository();
    random_file(&real.0.path("source/large"), 20);
    repository.create().unwrap();
    let first = real.copy_now();
    assert!(first.complete && first.added > 20 * MB, "{first:?}");
    fs::write(real.source("docs/notes[1].txt"), "second").unwrap();
    let second = real.copy_now();
    assert!(second.added < MB, "{second:?}");

    let thing = "folder:docs".parse().unwrap();
    let copies = repository.copies(Some(&thing)).unwrap();
    let ids: Vec<_> = copies.iter().map(|copy| &copy.copy).collect();
    assert_eq!(ids, [&first.copy, &second.copy]);
    let other = repository.copies(Some(&"server".parse().unwrap()));
    assert_eq!(other.unwrap(), []);
    repository.check((1, 1)).unwrap();

    let page = repository
        .files((&first.copy, &real.source("docs")), 0)
        .unwrap();
    assert_eq!(page.entries.len(), 2);
    let beside = real.0.path("beside");
    let wanted = real.source("docs/notes[1].txt");
    let restored = repository.restore((&first.copy, &wanted), &beside, &mut |_| ());
    assert_eq!(restored.unwrap().files, 1);
    assert_eq!(fs::read(beside.join("notes[1].txt")).unwrap(), b"first");
    assert_eq!(fs::read_dir(&beside).unwrap().count(), 1);

    let missing = real.source("docs/none.txt");
    let nowhere = real.0.path("nowhere");
    let failure = repository.restore((&first.copy, &missing), &nowhere, &mut |_| ());
    assert_eq!(failure.unwrap_err().reason, Reason::BadRequest);
    let failure = repository.files((&first.copy, &missing), 0).unwrap_err();
    assert_eq!(failure.reason, Reason::BadRequest);
}

#[test]
fn a_whole_folder_comes_back_the_same() {
    let Some(real) = Real::new("whole folder") else {
        return;
    };
    let folder = real.0.path("source/docs");
    for name in [
        "Überraschung ñ.txt",
        "写真.jpg",
        "صورة",
        "a\\b*?.txt",
        " -leading",
        "two\nlines",
    ] {
        fs::write(folder.join(name), name).unwrap();
    }
    fs::create_dir_all(folder.join("empty/inside")).unwrap();
    symlink("写真.jpg", folder.join("link")).unwrap();
    symlink("/etc/hosts", folder.join("link away")).unwrap();
    for (name, mode) in [
        ("notes1.txt", 0o600),
        ("写真.jpg", 0o755),
        // The build of Nix refuses the bit of the group (0o2000). The test in a virtual machine has it.
        ("empty/inside", 0o1750),
    ] {
        fs::set_permissions(folder.join(name), fs::Permissions::from_mode(mode)).unwrap();
    }
    let old = fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH + Duration::from_secs(9));
    File::options()
        .write(true)
        .open(folder.join("صورة"))
        .unwrap()
        .set_times(old)
        .unwrap();

    let repository = real.0.repository();
    repository.create().unwrap();
    let copied = real.copy_now();
    let beside = real.0.path("beside");
    let docs = real.source("docs");
    repository
        .restore((&copied.copy, &docs), &beside, &mut |_| ())
        .unwrap();
    assert_eq!(tree(&beside.join("docs")), tree(&folder));

    for (number, name) in ["a\\b*?.txt", "写真.jpg", "two\nlines"]
        .into_iter()
        .enumerate()
    {
        let one = real.0.path(&format!("one-{number}"));
        let wanted = real.source(&format!("docs/{name}"));
        repository
            .restore((&copied.copy, &wanted), &one, &mut |_| ())
            .unwrap();
        assert_eq!(fs::read(one.join(name)).unwrap(), name.as_bytes());
    }
}

#[test]
fn a_wrong_key_an_empty_place_and_an_absent_place_are_told_apart() {
    let Some(mut real) = Real::new("wrong key, empty and absent place") else {
        return;
    };
    let go = AtomicBool::new(false);
    assert_eq!(real.copy(&go).unwrap_err().reason, Reason::NeedsPerson);
    assert_eq!(fs::read_dir(real.0.path("place")).unwrap().count(), 0);
    real.0.repository().create().unwrap();
    fs::write(&real.0.place.password_file, "wrong").unwrap();
    assert_eq!(real.copy(&go).unwrap_err().reason, Reason::KeyRefused);

    let absent = real.0.path("drive/copies");
    real.0.place.location = Location::Folder {
        folder: absent.clone(),
        drive: Drive::AnyOnPurpose,
    };
    assert_eq!(real.copy(&go).unwrap_err().reason, Reason::TargetAway);
    assert!(!absent.exists());
}

#[test]
fn a_changed_byte_and_a_lost_file_are_found_by_the_check() {
    let Some(real) = Real::new("damage") else {
        return;
    };
    real.0.repository().create().unwrap();
    real.copy_now();
    let folder = fs::read_dir(real.0.path("place/data")).unwrap();
    let pack = folder
        .flat_map(|folder| fs::read_dir(folder.unwrap().path()).unwrap())
        .map(|pack| pack.unwrap().path())
        .next()
        .unwrap();
    let mut bytes = fs::read(&pack).unwrap();
    bytes[10] ^= 1;
    fs::set_permissions(&pack, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(&pack, bytes).unwrap();
    let failure = real.0.repository().check((1, 1)).unwrap_err();
    assert_eq!(failure.reason, Reason::CheckFailed);
    fs::remove_file(&pack).unwrap();
    let failure = real.0.repository().check((1, 1)).unwrap_err();
    assert_eq!(failure.reason, Reason::CheckFailed);
}

#[test]
fn a_cancelled_copy_leaves_no_lock_and_the_next_copy_is_whole() {
    let Some(real) = Real::new("cancel") else {
        return;
    };
    random_file(&real.0.path("source/large"), 600);
    let repository = real.0.repository();
    repository.create().unwrap();
    let cancel = AtomicBool::new(false);
    let failure = thread::scope(|scope| {
        scope.spawn(|| {
            real.wait_for_contents();
            cancel.store(true, Ordering::Relaxed);
        });
        real.copy(&cancel).unwrap_err()
    });
    assert_eq!(failure.reason, Reason::Cancelled);
    assert_eq!(real.locks(), 0);
    assert_eq!(repository.copies(None).unwrap(), []);

    let copied = real.copy_now();
    assert!(copied.complete);
    repository.check((1, 1)).unwrap();
    let beside = real.0.path("beside");
    let large = real.source("large");
    repository
        .restore((&copied.copy, &large), &beside, &mut |_| ())
        .unwrap();
    assert!(fs::read(beside.join("large")).unwrap() == fs::read(large).unwrap());
}

#[test]
fn the_lock_of_a_run_that_died_blocks_nothing() {
    let Some(real) = Real::new("stale lock") else {
        return;
    };
    random_file(&real.0.path("source/large"), 600);
    real.0.repository().create().unwrap();
    let mut dies = real.slow_copy();
    real.wait_for_contents();
    dies.kill().unwrap();
    dies.wait().unwrap();
    assert_eq!(real.locks(), 1);

    assert!(real.copy_now().complete);
    real.0.repository().check((1, 1)).unwrap();
    assert_eq!(real.locks(), 0);
}

#[test]
fn a_check_during_a_copy_is_busy_and_harms_neither() {
    let Some(real) = Real::new("check during a copy") else {
        return;
    };
    random_file(&real.0.path("source/large"), 300);
    real.0.repository().create().unwrap();
    let mut copy = real.slow_copy();
    real.wait_for_contents();
    let failure = real.0.repository().check((1, 1)).unwrap_err();
    assert_eq!(failure.reason, Reason::Busy);
    assert_eq!(real.locks(), 1);
    assert!(copy.wait().unwrap().success());
    real.0.repository().check((1, 1)).unwrap();
}

#[test]
fn a_full_place_is_named_and_works_again_with_more_space() {
    let Some(small) = needed("ANIMA_TEST_SMALL_PLACE", "full place") else {
        return;
    };
    let Some(mut real) = Real::new("full place") else {
        return;
    };
    let place = PathBuf::from(small);
    real.0.place.location = Location::Folder {
        folder: place.clone(),
        drive: Drive::AnyOnPurpose,
    };
    real.0.repository().create().unwrap();
    let first = real.copy_now();
    random_file(&real.0.path("source/large"), 80);
    let failure = real.copy(&AtomicBool::new(false)).unwrap_err();
    assert_eq!(failure.reason, Reason::NoSpace);

    fs::remove_file(real.0.path("source/large")).unwrap();
    let copies = real.0.repository().copies(None).unwrap();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].copy, first.copy);
    let beside = real.0.path("beside");
    let wanted = real.source("docs/notes1.txt");
    real.0
        .repository()
        .restore((&first.copy, &wanted), &beside, &mut |_| ())
        .unwrap();
}

#[test]
fn restic_puts_no_key_and_no_name_where_others_can_read_it() {
    let Some(real) = Real::new("planted secrets") else {
        return;
    };
    fs::write(&real.0.place.password_file, "PLANTED-KEY").unwrap();
    fs::write(real.0.path("source/PLANTED-NAME"), "PLANTED-CONTENTS").unwrap();
    real.0.repository().create().unwrap();
    let copied = real.copy_now();
    let listed = real.0.repository().copies(None).unwrap();
    real.0.repository().check((1, 1)).unwrap();

    let mut shown = vec![
        real.0.arguments().into_bytes(),
        serde_json::to_vec(&copied).unwrap(),
        serde_json::to_vec(&listed).unwrap(),
    ];
    for folder in ["place", "cache"] {
        let files = tree(&real.0.path(folder));
        assert!(files.len() > 3, "{folder} was not searched");
        shown.extend(files.into_iter().map(|(_, _, _, contents)| contents));
    }
    for text in shown {
        assert!(!text.windows(7).any(|part| part == b"PLANTED"));
    }
}
