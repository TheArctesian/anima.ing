//! K12 Section 6 with the helpers of the real program (TH217, the install of TH204 moved into the
//! runner): the checksum before anything runs, the script in its own folder, the end of each
//! process that it leaves, and no redirect followed (TH198, findings 6 and 7). A server on the
//! loopback plays the vendor.

use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use anima_runner::{
    children::Children,
    install::{self, Cause, Installer, Plan, Recipe},
    privilege::Identity,
};
use anima_runner_channel::message::{
    Code, InstallOutcome, Program,
    from_hub::Install,
    from_runner::{FromRunner, Installed},
};
use sha2::{Digest as _, Sha256};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::TcpListener,
};

const SCRIPT: &str = "mkdir -p bin && echo \"$1 $HOME\" > ran && touch bin/codex\n";

/// The paths that the server was asked for.
type Asked = Arc<Mutex<Vec<String>>>;

/// A server that answers each path of `routes` with its raw answer, and 404 else.
async fn serve(routes: Vec<(&'static str, String)>) -> (SocketAddr, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("an address");
    let asked = Asked::default();
    let log = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = vec![0_u8; 4096];
            let read = stream.read(&mut request).await.unwrap_or(0);
            let text = String::from_utf8_lossy(&request[..read]).into_owned();
            let path = text.split_whitespace().nth(1).unwrap_or("").to_owned();
            log.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(path.clone());
            let answer = routes.iter().find(|(route, _)| *route == path).map_or_else(
                || "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n".to_owned(),
                |(_, answer)| answer.clone(),
            );
            drop(stream.write_all(answer.as_bytes()).await);
            drop(stream.shutdown().await);
        }
    });
    (address, asked)
}

fn ok(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The plan of `script` at `source`; `plan` itself refuses an address that is not `https`.
fn local_plan(programs: &Path, source: &'static str, script: &str) -> Plan {
    let folder = programs.join("codex/0.71.0");
    Plan {
        recipe: Recipe {
            program: Program::Codex,
            source,
            sha256: Sha256::digest(script.as_bytes()).into(),
            version: "0.71.0",
            arguments: &["fixed"],
            binary: "bin/codex",
            binary_sha256: Sha256::digest(b"").into(),
            environment: &[],
        },
        binary: folder.join("bin/codex"),
        folder,
    }
}

fn installer(folder: &Path, http: reqwest::Client) -> Installer {
    std::fs::create_dir_all(folder.join("proc")).expect("a folder");
    Installer {
        children: Children {
            program: PathBuf::from(env!("CARGO_BIN_EXE_anima-runner")),
            switch: false,
        },
        user: Identity(rustix::process::getuid().as_raw()),
        programs: folder.join("programs"),
        http,
        one: tokio::sync::Mutex::default(),
        catalogue: &[],
        // An empty `/proc`: the install user is the user of the test, whose processes stay.
        proc: folder.join("proc"),
    }
}

fn loopback() -> reqwest::Client {
    install::client_builder().build().expect("a client")
}

#[tokio::test]
async fn bot_062_a_script_with_a_wrong_checksum_never_runs() {
    let (address, _) = serve(vec![("/install.sh", ok(SCRIPT))]).await;
    let folder = tempfile::tempdir().expect("a folder");
    let installer = installer(folder.path(), loopback());
    let mut plan = local_plan(
        &installer.programs,
        leak(format!("http://{address}/install.sh")),
        SCRIPT,
    );
    plan.recipe.sha256 = [7; 32];
    let failed = install::install(&plan, &installer, install::LIMIT).await;
    assert_eq!(failed, Err(Cause::Checksum));
    assert!(!plan.folder.exists(), "nothing was staged");
}

#[tokio::test]
async fn bot_063_a_script_with_its_checksum_runs_in_the_folder_of_its_version() {
    let (address, _) = serve(vec![("/install.sh", ok(SCRIPT))]).await;
    let folder = tempfile::tempdir().expect("a folder");
    let installer = installer(folder.path(), loopback());
    let source = leak(format!("http://{address}/install.sh"));
    let plan = local_plan(&installer.programs, source, SCRIPT);
    let first = install::install(&plan, &installer, install::LIMIT).await;
    assert_eq!(first, Ok(InstallOutcome::Installed));
    let ran = std::fs::read_to_string(plan.folder.join("ran")).expect("the script ran");
    assert_eq!(ran.trim(), format!("fixed {}", plan.folder.display()));
    let again = install::install(&plan, &installer, install::LIMIT).await;
    assert_eq!(again, Ok(InstallOutcome::Present));
    std::fs::write(&plan.binary, b"changed").expect("tampered");
    let tampered = install::install(&plan, &installer, install::LIMIT).await;
    assert_eq!(
        tampered,
        Err(Cause::Checksum),
        "a present program with a different SHA-256 than its pin (TH193)"
    );
}

#[tokio::test]
async fn k12_6_a_script_that_fails_or_leaves_no_program_is_reported() {
    for (script, cause) in [("exit 3\n", Cause::Exit), ("true\n", Cause::NoBinary)] {
        let (address, _) = serve(vec![("/install.sh", ok(script))]).await;
        let folder = tempfile::tempdir().expect("a folder");
        let installer = installer(folder.path(), loopback());
        let source = leak(format!("http://{address}/install.sh"));
        let plan = local_plan(&installer.programs, source, script);
        let failed = install::install(&plan, &installer, install::LIMIT).await;
        assert_eq!(failed, Err(cause), "{script}");
    }
}

#[tokio::test]
async fn k12_6_a_script_larger_than_the_limit_is_refused_before_its_body() {
    let answer = format!(
        "HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n",
        install::LARGEST_SCRIPT + 1
    );
    let (address, _) = serve(vec![("/install.sh", answer)]).await;
    let folder = tempfile::tempdir().expect("a folder");
    let installer = installer(folder.path(), loopback());
    let source = leak(format!("http://{address}/install.sh"));
    let plan = local_plan(&installer.programs, source, SCRIPT);
    let failed = install::install(&plan, &installer, install::LIMIT).await;
    assert_eq!(failed, Err(Cause::TooLarge));
}

/// TH198, finding 6: the time limit ends the whole process group of the script, so a child of
/// the script does not outlive it.
#[tokio::test]
async fn th198_an_install_that_times_out_leaves_no_process_behind() {
    let script = "(sleep 1; touch survived) &\nsleep 30\n";
    let (address, _) = serve(vec![("/install.sh", ok(script))]).await;
    let folder = tempfile::tempdir().expect("a folder");
    let installer = installer(folder.path(), loopback());
    let source = leak(format!("http://{address}/install.sh"));
    let plan = local_plan(&installer.programs, source, script);
    let failed = install::install(&plan, &installer, Duration::from_millis(300)).await;
    assert_eq!(failed, Err(Cause::TimedOut));
    assert_eq!(Cause::TimedOut.to_string(), "timed_out");
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert!(
        !plan.folder.join("survived").exists(),
        "a child of the script outlived the time limit"
    );
}

/// TH198, finding 7 and its residual: an address that answers with a redirect is refused, and the
/// client of the runner never asks the address that the redirect names, so nothing of it is
/// downloaded and nothing runs.
#[tokio::test]
async fn th198_a_redirect_is_refused_and_its_target_never_asked() {
    let moved = "HTTP/1.1 302 Found\r\nlocation: /install.sh\r\ncontent-length: 0\r\n\r\n";
    let (address, asked) = serve(vec![
        ("/install.sh", ok(SCRIPT)),
        ("/moved.sh", moved.to_owned()),
    ])
    .await;
    let folder = tempfile::tempdir().expect("a folder");
    let installer = installer(folder.path(), loopback());
    let source = leak(format!("http://{address}/moved.sh"));
    let plan = local_plan(&installer.programs, source, SCRIPT);
    let failed = install::install(&plan, &installer, install::LIMIT).await;
    assert_eq!(failed, Err(Cause::Download));
    assert!(!plan.folder.exists(), "nothing was staged");
    let asked = asked.lock().unwrap_or_else(PoisonError::into_inner).clone();
    assert_eq!(asked, ["/moved.sh"], "the target of the redirect was asked");
}

/// A client that follows a redirect still gets no script: the body of an address that is not the
/// source of the recipe is refused.
#[tokio::test]
async fn th198_a_followed_redirect_is_refused_all_the_same() {
    let moved = "HTTP/1.1 302 Found\r\nlocation: /install.sh\r\ncontent-length: 0\r\n\r\n";
    let (address, _) = serve(vec![
        ("/install.sh", ok(SCRIPT)),
        ("/moved.sh", moved.to_owned()),
    ])
    .await;
    let folder = tempfile::tempdir().expect("a folder");
    let installer = installer(folder.path(), reqwest::Client::new());
    let source = leak(format!("http://{address}/moved.sh"));
    let plan = local_plan(&installer.programs, source, SCRIPT);
    let failed = install::install(&plan, &installer, install::LIMIT).await;
    assert_eq!(failed, Err(Cause::Download));
    assert!(!plan.folder.join("ran").exists());
}

/// One recipe whose script cannot be fetched: the vendor of the test refuses each connection.
static CLOSED_VENDOR: &[Recipe] = &[Recipe {
    program: Program::Codex,
    source: "https://127.0.0.1:1/install.sh",
    sha256: [0xab; 32],
    version: "0.71.0",
    arguments: &[],
    binary: "bin/codex",
    binary_sha256: [0xcd; 32],
    environment: &[],
}];

/// The frame `installed` that `serve` sends for one install of `program`.
async fn reported(installer: Installer, program: Program) -> Installed {
    let (requests, queue) = tokio::sync::mpsc::channel(1);
    let (outbound, mut frames) = tokio::sync::mpsc::channel(1);
    tokio::spawn(install::serve(Arc::new(installer), queue, outbound));
    let request = Install {
        request: uuid::Uuid::now_v7(),
        program,
    };
    requests.send(request).await.expect("queued");
    let Some(FromRunner::Installed(frame)) = frames.recv().await else {
        panic!("an installed frame");
    };
    frame
}

#[tokio::test]
async fn bot_062_installed_names_the_source_and_the_sha256_of_the_recipe() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut with_recipe = installer(folder.path(), loopback());
    with_recipe.catalogue = CLOSED_VENDOR;
    let named = reported(with_recipe, Program::Codex).await;
    assert_eq!(named.outcome, InstallOutcome::Failed);
    assert_eq!(named.cause.as_ref().map(Code::as_str), Some("download"));
    assert_eq!(
        named.source.as_deref(),
        Some("https://127.0.0.1:1/install.sh")
    );
    assert_eq!(named.sha256, Some("ab".repeat(32)));

    let other = tempfile::tempdir().expect("a folder");
    let no_recipe = reported(installer(other.path(), loopback()), Program::Codex).await;
    assert_eq!(
        (no_recipe.source, no_recipe.sha256),
        (None, None),
        "no recipe, no script"
    );
}
