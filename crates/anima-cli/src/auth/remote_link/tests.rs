use super::link_beside;
use std::{fs, os::unix::fs::symlink};

#[test]
fn a_command_started_through_a_symbolic_link_finds_the_link_of_the_app() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let (app, bin) = (root.join("app"), root.join("bin"));
    fs::create_dir(&app).unwrap();
    fs::create_dir(&bin).unwrap();
    fs::write(app.join("anima"), b"").unwrap();
    symlink(app.join("anima"), bin.join("anima")).unwrap();

    assert_eq!(link_beside(&bin.join("anima")), None);

    fs::write(app.join("anima-link"), b"").unwrap();
    assert_eq!(
        link_beside(&bin.join("anima")),
        Some(app.join("anima-link"))
    );
}
