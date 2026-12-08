use std::os::unix::fs::PermissionsExt as _;

use super::*;

const SCRIPT: &[u8] =
    b"#!/bin/sh\nmkdir -p bin && printf '#!/bin/sh\\n' > bin/codex && chmod 755 bin/codex\n";

fn recipe(source: &'static str) -> Recipe {
    Recipe {
        program: Program::Codex,
        source,
        sha256: Sha256::digest(SCRIPT).into(),
        version: "0.71.0",
        arguments: &["--prefix", "."],
        binary: "bin/codex",
    }
}

#[test]
fn bot_061_a_recipe_becomes_a_plan_in_the_folder_of_its_version() {
    let plan = plan(
        recipe("https://vendor.example/install.sh"),
        Path::new("/var/lib/anima-runner/programs"),
    )
    .expect("a plan");
    assert_eq!(
        plan.folder,
        PathBuf::from("/var/lib/anima-runner/programs/codex/0.71.0")
    );
    assert_eq!(plan.binary, plan.folder.join("bin/codex"));
}

#[test]
fn bot_061_a_recipe_that_is_not_plain_gives_no_plan() {
    let root = Path::new("/p");
    assert!(super::plan(recipe("http://vendor.example/install.sh"), root).is_none());
    assert!(
        super::plan(
            Recipe {
                version: "../x",
                ..recipe("https://v.example/i")
            },
            root
        )
        .is_none()
    );
    assert!(
        super::plan(
            Recipe {
                binary: "../../bin/sh",
                ..recipe("https://v.example/i")
            },
            root
        )
        .is_none()
    );
    assert!(
        super::plan(
            Recipe {
                arguments: &["sudo tee"],
                ..recipe("https://v.example/i")
            },
            root
        )
        .is_none()
    );
}

#[test]
fn bot_062_a_script_with_a_different_checksum_is_refused_before_it_is_written() {
    let folder = tempfile::tempdir().expect("a folder");
    let target = folder.path().join("codex/0.71.0");
    let sha = Sha256::digest(SCRIPT).into();
    assert_eq!(
        stage(&target, &sha, b"#!/bin/sh\nrm -rf /\n"),
        Err(Cause::Checksum)
    );
    assert!(!target.exists());
    stage(&target, &sha, SCRIPT).expect("staged");
    let mode = std::fs::metadata(target.join(".install.sh"))
        .expect("the script")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o500);
    assert_eq!(
        std::fs::metadata(&target)
            .expect("the folder")
            .permissions()
            .mode()
            & 0o777,
        0o755
    );
    assert_eq!(
        stage(&target, &sha, SCRIPT),
        Err(Cause::Folder),
        "never over a staged script"
    );
}

#[test]
fn k12_6_the_catalogue_is_empty_until_bi2a_and_bi2b() {
    assert_eq!(CATALOGUE.len(), 0);
    assert_eq!(super::recipe(CATALOGUE, Program::Codex), None);
    assert_eq!(Cause::NoRecipe.to_string(), "no_recipe");
    assert_eq!(Cause::TimedOut.to_string(), "timed_out");
}

#[test]
fn k12_6_the_sha256_argument_and_the_script_size_are_checked() {
    let sha: [u8; 32] = Sha256::digest(SCRIPT).into();
    let hex = crate::place::hex(&sha);
    assert_eq!(parse_sha256(&hex), Some(sha));
    assert_eq!(parse_sha256(&hex[..62]), None);
    assert_eq!(parse_sha256(&"zz".repeat(32)), None);
    let large = vec![b'#'; LARGEST_SCRIPT + 1];
    assert_eq!(read_script(&mut large.as_slice()), Err(Cause::TooLarge));
    assert_eq!(read_script(&mut &SCRIPT[..]), Ok(SCRIPT.to_vec()));
}

#[tokio::test]
async fn k12_6_an_install_that_cannot_download_runs_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    let plan = plan(recipe("https://127.0.0.1:9/install.sh"), folder.path()).expect("a plan");
    let children = Children {
        program: PathBuf::from("/nonexistent"),
        switch: false,
    };
    let http = reqwest::Client::new();
    let outcome = install(&plan, &children, Identity(0), &http).await;
    assert_eq!(outcome, Err(Cause::Download));
    assert!(!plan.folder.exists());
}
