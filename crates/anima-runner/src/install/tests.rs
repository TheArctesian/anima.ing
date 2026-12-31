use std::os::unix::fs::PermissionsExt as _;

use anima_runner_channel::message::Program;
use sha2::{Digest as _, Sha256};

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
        binary_sha256: Sha256::digest(b"#!/bin/sh\n").into(),
        environment: &[("DISABLE_AUTOUPDATER", "1")],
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
fn k12_6_an_unconfigured_runner_never_offers_packages() {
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

fn installer(folder: &Path) -> Installer {
    Installer {
        one: tokio::sync::Mutex::default(),
        children: Children {
            program: PathBuf::from("/nonexistent"),
            switch: false,
        },
        user: Identity(rustix::process::getuid().as_raw()),
        programs: folder.to_path_buf(),
        http: client_builder().build().expect("a client"),
        catalogue: &[],
        proc: folder.join("proc"),
    }
}

#[tokio::test]
async fn k12_6_an_install_that_cannot_download_runs_nothing() {
    let folder = tempfile::tempdir().expect("a folder");
    let plan = plan(recipe("https://127.0.0.1:9/install.sh"), folder.path()).expect("a plan");
    let outcome = install(&plan, &installer(folder.path()), LIMIT).await;
    assert_eq!(outcome, Err(Cause::Download));
    assert!(!plan.folder.exists());
}

#[test]
fn k12_6_the_client_of_the_runner_takes_https_only() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let http = client().expect("a client");
    let refused = runtime.block_on(http.get("http://127.0.0.1:9/install.sh").send());
    assert!(refused.is_err(), "a plain http address is refused");
}

/// TH198, the residual of finding 6: the end of an install ends each process of the install
/// user, also one that left the process group of the script with `setsid`. A fake `/proc`
/// names one child of the test as a process of that user.
#[test]
fn th198_the_end_of_an_install_ends_a_process_that_left_its_group() {
    let mut escaped = std::process::Command::new("setsid")
        .args(["sleep", "30"])
        .spawn()
        .or_else(|_| std::process::Command::new("sleep").arg("30").spawn())
        .expect("a child");
    let pid = escaped.id();
    let proc = tempfile::tempdir().expect("a folder");
    let folder = proc.path().join(pid.to_string());
    std::fs::create_dir(&folder).expect("a folder");
    std::fs::copy(format!("/proc/{pid}/status"), folder.join("status")).expect("copied");
    let user = rustix::process::getuid().as_raw();
    drop(Leftovers {
        group: None,
        user: Some((proc.path(), user)),
    });
    let status = escaped.wait().expect("reaped");
    assert!(!status.success(), "the escaped process was killed");
}

#[test]
fn th193_a_program_runs_only_with_the_sha256_of_its_pin() {
    let folder = tempfile::tempdir().expect("a folder");
    let binary = folder.path().join("codex");
    std::fs::write(&binary, b"#!/bin/sh\n").expect("written");
    let pin: [u8; 32] = Sha256::digest(b"#!/bin/sh\n").into();
    assert!(pinned(&binary, &pin));
    std::fs::write(&binary, b"#!/bin/sh\necho changed\n").expect("written");
    assert!(!pinned(&binary, &pin), "a changed program");
    assert!(
        !pinned(&folder.path().join("absent"), &pin),
        "a missing program"
    );
}
