//! The key that the bootstrap trusts (ROL-007, ROL-010), and the test key of R-900 item 2.

use std::path::Path;

use crate::bootstrap::release::{RELEASE_KEY, trusted_key};

fn repository() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn u28_rol_010_the_key_in_the_program_is_the_updater_key_of_the_releases() {
    let config =
        std::fs::read_to_string(repository().join("apps/desktop/src-tauri/tauri.conf.json"))
            .unwrap();
    let config: serde_json::Value = serde_json::from_str(&config).unwrap();
    assert_eq!(
        config["plugins"]["updater"]["pubkey"].as_str(),
        Some(RELEASE_KEY)
    );
    assert!(trusted_key().is_some(), "the key of this build reads");
}

/// R-900 item 2: no release recipe turns the test key on. The build itself refuses it without
/// debug assertions (`release.rs`).
#[test]
fn r_900_no_release_recipe_builds_the_daemon_with_the_test_key() {
    let mut recipes = vec![repository().join("deploy/bin/daemon-build")];
    for folder in [".github/workflows", "deploy/bin"] {
        for entry in std::fs::read_dir(repository().join(folder)).unwrap() {
            recipes.push(entry.unwrap().path());
        }
    }
    for recipe in recipes.iter().filter(|path| path.is_file()) {
        let text = std::fs::read(recipe).unwrap();
        let text = String::from_utf8_lossy(&text);
        assert!(
            !text.contains("test-release-key"),
            "{} names the test key",
            recipe.display()
        );
    }
}

/// Writes the signed releases of a VM run (`docs/research/updates/u28-bootstrap.md`): one key for
/// the run, never stored, and one release folder for each program in `U28_PROGRAMS`
/// (`<name>=<file>` separated by commas). The public half goes to `<folder>/public.key`, for the
/// build with `--features test-release-key`. Run by hand only:
/// `U28_FIXTURE=<folder> U28_PROGRAMS=good=<file>,crash=<file> cargo test -p anima-daemon u28_vm_fixture -- --ignored`
#[test]
#[ignore = "writes the fixture of a VM run; run by hand"]
fn u28_vm_fixture() {
    let folder = std::path::PathBuf::from(std::env::var("U28_FIXTURE").unwrap());
    let (key, public) = super::key_pair();
    for entry in std::env::var("U28_PROGRAMS").unwrap().split(',') {
        let (name, file) = entry.split_once('=').unwrap();
        let program = std::fs::read(file).unwrap();
        super::release(&folder.join(name), &key, &program);
    }
    std::fs::write(folder.join("public.key"), public).unwrap();
}
