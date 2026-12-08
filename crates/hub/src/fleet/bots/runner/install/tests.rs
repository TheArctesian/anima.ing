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

/// TH198: the script of the vendor runs as the hub user with no sandbox, so it reads each file that
/// the hub user reads (in the hub container: `/run/secrets/anima_key`, the database URL, the updater
/// key). A run on the hub (THR-264, TH193) would run the same way. It fails until the runner
/// container of R-NEW-codev6i runs the install; until then nothing calls `install`.
#[tokio::test]
#[ignore = "TH198 finding 1 (SF-NEW-botrunnerisolation) is open: the runner container lane fixes it"]
async fn th198_an_install_script_cannot_read_a_secret_file_of_the_hub_user() {
    use std::os::unix::fs::PermissionsExt as _;
    if rustix::process::geteuid().is_root() {
        return;
    }
    let secrets = tempfile::tempdir().unwrap();
    let key = secrets.path().join("anima_key");
    std::fs::write(&key, "VAULT-KEY-MARKER").unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o400)).unwrap();
    let script: &'static str = Box::leak(
        format!(
            "mkdir -p bin && touch bin/codex\ncat '{}' > leaked 2>/dev/null\nexit 0\n",
            key.display()
        )
        .into_boxed_str(),
    );
    let address = serve(script).await;
    let folder = tempfile::tempdir().unwrap();
    let sha256: [u8; 32] = Sha256::digest(script.as_bytes()).into();
    let planned = local_plan(address, folder.path(), sha256);
    install(&planned, &reqwest::Client::new(), Duration::from_secs(10))
        .await
        .unwrap();
    let leaked = std::fs::read_to_string(folder.path().join("leaked")).unwrap_or_default();
    assert!(
        !leaked.contains("VAULT-KEY-MARKER"),
        "the install script read a secret file of the hub user"
    );
}

/// TH198: the time limit killed `/bin/sh` only (`kill_on_drop`), not its process group, so a child
/// of the script kept running after `TimedOut`. It failed before the fix: the script now has a
/// process group of its own, which the install kills.
#[tokio::test]
async fn th198_an_install_that_times_out_leaves_no_process_behind() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let script = "(sleep 1; touch survived) &\nsleep 30\n";
    let address = serve(script).await;
    let folder = tempfile::tempdir().unwrap();
    let sha256: [u8; 32] = Sha256::digest(script.as_bytes()).into();
    let planned = local_plan(address, folder.path(), sha256);
    let failed = install(
        &planned,
        &reqwest::Client::new(),
        Duration::from_millis(300),
    )
    .await;
    assert!(matches!(failed, Err(Failure::TimedOut)), "{failed:?}");
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert!(
        !folder.path().join("survived").exists(),
        "a child of the script outlived the time limit"
    );
}

/// TH198, finding 7: an address that answers with a redirect is refused, also when the client
/// follows it, and nothing runs.
#[tokio::test]
async fn th198_a_script_behind_a_redirect_is_refused_and_never_runs() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let moved = axum::response::Redirect::temporary("/install.sh");
    let app = Router::new()
        .route("/install.sh", get(move || async move { SCRIPT }))
        .route("/moved.sh", get(move || async move { moved }));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let folder = tempfile::tempdir().unwrap();
    let sha256: [u8; 32] = Sha256::digest(SCRIPT.as_bytes()).into();
    let mut planned = local_plan(address, folder.path(), sha256);
    planned.source = format!("http://{address}/moved.sh");
    for http in [
        reqwest::Client::new(),
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap(),
    ] {
        let failed = install(&planned, &http, Duration::from_secs(10)).await;
        assert!(matches!(failed, Err(Failure::Redirected)), "{failed:?}");
        assert!(!folder.path().join("ran").exists());
    }
}

/// TH198, finding 7 (BOT-062): the audit entry of an install names the source and the SHA-256
/// that the plan pins.
#[test]
fn th198_the_audit_entry_of_an_install_names_its_source_and_its_sha256() {
    let mut pinned = recipe();
    pinned.sha256 = [0xab; 32];
    let planned = plan(&pinned, Path::new("/data/agents")).unwrap();
    let bot = crate::fleet::bots::tests::bot();
    let entry = crate::fleet::bots::trail::installed(&bot, &planned);
    assert_eq!(entry.change["action"], "agent.install");
    assert_eq!(entry.change["source"], "https://vendor.example/install.sh");
    assert_eq!(entry.change["sha256"], "ab".repeat(32));
    assert_eq!(entry.change["folder"], "/data/agents/codex/0.98.0");
}
