//! The install on demand (THR-290, BOT-061 to BOT-063): the plan refuses a recipe that is not
//! fixed, and the install runs nothing before the checksum of the script matches.

use std::{net::SocketAddr, path::Path, time::Duration};

use axum::{Router, routing::get};
use sha2::{Digest, Sha256};

use super::{Failure, Plan, Recipe, Refusal, install, plan};
use crate::fleet::bots::model::Program;

fn recipe() -> Recipe {
    Recipe {
        program: Program::Codex,
        source: "https://vendor.example/install.sh".to_owned(),
        sha256: [0; 32],
        version: "0.98.0".to_owned(),
        arguments: vec!["--prefix".to_owned(), ".".to_owned()],
        binary: "bin/codex".to_owned(),
    }
}

#[test]
fn th204_a_plan_puts_each_version_in_its_own_folder_of_the_data_volume() {
    let planned = plan(&recipe(), Path::new("/data/agents")).unwrap();
    assert_eq!(planned.folder(), Path::new("/data/agents/codex/0.98.0"));
    assert_eq!(
        planned.binary(),
        Path::new("/data/agents/codex/0.98.0/bin/codex")
    );
}

/// A change of a valid recipe.
type Change = fn(&mut Recipe);

#[test]
fn th204_a_recipe_that_is_not_fixed_or_asks_for_root_is_refused() {
    let cases: [(Change, Refusal); 7] = [
        (
            |r| r.source = "http://vendor.example/x.sh".to_owned(),
            Refusal::Source,
        ),
        (
            |r| r.source = "https://a.example/x.sh b".to_owned(),
            Refusal::Source,
        ),
        (|r| r.version = "../../etc".to_owned(), Refusal::Version),
        (|r| r.version = String::new(), Refusal::Version),
        (|r| r.arguments = vec!["sudo".to_owned()], Refusal::Argument),
        (|r| r.arguments = vec!["a\nb".to_owned()], Refusal::Argument),
        (|r| r.binary = "../../bin/sh".to_owned(), Refusal::Binary),
    ];
    for (change, refusal) in cases {
        let mut wrong = recipe();
        change(&mut wrong);
        assert_eq!(plan(&wrong, Path::new("/data")), Err(refusal), "{wrong:?}");
    }
}

/// A local server that serves `script` at `/install.sh`.
async fn serve(script: &'static str) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = Router::new().route("/install.sh", get(move || async move { script }));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    address
}

fn local_plan(address: SocketAddr, folder: &Path, sha256: [u8; 32]) -> Plan {
    Plan {
        source: format!("http://{address}/install.sh"),
        sha256,
        folder: folder.to_path_buf(),
        arguments: vec!["fixed".to_owned()],
        binary: folder.join("bin/codex"),
    }
}

const SCRIPT: &str = "mkdir -p bin && echo \"$1 $HOME\" > ran && touch bin/codex\n";

#[tokio::test]
async fn th204_a_script_with_a_wrong_checksum_never_runs() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let address = serve(SCRIPT).await;
    let folder = tempfile::tempdir().unwrap();
    let planned = local_plan(address, folder.path(), [7; 32]);
    let failed = install(&planned, &reqwest::Client::new(), Duration::from_secs(10)).await;
    assert!(matches!(failed, Err(Failure::Checksum)), "{failed:?}");
    assert!(!folder.path().join("ran").exists());
}

#[tokio::test]
async fn th204_a_script_with_its_checksum_runs_as_the_hub_user_in_its_folder() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let address = serve(SCRIPT).await;
    let folder = tempfile::tempdir().unwrap();
    let sha256: [u8; 32] = Sha256::digest(SCRIPT.as_bytes()).into();
    let planned = local_plan(address, folder.path(), sha256);
    install(&planned, &reqwest::Client::new(), Duration::from_secs(10))
        .await
        .unwrap();
    let ran = std::fs::read_to_string(folder.path().join("ran")).unwrap();
    assert_eq!(ran.trim(), format!("fixed {}", folder.path().display()));
    assert!(planned.binary().exists());
}

#[tokio::test]
async fn th204_a_script_that_fails_or_hangs_is_reported_and_stopped() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    for (script, limit) in [("exit 3\n", 10_000), ("sleep 30\n", 200)] {
        let address = serve(script).await;
        let folder = tempfile::tempdir().unwrap();
        let sha256: [u8; 32] = Sha256::digest(script.as_bytes()).into();
        let planned = local_plan(address, folder.path(), sha256);
        let failed = install(
            &planned,
            &reqwest::Client::new(),
            Duration::from_millis(limit),
        )
        .await;
        assert!(
            matches!(failed, Err(Failure::Exit(Some(3)) | Failure::TimedOut)),
            "{failed:?}"
        );
    }
}
