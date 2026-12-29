use std::{fs, os::unix::fs::PermissionsExt as _, sync::atomic::Ordering};

use anima_os_backup::{
    CopyId, Failure, Reason,
    answer::RestoreDone,
    work::{Answered, RestoreAsk},
};

use super::world::{GIB, World};
use crate::real::tree;

pub fn restore(
    world: &World,
    copy: &CopyId,
    thing: &str,
    path: Option<&str>,
) -> Result<RestoreDone, Failure> {
    let ask = RestoreAsk {
        copy: copy.clone(),
        thing: thing.parse().unwrap(),
        path: path.map(str::to_owned),
        job: None,
    };
    match world.with(|backup| backup.restore(&ask))? {
        Answered::Done(done) => Ok(done),
        Answered::Same(same) => panic!("{same:?}"),
    }
}

#[test]
fn a_folder_comes_back_beside_the_live_one() {
    let Some(world) = World::new("restore a folder", "") else {
        return;
    };
    let photos = world.folder(
        "Photos",
        &[
            ("2026/beach.jpg", "sand"),
            ("run.sh", "x"),
            (".unfinished/draft", "of the person"),
        ],
    );
    fs::set_permissions(
        photos.path.join("run.sh"),
        fs::Permissions::from_mode(0o750),
    )
    .unwrap();
    let thing = format!("folder:{}", photos.id);
    let (place, _) = world.ready_place();
    let copy = world
        .run(&thing, place)
        .unwrap()
        .runs
        .remove(0)
        .copy
        .unwrap();
    let old = tree(&photos.path);
    fs::write(photos.path.join("2026/beach.jpg"), "a person changed this").unwrap();
    let live = tree(&photos.path);

    let whole = restore(&world, &copy, &thing, None).unwrap();
    assert_eq!(tree(&whole.path), old);
    assert_eq!(
        (whole.files, whole.bytes),
        (3, 18),
        "files only, no folders"
    );
    assert_eq!(tree(&photos.path), live);
    let folder = whole.folder.unwrap();
    assert!(
        folder.name.starts_with("Photos (restored 20"),
        "{}",
        folder.name
    );
    assert_ne!(folder.id, photos.id);

    let one = restore(&world, &copy, &thing, Some("/2026/beach.jpg")).unwrap();
    assert_eq!(fs::read(one.path.join("beach.jpg")).unwrap(), b"sand");
    assert_eq!(fs::read_dir(&one.path).unwrap().count(), 1);
    assert_ne!(one.folder.unwrap().name, folder.name);
}

#[test]
fn a_restore_that_cannot_finish_leaves_nothing() {
    let broken = r#"case "$*" in *" restore "*) [ -e "$here/broken" ] && exit 1;; esac"#;
    let Some(world) = World::new("restore fails", broken) else {
        return;
    };
    let photos = world.folder("Photos", &[("a", "a")]);
    let thing = format!("folder:{}", photos.id);
    let (place, _) = world.ready_place();
    let copy = world
        .run(&thing, place)
        .unwrap()
        .runs
        .remove(0)
        .copy
        .unwrap();

    fs::write(world.root.join("bin/broken"), "").unwrap();
    assert!(restore(&world, &copy, &thing, None).is_err());
    assert_eq!(world.folder_names(), ["Photos"]);
    fs::remove_file(world.root.join("bin/broken")).unwrap();
    assert_eq!(
        restore(&world, &copy, "server", None).unwrap_err().reason,
        Reason::BadRequest
    );
    assert_eq!(
        restore(&world, &copy, &thing, Some("/none"))
            .unwrap_err()
            .reason,
        Reason::BadRequest
    );
    world.free.store(20 * GIB - 1, Ordering::Relaxed);
    assert!(
        restore(&world, &copy, &thing, None).is_ok(),
        "a small copy fits"
    );
    world.free.store(10 * GIB, Ordering::Relaxed);
    assert_eq!(
        restore(&world, &copy, &thing, None).unwrap_err().reason,
        Reason::NoSpace
    );
    assert_eq!(world.folder_names().len(), 2);
}
