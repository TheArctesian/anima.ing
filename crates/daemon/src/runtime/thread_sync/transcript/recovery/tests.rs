use super::super::{read, save};
use super::*;
use crate::config::private_file;
use serde_json::json;
use std::fs;

const SESSION: &str = "4f1d2c3b-0000-4000-8000-00000000c1a0";

fn fixture() -> (tempfile::TempDir, Home, Source) {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().to_owned());
    private_file::write(dir.path(), SETTINGS, br#"{"shareTranscripts":true}"#).unwrap();
    let project = dir.path().join(".claude/projects/-w-anima");
    fs::create_dir_all(&project).unwrap();
    let lines = [
        json!({"type":"user","timestamp":"2099-01-01T00:00:01Z","cwd":"/w/anima","message":{"content":"Check the build"}}),
        json!({"type":"assistant","timestamp":"2099-01-01T00:00:02Z","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"private input"}}]}}),
        json!({"type":"assistant","timestamp":"2099-01-01T00:00:03Z","message":{"stop_reason":"end_turn","content":[{"type":"text","text":"Tests passed"}]}}),
    ];
    fs::write(
        project.join(format!("{SESSION}.jsonl")),
        lines.map(|v| format!("{v}\n")).concat(),
    )
    .unwrap();
    let source = Source {
        user: dir.path().to_owned(),
        folder: "/w/anima".into(),
        session: SESSION.to_owned(),
        program: "claude_code".into(),
        started: "2099-01-01T00:00:00Z".parse().unwrap(),
    };
    (dir, home, source)
}

#[tokio::test]
async fn restored_thread_recovers_once_and_continues_with_runner_sequences() {
    let (_dir, home, source) = fixture();
    let policy = UsageSettings::default();
    let id = Uuid::now_v7();
    let thread: ThreadRow = serde_json::from_value(json!({
        "id":id,"program":"claude_code","state":"stopped","mode":"ask","folder":source.folder,
        "started":source.started,"session":SESSION,"title":"Build","open":[]
    }))
    .unwrap();
    let row = crate::runtime::thread_sync::summary(&thread, &source.user, &policy).unwrap();
    let mut journal = Journal::default();
    Recovery::default()
        .scan(&source.user, &[thread], (&home, &policy))
        .recover(&row, &mut journal)
        .await;
    assert_eq!(journal.pending.len(), 2);
    assert_eq!(journal.pending[0].content["text"], "Check the build");
    assert_eq!(journal.pending[1].content["event"]["text"], "Tests passed");
    assert_eq!(journal.observed, 0);
    assert!(save(&home, "test-journal", &journal));
    let mut restored = read(&home, "test-journal").unwrap();
    restored.recover(source.messages(&home, &policy).unwrap());
    assert_eq!(restored.pending.len(), 2);
    restored.accepted = 2;
    restored.pending.clear();
    assert!(!restored.can_recover());
    restored.record(vec![agent_threads::control::Update {
        thread: id,
        seq: 9200,
        change: agent_threads::control::Change::Prompt {
            text: "Next".into(),
            source: "local".into(),
            images: 0,
            files: vec![],
        },
    }]);
    assert_eq!(restored.pending[0].sequence, 3);
    assert_eq!(restored.observed, 9200);
}

#[test]
fn only_the_original_opted_in_session_is_eligible() {
    let (_dir, home, mut source) = fixture();
    let policy = UsageSettings::default();
    assert!(source.messages(&home, &policy).is_some());
    let original = source.started;
    source.started = DateTime::UNIX_EPOCH;
    assert!(source.messages(&home, &policy).is_none());
    source.started = "2099-01-01T00:00:02Z".parse().unwrap();
    assert!(source.messages(&home, &policy).is_none());
    source.started = original;
    source.folder = "/another".into();
    assert!(source.messages(&home, &policy).is_none());
    source.folder = "/w/anima".into();
    private_file::write(home.dir(), SETTINGS, br#"{"shareTranscripts":false}"#).unwrap();
    assert!(source.messages(&home, &policy).is_none());
}

#[test]
fn codex_recovery_honors_exclusions_and_requires_the_correct_session() {
    let (dir, home, mut source) = fixture();
    let folder = dir.path().join(".codex/sessions/2099/01/01");
    fs::create_dir_all(&folder).unwrap();
    let meta = json!({"timestamp":"2099-01-01T00:00:01Z","type":"session_meta","payload":{"id":SESSION,"cwd":"/w/anima"}});
    let prompt = json!({"timestamp":"2099-01-01T00:00:02Z","type":"event_msg","payload":{"type":"user_message","message":"Test"}});
    fs::write(
        folder.join(format!("rollout-{SESSION}.jsonl")),
        format!("{meta}\n{prompt}\n"),
    )
    .unwrap();
    source.program = "codex".into();
    assert_eq!(
        source.messages(&home, &UsageSettings::default()).unwrap()[0]["text"],
        "Test"
    );
    source.session = Uuid::now_v7().to_string();
    assert!(source.messages(&home, &UsageSettings::default()).is_none());
    source.session = SESSION.into();
    private_file::write(
        home.dir(),
        "agent-usage.json",
        br#"{"excludedFolders":["/w/anima"]}"#,
    )
    .unwrap();
    let policy = UsageSettings::read(&home).unwrap();
    assert!(source.messages(&home, &policy).is_none());
}

#[test]
fn old_receipts_and_live_or_discarded_content_are_not_backfilled() {
    let journal: Journal =
        serde_json::from_value(json!({"accepted":1,"observed":33,"pending":[]})).unwrap();
    assert!(!journal.can_recover());
    let mut state = Journal {
        accepted: 1,
        observed: 33,
        only_state: true,
        ..Journal::default()
    };
    state.recover(vec![json!({"change":"prompt","text":"hello"})]);
    assert_eq!(state.pending[0].sequence, 2);
    assert!(!state.can_recover());
}

#[tokio::test]
async fn failed_runner_page_is_not_an_empty_history_or_a_partial_success() {
    use agent_threads::control::{Action, Call, Change, Outcome, Reply, SOCKET, Update};
    use std::os::unix::fs::PermissionsExt as _;
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
    use tokio::net::UnixListener;
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().to_owned());
    let id = Uuid::now_v7();
    let folder = dir.path().join("threads");
    fs::create_dir(&folder).unwrap();
    let path = folder.join(SOCKET);
    let socket = UnixListener::bind(&path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    let runner = tokio::spawn(async move {
        for (index, before) in [u64::MAX, 7, u64::MAX].into_iter().enumerate() {
            let (stream, _) = socket.accept().await.unwrap();
            let (reader, mut writer) = stream.into_split();
            let line = BufReader::new(reader)
                .lines()
                .next_line()
                .await
                .unwrap()
                .unwrap();
            let call: Call = serde_json::from_str(&line).unwrap();
            assert_eq!(
                call.action,
                Action::Earlier {
                    thread: id,
                    before,
                    most: 64
                }
            );
            if before == 7 {
                continue;
            }
            let updates = if index == 0 {
                vec![Update {
                    thread: id,
                    seq: 7,
                    change: Change::Prompt {
                        text: "tail".into(),
                        images: 0,
                        source: "local".into(),
                        files: vec![],
                    },
                }]
            } else {
                Vec::new()
            };
            let answer = Reply::Done {
                id: call.id,
                result: Outcome::Earlier { updates },
            };
            let mut line = serde_json::to_vec(&answer).unwrap();
            line.push(b'\n');
            writer.write_all(&line).await.unwrap();
        }
    });
    assert_eq!(super::super::earlier(&home, id, 0).await, None);
    assert_eq!(super::super::earlier(&home, id, 0).await, Some(Vec::new()));
    runner.await.unwrap();
}
