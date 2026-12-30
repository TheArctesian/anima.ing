use super::take_volume;
use crate::{Error, folders::trial::Trial, volumes::Place};
use std::{fs::File, os::fd::AsFd as _};

#[test]
fn a_mount_is_not_taken_for_a_volume_of_the_folder() {
    let apart = tempfile::tempdir().unwrap();
    let (root, apart) = (File::open("/").unwrap(), File::open(apart.path()).unwrap());
    let mount = Place {
        directory: root.as_fd(),
        name: c"proc",
    };
    let answer = take_volume(&Trial::new(), mount, &apart.into());
    assert!(matches!(answer, Err(Error::BadPath(_))));
}
