//! What the hub process does not do until the runner container of R-NEW-codev6i runs the bots
//! (TH198, finding 1), and the home of a run with no sign-in of `anima` (finding 4).

use std::path::{Path, PathBuf};

use super::super::home::clear_anima_sign_in;

/// Each Rust file below `folder`.
fn sources(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            found.push(path);
        }
    }
    found
}

/// TH198, finding 1: a script of a vendor and a run on the hub would run as the hub user, which
/// reads the keys of the hub. So, until the runner container takes them, no code of the hub
/// outside the runner calls the install or writes a copied sign-in into a home, and the hub does
/// not serve `copyAgentSignInToHub`.
#[test]
fn th198_the_hub_process_runs_no_install_and_writes_no_sign_in_for_a_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let runner = root.join("fleet/bots/runner");
    let banned = [
        "install::install(",
        "runner::install",
        "write_sign_in(",
        "runner::home",
        "fn copy_agent_sign_in_to_hub",
    ];
    for path in sources(&root)
        .into_iter()
        .filter(|path| !path.starts_with(&runner))
    {
        let text = std::fs::read_to_string(&path).unwrap();
        for word in banned {
            let allowed = word == "runner::install" && path.ends_with("fleet/bots/trail.rs");
            assert!(
                allowed || !text.contains(word),
                "{} holds {word}: TH198 finding 1 is open",
                path.display()
            );
        }
    }
}

/// R-NEW-codev6i: before each run the runner deletes the token file folder of `anima` from the
/// home of the run, and a link that the run left there is deleted, never followed.
#[test]
fn th198_the_home_of_a_run_holds_no_sign_in_of_anima() {
    let home = tempfile::tempdir().unwrap();
    let token = home.path().join(".config/anima/token");
    std::fs::create_dir_all(token.parent().unwrap()).unwrap();
    std::fs::write(&token, "CLI-TOKEN-MARKER").unwrap();
    std::fs::write(home.path().join(".config/other"), "kept").unwrap();
    clear_anima_sign_in(home.path()).unwrap();
    assert!(!home.path().join(".config/anima").exists());
    assert!(home.path().join(".config/other").exists());

    let outside = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(outside.path().join("anima")).unwrap();
    std::fs::write(outside.path().join("anima/token"), "kept").unwrap();
    std::fs::remove_dir_all(home.path().join(".config")).unwrap();
    std::os::unix::fs::symlink(outside.path(), home.path().join(".config")).unwrap();
    clear_anima_sign_in(home.path()).unwrap();
    assert!(std::fs::symlink_metadata(home.path().join(".config")).is_err());
    assert!(outside.path().join("anima/token").exists());

    clear_anima_sign_in(home.path()).unwrap();
}
