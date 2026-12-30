//! The step that makes the files visible, and what may be erased.
use std::{fs, path::Path};

use anima_os_bring_over::{
    Error,
    engine::staging::{Spot, Staging},
};
use uuid::Uuid;

use crate::{engine::open, world::World};

const JOB: Uuid = Uuid::from_u128(9);

/// Finished folders, each with its number and the name that it gets.
fn spots(names: &[(usize, &str)]) -> Vec<Spot> {
    let spot = |(index, name): &(usize, &str)| Spot {
        inside: None,
        staged: index.to_string(),
        name: (*name).to_owned(),
    };
    names.iter().map(spot).collect()
}

struct Shared(tempfile::TempDir);

impl Shared {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn private(&self) -> std::path::PathBuf {
        self.path().join(format!(".anima-bring-{JOB}"))
    }

    fn staging(&self, known: Option<u64>) -> anima_os_bring_over::Result<Staging> {
        Staging::open(open(self.path()), JOB, known)
    }
}

#[test]
fn an_existing_name_is_never_replaced() {
    let shared = Shared::new();
    let staging = shared.staging(None).unwrap();
    for (index, name) in ["photos", "Films", "music"].iter().enumerate() {
        fs::create_dir(shared.private().join(index.to_string())).unwrap();
        fs::write(shared.private().join(format!("{index}/new")), name).unwrap();
    }
    fs::create_dir(shared.path().join("photos")).unwrap();
    fs::create_dir(shared.path().join("FILMS")).unwrap();
    let names = spots(&[(2, "music"), (0, "photos"), (1, "Films")]);
    assert_eq!(staging.place(&names), Err(Error::NameTaken));
    // An empty folder is what a plain rename replaces.
    let kept = fs::read_dir(shared.path().join("photos")).unwrap();
    assert_eq!(kept.count(), 0);
    for name in ["Films", "music"] {
        assert!(!shared.path().join(name).exists(), "nothing gets a name");
    }
    for spot in &names {
        assert!(staging.holds(spot).unwrap(), "nothing is lost");
    }
}

#[test]
fn placing_goes_on_after_a_stop_between_two_names() {
    let shared = Shared::new();
    let staging = shared.staging(None).unwrap();
    fs::create_dir(shared.path().join("photos")).unwrap();
    fs::create_dir(shared.private().join("1")).unwrap();
    // The first one has its name since an earlier try.
    let names = spots(&[(0, "photos"), (1, "films")]);
    staging.place(&names).unwrap();
    staging.place(&names).unwrap();
    assert!(shared.path().join("films").exists() && !shared.private().join("1").exists());
}

#[test]
fn only_the_private_folder_of_the_job_is_erased() {
    let shared = Shared::new();
    let inode = shared.staging(None).unwrap().inode().unwrap();
    // An application moves it away and puts a folder of a person at its name.
    fs::rename(shared.private(), shared.path().join("moved")).unwrap();
    fs::create_dir(shared.private()).unwrap();
    fs::write(shared.private().join("letter"), "mine").unwrap();

    let found = |known| Staging::find(open(shared.path()), JOB, known).unwrap();
    assert!(found(Some(inode)).is_none());
    assert_eq!(shared.staging(Some(inode)).err(), Some(Error::NameTaken));
    // A folder that others can enter was not made by this program.
    fs::set_permissions(
        shared.private(),
        std::os::unix::fs::PermissionsExt::from_mode(0o770),
    )
    .unwrap();
    assert!(found(None).is_none());
    assert_eq!(
        fs::read_to_string(shared.private().join("letter")).unwrap(),
        "mine"
    );
}

#[test]
fn the_erase_does_not_follow_a_link_or_a_moved_name() {
    let shared = Shared::new();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("keep"), "x").unwrap();
    let staging = shared.staging(None).unwrap();
    fs::create_dir_all(shared.private().join("0/deep")).unwrap();
    std::os::unix::fs::symlink(outside.path(), shared.private().join("0/deep/out")).unwrap();
    fs::rename(shared.private(), shared.path().join("moved")).unwrap();
    fs::create_dir(shared.private()).unwrap();
    staging.remove().unwrap();
    assert!(outside.path().join("keep").exists());
    assert!(shared.private().exists(), "it is a folder of somebody else");
}

#[test]
fn a_stop_after_the_last_name_ends_as_done() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    let job = world.approved(&["share/photos"]);
    // The power goes away between the last name and the record: the next run finds the name.
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        let staged = root.join(format!("shared/.anima-bring-{job}/0"));
        fs::rename(staged, root.join("shared/photos")).unwrap();
        Ok(())
    });
    world.run(job);
    assert_eq!(world.state(job), "done");
    assert_eq!(world.shared(), ["photos"]);
    assert_eq!(world.read("shared/photos/a"), "x");
}

#[test]
fn files_that_are_gone_before_they_got_a_name_are_not_called_done() {
    let world = World::new();
    world.write("source/share/photos/a", "x");
    let job = world.approved(&["share/photos"]);
    let root = world.host.root.clone();
    *world.host.on_short_step.borrow_mut() = Box::new(move |_| {
        let private = root.join(format!("shared/.anima-bring-{job}"));
        fs::rename(private, root.join("shared/moved")).unwrap();
        Ok(())
    });
    world.run(job);
    assert_eq!(
        (&*world.state(job), &*world.error(job)),
        ("failed", "failed")
    );
}
