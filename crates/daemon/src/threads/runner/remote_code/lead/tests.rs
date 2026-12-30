//! The tools of the lead of a workstream through the real broker, adapter and socket (WKS-014,
//! K10 Section 6.5 E), with a hub of the test.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use agent_threads::drive::Program;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{BAD_ANSWER, NO_ANSWER, NOT_LEAD, TOO_MANY, proved};
use crate::remote_code::{Store, policy::Refusal, wire::ClaimedLaunch, wire::ThreadTools};
use crate::threads::thread_mcp::{Broker, TREE, UNAVAILABLE};

mod bench;
mod ends;
mod launches;
mod runner;
use bench::{Bench, Reply, adapt, call, list, plant};

const TOOL: &str = "anima_workstream_propose_piece";

fn words(reply: &Value) -> (&str, bool) {
    let result = &reply["result"];
    let text = result["content"][0]["text"].as_str().expect("text");
    (text, result["isError"] == true)
}

#[tokio::test]
async fn wks_014_a_lead_lists_and_calls_the_tools_of_the_hub_in_its_own_thread() {
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    let tools = json!([{"name": TOOL, "description": "d", "inputSchema": {"type": "object"},
        "annotations": {"readOnlyHint": false}}]);
    bench.hub.answers(200, json!({"tools": tools}).to_string());
    bench
        .hub
        .answers(200, r#"{"content":"{\"piece\":1}","refused":false}"#);
    let other = Uuid::now_v7();
    let arguments = json!({"key": "k1", "thread": other, "device": other, "workstream": other});
    let replies = bench.ask(&path, vec![list(), call(TOOL, &arguments)]).await;
    assert_eq!(replies[0]["result"]["tools"], tools);
    assert_eq!(words(&replies[1]), (r#"{"piece":1}"#, false));
    let seen: Vec<Value> = (bench.hub.seen().iter())
        .map(|body| serde_json::from_str(body).expect("JSON"))
        .collect();
    let (device, thread) = (bench.config.device, bench.thread);
    assert_eq!(
        seen,
        [
            json!({"device": device, "thread": thread, "list": true}),
            json!({"device": device, "thread": thread,
                "call": {"name": TOOL, "arguments": arguments}}),
        ],
        "the thread is that of the credential, whatever the arguments name"
    );
}

#[tokio::test]
async fn thr_127_the_credential_is_in_a_private_file_and_in_no_configuration() {
    let mut bench = Bench::new().await;
    let config = bench
        .lead
        .claude_config(bench.thread, Path::new(bench::ADAPTER))
        .expect("a configuration");
    let path = bench.credential(bench.thread);
    assert!(!config.exists(), "a new credential ends the one before it");
    let mode = std::fs::metadata(&path).expect("a file").permissions();
    assert_eq!(mode.mode() & 0o777, 0o600);
    let token = std::fs::read(&path).expect("the credential");
    assert_eq!(token.len(), 32);
    for file in std::fs::read_dir(path.parent().expect("a folder")).expect("reads") {
        let file = file.expect("an entry").path();
        if file != path {
            let held = std::fs::read(&file).expect("reads");
            assert!(!held.windows(32).any(|bytes| bytes == token), "{file:?}");
        }
    }
    bench.lead.revoke(bench.thread);
    assert!(!path.exists(), "the end of the thread removes the file");
}

#[tokio::test]
async fn wks_014_no_other_credential_calls_the_tools_of_a_lead() {
    let mut bench = Bench::new().await;
    let live = bench.credential(bench.thread);
    let old = std::fs::read(&live).expect("the credential");
    let folder = live.parent().expect("a folder").to_owned();
    let mut tree = Broker::bind(&bench.threads, &TREE).expect("the broker of the trees");
    let (of_tree, _) = tree.issue(bench.thread, None).expect("a credential");
    let of_tree = std::fs::read(of_tree.credential).expect("the credential of a tree");
    // The launch is tried again: the first credential is stale, and only a copy of it is left.
    let live = bench.credential(bench.thread);
    let live_token = std::fs::read(&live).expect("the credential");
    let copies = [("stale", &old), ("tree", &of_tree), ("guess", &vec![9; 32])];
    for (name, token) in copies {
        let copy = folder.join(name);
        plant(&copy, token);
        let replies = bench.ask(&copy, vec![list(), call(TOOL, &json!({}))]).await;
        assert_eq!(replies[0]["error"]["message"], UNAVAILABLE, "{name}");
        assert_eq!(words(&replies[1]), (UNAVAILABLE, true), "{name}");
    }
    bench.lead.revoke(bench.thread);
    let copy = folder.join("revoked");
    plant(&copy, &live_token);
    let replies = bench.ask(&copy, vec![call(TOOL, &json!({}))]).await;
    assert_eq!(words(&replies[0]), (UNAVAILABLE, true));
    assert_eq!(bench.hub.seen().len(), 0, "nothing went to the hub");
}

#[tokio::test]
async fn wks_014_the_credential_of_a_lead_has_no_tool_of_a_tree() {
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    let mut tree = Broker::bind(&bench.threads, &TREE).expect("the broker of the trees");
    let copy = bench.threads.join("tree-credentials").join("lead");
    plant(&copy, &std::fs::read(&path).expect("the credential"));
    let asked = adapt(&copy, vec![call("anima_thread_children", &json!({}))]);
    let replies = tokio::select! {
        replies = asked => replies,
        _ = tree.next() => panic!("the credential of a lead opened the tools of a tree"),
    };
    assert_eq!(words(&replies[0]), (UNAVAILABLE, true));
    // The name of a tool of a tree is any name to the hub, which has no such tool.
    bench
        .hub
        .answers(200, r#"{"content":"no such tool","refused":true}"#);
    let asked = vec![call("anima_thread_children", &json!({}))];
    let replies = bench.ask(&path, asked).await;
    assert_eq!(words(&replies[0]), ("no such tool", true));
}

#[tokio::test]
async fn wks_014_a_thread_that_was_not_launched_as_a_lead_sends_nothing() {
    let mut bench = Bench::launched(None).await;
    let path = bench.credential(bench.thread);
    let replies = bench.ask(&path, vec![call(TOOL, &json!({}))]).await;
    assert_eq!(words(&replies[0]), (NOT_LEAD, true));
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    bench.config.hub = crate::config::origin::Origin::parse("https://other.example").expect("one");
    let replies = bench.ask(&path, vec![call(TOOL, &json!({}))]).await;
    assert_eq!(words(&replies[0]), (NOT_LEAD, true), "a different hub");
    assert_eq!(bench.hub.seen().len(), 0);
}

#[tokio::test]
async fn wks_014_each_answer_that_is_not_a_result_says_what_to_do() {
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    let big = json!({"content": "a".repeat(1024 * 1024), "refused": false}).to_string();
    let cases = [
        (
            200,
            r#"{"content":"The person finished it.","refused":true}"#,
            "The person finished it.",
        ),
        (404, r#"{"error":"THREAD_UNKNOWN"}"#, NOT_LEAD),
        (429, r#"{"error":"RATE_LIMITED"}"#, TOO_MANY),
        (502, "", NO_ANSWER),
        (400, r#"{"error":"MALFORMED"}"#, BAD_ANSWER),
        (200, "not json", BAD_ANSWER),
        (200, r#"{"tools":[]}"#, BAD_ANSWER),
        (200, big.as_str(), BAD_ANSWER),
    ];
    for (sent, (status, body, expected)) in cases.into_iter().enumerate() {
        bench.hub.answers(status, body);
        let replies = bench.ask(&path, vec![call(TOOL, &json!({}))]).await;
        assert_eq!(words(&replies[0]), (expected, true), "{status}");
        assert_eq!(
            bench.hub.seen().len(),
            sent + 1,
            "an answer is not asked again"
        );
    }
    bench.hub.answers(404, r#"{"error":"THREAD_UNKNOWN"}"#);
    let replies = bench.ask(&path, vec![list()]).await;
    assert_eq!(replies[0]["error"]["message"], NOT_LEAD);
}

#[tokio::test]
async fn wks_014_a_call_with_no_answer_goes_once_more_and_is_the_same_call() {
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    let asked = || vec![call(TOOL, &json!({"key": "k1", "text": "say é"}))];
    bench.hub.will(Reply::Silent);
    let replies = bench.ask(&path, asked()).await;
    assert_eq!(words(&replies[0]), ("done", false), "the repeat answers");
    let seen = bench.hub.seen();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0], seen[1]);

    bench.hub.will(Reply::Silent);
    bench.hub.will(Reply::Silent);
    let replies = bench.ask(&path, asked()).await;
    assert_eq!(words(&replies[0]), (NO_ANSWER, true));
    assert_eq!(bench.hub.seen().len(), 4, "one repeat at most");

    bench.hub.answers(503, r#"{"error":"UNAVAILABLE"}"#);
    let replies = bench.ask(&path, asked()).await;
    assert_eq!(words(&replies[0]), ("done", false), "a busy hub");
    let seen = bench.hub.seen();
    assert_eq!((seen.len(), &seen[4]), (6, &seen[5]));
    bench.hub.answers(503, r#"{"error":"UNAVAILABLE"}"#);
    bench.hub.answers(503, r#"{"error":"UNAVAILABLE"}"#);
    let replies = bench.ask(&path, asked()).await;
    assert_eq!(words(&replies[0]), (NO_ANSWER, true));
    assert_eq!(bench.hub.seen().len(), 8, "one repeat at most");

    bench.url = "http://127.0.0.1:1".to_owned();
    let replies = bench.ask(&path, asked()).await;
    assert_eq!(words(&replies[0]), (NO_ANSWER, true), "no connection");
}

#[tokio::test]
async fn wks_014_a_call_past_64_kib_gets_words_and_the_adapter_goes_on() {
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    let huge = call(TOOL, &json!({"text": "a".repeat(64 * 1024)}));
    let most = call(TOOL, &json!({"text": "a".repeat(64 * 1024 - 400)}));
    let array = call(TOOL, &json!([1]));
    let replies = bench.ask(&path, vec![huge, array, most]).await;
    assert_eq!(words(&replies[0]), ("The call is too large.", true));
    assert_eq!(replies[1]["error"]["code"], -32602);
    assert_eq!(words(&replies[2]), ("done", false));
    let seen = bench.hub.seen();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].len() <= 64 * 1024, "{}", seen[0].len());
}

#[tokio::test]
async fn wks_014_the_calls_of_a_device_go_to_the_hub_one_after_the_other() {
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    let mut programs = tokio::task::JoinSet::new();
    for _ in 0..12 {
        let path = path.clone();
        programs.spawn(async move { adapt(&path, vec![call(TOOL, &json!({}))]).await });
    }
    let replies = bench.serve(programs.join_all()).await;
    assert!(replies.iter().all(|one| words(&one[0]) == ("done", false)));
    assert_eq!(bench.hub.seen().len(), 12);
    assert_eq!(bench.hub.most(), 1);
}

#[tokio::test]
async fn wks_014_a_call_that_waits_too_long_for_its_turn_gets_words_and_is_not_sent() {
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    let turn = std::sync::Arc::clone(&bench.lead.turn);
    let taken = turn.acquire().await.expect("the turn");
    bench.lead.most_wait = std::time::Duration::from_millis(100);
    let replies = bench.ask(&path, vec![call(TOOL, &json!({}))]).await;
    assert_eq!(words(&replies[0]), (NO_ANSWER, true));
    assert_eq!(bench.hub.seen().len(), 0);
    drop(taken);
    bench.lead.most_wait = super::RELAY_TIME;
    let replies = bench.ask(&path, vec![call(TOOL, &json!({}))]).await;
    assert_eq!(words(&replies[0]), ("done", false));
}

/// The log of the thread of a test.
#[derive(Clone, Default)]
struct Log(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("lock").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn log_007_nothing_of_a_call_or_its_answer_is_in_the_log() {
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let _log = tracing::subscriber::set_default(subscriber);
    let mut bench = Bench::new().await;
    let path = bench.credential(bench.thread);
    bench
        .hub
        .answers(200, r#"{"content":"marker-answer","refused":true}"#);
    bench.hub.answers(200, "marker-bad-answer");
    let asked = || call("marker-name", &json!({"text": "marker-argument"}));
    let replies = bench.ask(&path, vec![asked(), asked()]).await;
    assert_eq!(words(&replies[0]), ("marker-answer", true));
    tracing::warn!("the log works");
    let text = String::from_utf8_lossy(&log.0.lock().expect("lock")).into_owned();
    assert!(text.contains("the log works"));
    assert!(!text.contains("marker"), "{text}");
}
