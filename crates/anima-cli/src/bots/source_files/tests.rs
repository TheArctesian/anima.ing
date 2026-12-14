//! THR-292, TH222: which local files an import reads and sends.

use std::fs;

use super::*;

const SECRET: &str = "zq-made-up-secret-3318";

#[test]
fn th222_a_name_that_may_hold_a_secret_is_known_without_opening_the_file() {
    for path in [
        ".env",
        ".env.local",
        "auth.json",
        "auth-profiles.json",
        "github-token.md",
        "my-credentials.toml",
        "server.pem",
        "deploy.KEY",
        "credentials/bot.md",
        "sessions/x.json",
        "a/vault/SOUL.md",
    ] {
        assert!(may_hold_a_secret(path), "{path}");
    }
    for path in [
        "fix.md",
        "SOUL.md",
        "cron/jobs.json",
        "author.md",
        "keys.md",
    ] {
        assert!(!may_hold_a_secret(path), "{path}");
    }
}

#[test]
fn th222_each_source_takes_only_its_own_files() {
    assert!(Source::ClaudeCodeAgent.wants("fix.MD"));
    assert!(!Source::ClaudeCodeAgent.wants("fix.toml"));
    assert!(Source::CodexAgent.wants("fix.toml"));
    assert!(Source::GithubWorkflow.wants("ci.yaml"));
    assert!(Source::Hermes.wants("cron/jobs.json"));
    assert!(!Source::Hermes.wants("jobs.json"));
    assert!(Source::Openclaw.wants("IDENTITY.md"));
    assert!(Source::Orca.wants("dev.orca.bot-sharing/bot.json"));
    assert!(!Source::Orca.wants("bot.json"));
    assert!(Source::Anima.wants("nightly.json"));
}

#[test]
fn th222_a_profile_folder_is_read_with_its_cron_folder_only() {
    let root = tempfile::tempdir().expect("temporary folder");
    fs::create_dir_all(root.path().join("cron")).expect("folder");
    fs::create_dir_all(root.path().join("deep/cron")).expect("folder");
    fs::write(root.path().join("SOUL.md"), "Be kind.").expect("file");
    fs::write(root.path().join("cron/jobs.json"), "[]").expect("file");
    fs::write(root.path().join("deep/cron/jobs.json"), SECRET).expect("file");
    fs::write(root.path().join(".env"), SECRET).expect("file");
    let gathered = gather(Source::Hermes, &[root.path().to_path_buf()]).expect("read");
    let paths: Vec<&str> = gathered
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(paths, ["SOUL.md", "cron/jobs.json"]);
    assert!(
        gathered
            .files
            .iter()
            .all(|file| !file.text.contains(SECRET))
    );
    assert!(!format!("{gathered:?}").contains("Be kind."));
}

#[test]
fn th222_a_large_file_stays_and_too_much_text_is_refused_before_sending() {
    let root = tempfile::tempdir().expect("temporary folder");
    let large = "a".repeat(usize::try_from(MOST_FILE_BYTES).expect("fits") + 1);
    fs::write(root.path().join("large.md"), &large).expect("file");
    let gathered = gather(Source::ClaudeCodeAgent, &[root.path().to_path_buf()]).expect("read");
    assert!(gathered.files.is_empty());
    assert_eq!(
        gathered.skipped,
        [("large.md".to_owned(), "larger than 256 KiB".to_owned())]
    );

    let full = "b".repeat(250 * 1024);
    for index in 0..5 {
        fs::write(root.path().join(format!("agent-{index}.md")), &full).expect("file");
    }
    let refused = gather(Source::ClaudeCodeAgent, &[root.path().to_path_buf()]);
    assert!(matches!(refused, Err(Failure::Usage { .. })), "{refused:?}");
}

#[test]
fn th222_a_file_that_is_not_text_stays() {
    let root = tempfile::tempdir().expect("temporary folder");
    fs::write(root.path().join("binary.md"), [0xff, 0xfe, 0x00]).expect("file");
    let gathered = gather(Source::GrokAgent, &[root.path().to_path_buf()]).expect("read");
    assert!(gathered.files.is_empty());
    assert_eq!(gathered.skipped[0].1, "not text");
}
