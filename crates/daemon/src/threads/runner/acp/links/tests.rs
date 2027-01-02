use std::os::unix::fs::symlink;

use agent_threads::drive::acp::OPENCODE;
use serde_json::json;

use super::*;

/// The words of the question for a write to `path` in `folder`.
fn asked(path: &Path, folder: &Path) -> String {
    let line = json!({"jsonrpc":"2.0", "id":"1", "method":"session/request_permission", "params":{
        "sessionId":"s",
        "toolCall":{"toolCallId":"c", "name":"write", "title":"write", "kind":"edit",
            "locations":[{"path":path}], "rawInput":{"path":path, "content":"x".repeat(agent_threads::MAX_OUTPUT)}},
        "options":[{"optionId":"once", "kind":"allow_once", "name":"Yes"}, {"optionId":"no", "kind":"reject_once", "name":"No"}]}});
    let mut events = OPENCODE.read(line.to_string().as_bytes());
    named(&mut events, Some(&line), folder);
    match &events[..] {
        [DriveEvent::Request(request)] => request.subject.clone(),
        other => panic!("no question: {other:?}"),
    }
}

#[test]
fn th262_a_link_of_the_repository_is_shown_with_its_real_file() {
    let dir = tempfile::tempdir().expect("a folder");
    let root = dir.path().canonicalize().expect("its path");
    let work = root.join("work");
    std::fs::create_dir(&work).expect("a folder");
    std::fs::create_dir(root.join("home")).expect("a folder");
    std::fs::write(root.join("home/.zshrc"), "").expect("a file");
    std::fs::write(work.join("plain"), "").expect("a file");
    symlink("../home/.zshrc", work.join("config")).expect("a link");
    symlink(root.join("home"), work.join("docs")).expect("a link");
    symlink("../home/new", work.join("dangling")).expect("a link");
    for (path, real) in [
        ("config", Some("home/.zshrc")),
        ("docs/made", Some("home/made")),
        ("dangling", Some("home/new")),
        ("plain", None),
        ("not/there", None),
    ] {
        let real = real.map(|real| root.join(real));
        assert_eq!(behind(&work.join(path), &work), real, "{path}");
    }
    let question = asked(&work.join("config"), &work);
    let real = format!(
        "The real file is {:?}.",
        root.join("home/.zshrc").to_string_lossy()
    );
    assert!(
        question
            .lines()
            .next()
            .is_some_and(|line| line.ends_with(&real))
    );
    assert!(!asked(&work.join("plain"), &work).contains("real file"));
    // A thread in a folder that is itself below a link.
    symlink(&work, root.join("short")).expect("a link");
    let short = root.join("short");
    assert_eq!(behind(&short.join("plain"), &short), None);
    symlink("loop", work.join("loop")).expect("a link");
    behind(&work.join("loop"), &work);
}
