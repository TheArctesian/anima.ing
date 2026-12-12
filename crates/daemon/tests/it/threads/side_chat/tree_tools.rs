//! The real local broker and stdio adapter, driven with synthetic provider launches.

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use agent_threads::control::{Action, Outcome, Refusal};
use agent_threads::drive::{Mode, Program};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{call, kit, parent, request, wire};

const NAME: &str = "anima_thread_children";

#[tokio::test]
async fn th82_local_broker_binds_each_root_and_revokes_its_credential() {
    let mut kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let one = parent(&kit, &mut calls, &mut watch).await;
    let two = parent(&kit, &mut calls, &mut watch).await;
    let folder = kit.path("work");
    let launch = wire(&folder, "thread/start");
    let (one_file, two_file) = (credential(&launch[0]), credential(&launch[1]));
    let one_token = fs::read(&one_file).expect("live fixture credential");
    let two_token = fs::read(&two_file).expect("other live fixture credential");
    assert_eq!(one_token.len(), 32);
    assert_ne!(one_token, two_token);
    assert_eq!(
        fs::metadata(&one_file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_state(&probe(&one_file, &json!({}))[2]["result"], one);
    assert_state(&probe(&two_file, &json!({}))[2]["result"], two);
    assert_eq!(
        probe(&two_file, &json!({"thread": one}))[2]["error"]["code"],
        -32602,
        "a sibling cannot select a different tree",
    );

    let wrong = two_file.with_file_name("bad-fixture");
    write_private(&wrong, &[0xaf; 32]);
    assert_refused(&wrong);
    let stale = one_file.with_file_name("copied-fixture");
    write_private(&stale, &one_token);

    assert_excluded_routes(&mut calls, &folder, one).await;
    assert_state(&probe(&one_file, &json!({}))[2]["result"], one);

    assert_eq!(
        call(&mut calls, Action::Stop { thread: one }).await,
        Outcome::Stopped { all_ended: true }
    );
    assert!(!one_file.exists(), "stop removes the credential file");
    assert_refused(&stale);
    assert_state(&probe(&two_file, &json!({}))[2]["result"], two);

    let saved = fs::read(kit.threads().join("threads.json")).expect("runner record");
    for (path, token) in [(&one_file, &one_token), (&two_file, &two_token)] {
        assert!(!String::from_utf8_lossy(&saved).contains(path.to_str().unwrap()));
        assert!(
            !saved
                .windows(token.len())
                .any(|window| window == token.as_slice())
        );
    }

    kit.end_runner();
    assert!(
        !two_file.exists(),
        "runner shutdown removes the live credential"
    );
    kit.start();
    let mut restarted = kit.client().await;
    // The control socket binds before the runner replaces the broker directory.
    assert_eq!(call(&mut restarted, Action::Watch).await, Outcome::Ok);
    write_private(&two_file, &two_token);
    assert_refused(&two_file);
}

#[tokio::test]
async fn th82_unknown_codex_copies_keep_the_ordinary_launch() {
    let kit = kit();
    let (mut calls, mut watch) = (kit.client().await, kit.client().await);
    let folder = kit.path("work");

    let marker = folder.join("older-initialize");
    fs::write(&marker, "").expect("the running copy reports an older version");
    parent(&kit, &mut calls, &mut watch).await;
    let credentials = kit.threads().join("tree-credentials");
    let candidate = fs::read_dir(&credentials)
        .expect("the runner owns its credential directory")
        .next()
        .expect("the probed candidate got a pending credential")
        .expect("read the fixture candidate")
        .path();
    assert_refused(&candidate);
    fs::remove_file(marker).expect("remove the old handshake fixture");

    let older = super::CODEX.replacen("codex-cli 0.174.0", "codex-cli 0.170.0", 1);
    fs::write(kit.path("bin/codex"), older).expect("selected copy reports an older version");
    parent(&kit, &mut calls, &mut watch).await;

    assert_eq!(fs::read_dir(credentials).unwrap().count(), 1);
    let starts = wire(&folder, "thread/start");
    assert_eq!(starts.len(), 2);
    for start in starts {
        assert!(start["params"]["config"].get("mcp_servers").is_none());
    }
}

async fn assert_excluded_routes(calls: &mut super::Client, folder: &Path, one: Uuid) {
    fs::write(folder.join("release-goal"), "").expect("allow the side chat handshake");
    assert!(matches!(
        call(calls, request(one, super::FIRST)).await,
        Outcome::Started { .. }
    ));
    let forks = wire(folder, "thread/fork");
    assert_eq!(forks.len(), 1);
    assert!(forks[0]["params"]["config"].get("mcp_servers").is_none());

    let managed = Box::new(Action::Start {
        program: Program::Codex,
        folder: folder.to_owned(),
        provider_address: None,
        mode: Mode::FullAccess,
        model: None,
        effort: None,
        speed: None,
        prompt: "managed fixture".to_owned(),
        program_path: None,
        draft: None,
        attachments: vec![],
        worktree: false,
        base: None,
        profile: None,
    });
    assert_eq!(
        call(
            calls,
            Action::StartManaged {
                thread: Uuid::from_u128(777),
                start: managed
            }
        )
        .await,
        Outcome::Refused {
            why: Refusal::FromAnAgent
        },
    );
}

pub(super) fn credential(request: &Value) -> PathBuf {
    let servers = request["params"]["config"]["mcp_servers"]
        .as_object()
        .expect("MCP servers");
    assert_eq!(servers.len(), 1);
    let server = servers.values().next().unwrap();
    assert_eq!(server["command"], env!("CARGO_BIN_EXE_anima-daemon"));
    assert!(server.get("env").is_none());
    let args = server["args"].as_array().expect("MCP adapter arguments");
    assert_eq!(args.len(), 2);
    assert_eq!(args[0], "local-thread-mcp");
    PathBuf::from(args[1].as_str().unwrap())
}

fn write_private(path: &Path, bytes: &[u8]) {
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .expect("private fixture file")
        .write_all(bytes)
        .expect("private fixture bytes");
}

fn assert_state(result: &Value, thread: Uuid) {
    let body = result["content"][0]["text"]
        .as_str()
        .expect("the local tool returned JSON");
    let state: Value = serde_json::from_str(body).expect("bounded JSON state");
    assert_eq!(
        state,
        json!({"thread": {"id": thread, "state": "idle"}, "children": []})
    );
}

fn assert_refused(path: &Path) {
    assert_eq!(probe(path, &json!({}))[2]["result"]["isError"], true);
}

fn probe(path: &Path, arguments: &Value) -> Vec<Value> {
    tool(path, NAME, arguments)
}

/// One call of the tool `name` through the real stdio adapter: the replies to `initialize`,
/// `tools/list` and `tools/call`.
pub(super) fn tool(path: &Path, name: &str, arguments: &Value) -> Vec<Value> {
    let requests = [
        json!({"id": 1, "jsonrpc": "2.0", "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"id": 2, "jsonrpc": "2.0", "method": "tools/list"}),
        json!({"id": 3, "jsonrpc": "2.0", "method": "tools/call", "params": {"name": name, "arguments": arguments}}),
    ];
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_anima-daemon"))
        .arg("local-thread-mcp")
        .arg(path)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("runner's stdio adapter");
    let mut stdin = child.stdin.take().unwrap();
    for request in requests {
        writeln!(stdin, "{request}").unwrap();
    }
    drop(stdin);
    let output = child.wait_with_output().expect("local MCP reply");
    assert!(output.status.success());
    let replies: Vec<Value> = String::from_utf8(output.stdout)
        .expect("MCP stdout is JSONL")
        .lines()
        .map(|line| serde_json::from_str(line).expect("one MCP reply"))
        .collect();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(replies[1]["result"]["tools"][0]["name"], NAME);
    assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 5);
    replies
}
