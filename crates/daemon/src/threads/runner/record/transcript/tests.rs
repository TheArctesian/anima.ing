use super::*;
use serde_json::json;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;

fn fixture() -> (tempfile::TempDir, std::path::PathBuf, Thread) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("threads");
    fs::create_dir(&dir).unwrap();
    let row = serde_json::from_value(json!({
        "id":Uuid::now_v7(),"program":"claude_code","state":"stopped","mode":"ask",
        "folder":root.path(),"started":"2026-11-01T00:00:00Z","title":"Build","open":[]
    }))
    .unwrap();
    (root, dir, Thread::new(row, None, None))
}

fn enable(root: &Path) {
    private_file::write(root, "thread-sync.json", br#"{"shareTranscripts":true}"#).unwrap();
}

fn prompt(text: &str) -> Change {
    Change::Prompt {
        text: text.into(),
        source: "private origin".into(),
        images: 1,
        files: vec!["private name".into()],
    }
}

fn record(dir: &Path, thread: &mut Thread, change: Change) {
    let update = thread.note(change);
    capture(dir, &thread.row, &update);
}

#[test]
fn restart_without_provider_preserves_numbers_and_only_redacted_conversation() {
    let (root, dir, mut thread) = fixture();
    enable(root.path());
    let secret = ["ghp_", "FAKEfake0123456789FAKEfake0123456789"].concat();
    record(&dir, &mut thread, prompt(&format!("check\0 {secret}")));
    record(
        &dir,
        &mut thread,
        Change::Said {
            event: DriveEvent::TextDelta {
                text: "partial".into(),
            },
        },
    );
    record(
        &dir,
        &mut thread,
        Change::Said {
            event: DriveEvent::Message {
                text: "child".into(),
                parent: Some("tool".into()),
            },
        },
    );
    record(&dir, &mut thread, Body::Reply("done".into()).change());
    let path = dir.join(name(thread.row.id));
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let bytes = fs::read_to_string(path).unwrap();
    for omitted in [
        secret.as_str(),
        "private origin",
        "private name",
        "partial",
        "child",
        "\\u0000",
    ] {
        assert!(!bytes.contains(omitted));
    }
    let mut again = Thread::restore(thread.saved(), None);
    restore(&dir, &mut again);
    let page: Vec<_> = again.kept_before(u64::MAX, 64, 1 << 20).collect();
    assert_eq!(page.iter().map(|u| u.seq).collect::<Vec<_>>(), [1, 4]);
    assert_eq!(page[1].change, Body::Reply("done".into()).change());
    assert!(again.note(prompt("next")).seq > 4);
}

#[test]
fn no_opt_in_no_copy_and_revocation_or_exclusion_removes_history() {
    let (root, dir, mut thread) = fixture();
    let id = thread.row.id;
    let path = dir.join(name(id));
    record(&dir, &mut thread, prompt("private"));
    assert!(!path.exists());
    enable(root.path());
    record(&dir, &mut thread, prompt("shared"));
    assert!(!fs::read_to_string(&path).unwrap().contains("private"));
    let mut threads = BTreeMap::from([(id, thread)]);
    fs::remove_file(root.path().join("thread-sync.json")).unwrap();
    prune(&dir, &mut threads);
    assert!(!path.exists());
    enable(root.path());
    record(&dir, threads.get_mut(&id).unwrap(), prompt("more"));
    let settings = json!({"excludedFolders":[root.path()]});
    private_file::write(
        root.path(),
        "agent-usage.json",
        settings.to_string().as_bytes(),
    )
    .unwrap();
    prune(&dir, &mut threads);
    assert!(!path.exists());
}

#[test]
fn expiry_corruption_and_thread_removal_cannot_replay() {
    let (root, dir, mut thread) = fixture();
    enable(root.path());
    let path = dir.join(name(thread.row.id));
    record(&dir, &mut thread, prompt("old"));
    fs::File::open(&path)
        .unwrap()
        .set_modified(SystemTime::now() - LIFETIME)
        .unwrap();
    let mut again = Thread::restore(thread.saved(), None);
    restore(&dir, &mut again);
    assert_eq!(again.kept().count(), 0);
    assert!(!path.exists());
    private_file::write(&dir, &name(thread.row.id), b"broken").unwrap();
    restore(&dir, &mut again);
    assert_eq!(again.kept().count(), 0);
    record(&dir, &mut thread, prompt("new"));
    assert!(path.exists());
    prune(&dir, &mut BTreeMap::new());
    assert!(!path.exists());
}

#[test]
fn history_keeps_the_newest_entries_within_both_limits() {
    let mut history = History {
        thread: Uuid::nil(),
        consent: SystemTime::now(),
        lines: Vec::new(),
    };
    let line = |seq| Line {
        seq,
        body: Body::Prompt("a".into()),
    };
    history.lines = (1..=384).map(line).collect();
    history.encode(line(385)).unwrap();
    assert_eq!(history.lines.len(), MAX_LINES);
    assert_eq!(history.lines[0].seq, 2);
    for entry in &mut history.lines {
        entry.body = Body::Reply("x".repeat(3200));
    }
    assert!(history.encode(line(386)).unwrap().len() <= MAX_BYTES);
    assert_eq!(history.lines.last().unwrap().seq, 386);
}

#[test]
fn revocation_drops_restored_history_without_losing_new_live_updates() {
    let (root, dir, mut thread) = fixture();
    enable(root.path());
    record(&dir, &mut thread, prompt("old"));
    let id = thread.row.id;
    let mut again = Thread::restore(thread.saved(), None);
    restore(&dir, &mut again);
    let live = again.note(prompt("live"));
    let mut threads = BTreeMap::from([(id, again)]);
    fs::remove_file(root.path().join("thread-sync.json")).unwrap();
    prune(&dir, &mut threads);
    assert_eq!(threads[&id].kept().collect::<Vec<_>>(), vec![&live]);
}
