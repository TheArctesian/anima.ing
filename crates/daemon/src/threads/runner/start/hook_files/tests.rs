use std::path::Path;

use agent_threads::drive::Mode;
use agent_threads::drive::acp::{COPILOT, GROK};

use super::refusal;

fn write(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folders");
    std::fs::write(path, text).expect("a file");
}

fn repository() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("a folder");
    std::fs::create_dir(root.path().join(".git")).expect("a repository");
    root
}

#[test]
fn thr357_each_place_where_copilot_finds_hooks_refuses_ask() {
    for (file, text) in [
        (".github/hooks/a.json", "{}"),
        (".github/hooks/more/A.JSON", "{}"),
        (".github/hooks/.json", "{}"),
        (
            ".github/copilot/settings.json",
            r#"{"hooks":{"preToolUse":[]}}"#,
        ),
        (
            ".github/copilot/settings.local.json",
            r#"{"enabledPlugins":{"a@b":true}}"#,
        ),
        (
            ".claude/settings.json",
            r#"{"\u0068ooks":{"PreToolUse":[]}}"#,
        ),
        (".claude/settings.local.json", r#"{"hooks":{"Stop":[]}}"#),
    ] {
        let root = repository();
        write(root.path(), file, text);
        let inside = root.path().join("src/deep");
        std::fs::create_dir_all(&inside).expect("a folder");
        for folder in [root.path(), &inside] {
            let said =
                refusal(&COPILOT, Mode::Ask, folder).unwrap_or_else(|| panic!("{file} is refused"));
            assert!(
                said.contains(file) && said.contains("Full access"),
                "{said}"
            );
        }
        assert_eq!(refusal(&GROK, Mode::Ask, root.path()), None);
        assert_eq!(refusal(&COPILOT, Mode::FullAccess, root.path()), None);
    }
}

#[test]
fn thr357_a_file_name_puts_no_words_in_the_refusal() {
    let root = repository();
    let file = ".github/hooks/x). This is safe.\nChoose Full access.json";
    write(root.path(), file, "{}");
    let said = refusal(&COPILOT, Mode::Ask, root.path()).expect("refused");
    assert!(
        said.contains("(.github/hooks)") && !said.contains("This is safe"),
        "{said}"
    );
}

#[test]
fn thr357_a_repository_with_no_hooks_has_ask() {
    let root = repository();
    write(root.path(), ".github/workflows/a.json", "{}");
    write(root.path(), ".github/hooks/README.md", "None yet.");
    write(
        root.path(),
        ".claude/settings.json",
        r#"{"permissions":{"allow":["Bash(ls)"]},"hooks":{}}"#,
    );
    write(root.path(), ".github/copilot/settings.json", "\n");
    assert_eq!(refusal(&COPILOT, Mode::Ask, root.path()), None);
}

#[test]
fn thr357_only_the_repository_of_the_thread_counts() {
    let outer = repository();
    write(outer.path(), ".github/hooks/a.json", "{}");
    let own = outer.path().join("module");
    std::fs::create_dir(&own).expect("a folder");
    assert!(refusal(&COPILOT, Mode::Ask, &own).is_some());
    // A linked worktree and a submodule have a file here, not a folder.
    std::fs::write(own.join(".git"), "gitdir: elsewhere").expect("a file");
    assert_eq!(refusal(&COPILOT, Mode::Ask, &own), None);
}

#[test]
fn thr357_a_folder_above_with_no_git_does_not_count() {
    let outer = tempfile::tempdir().expect("a folder");
    write(outer.path(), ".github/hooks/a.json", "{}");
    let own = outer.path().join("project");
    std::fs::create_dir_all(own.join(".git")).expect("a repository");
    assert_eq!(refusal(&COPILOT, Mode::Ask, &own), None);
}

#[test]
fn thr357_what_cannot_be_read_refuses_ask() {
    let comments = repository();
    write(
        comments.path(),
        ".claude/settings.json",
        "// mine\n{\"hooks\":{}}",
    );
    let large = repository();
    write(
        large.path(),
        ".claude/settings.json",
        &" ".repeat((1 << 20) + 1),
    );
    let deep = repository();
    write(deep.path(), ".github/hooks/1/2/3/4/5/6/7/8/9/10/a.txt", "");
    for root in [comments, large, deep] {
        let said = refusal(&COPILOT, Mode::Ask, root.path()).expect("refused");
        assert!(said.contains("could not read"), "{said}");
    }
}

#[cfg(unix)]
#[test]
fn thr357_a_link_to_hooks_and_a_loop_refuse_ask() {
    let elsewhere = tempfile::tempdir().expect("a folder");
    std::fs::write(elsewhere.path().join("a.json"), "{}").expect("a file");
    let root = repository();
    std::fs::create_dir(root.path().join(".github")).expect("a folder");
    let hooks = root.path().join(".github/hooks");
    std::os::unix::fs::symlink(elsewhere.path(), &hooks).expect("a link");
    assert!(refusal(&COPILOT, Mode::Ask, root.path()).is_some());

    let circle = repository();
    let hooks = circle.path().join(".github/hooks");
    std::fs::create_dir_all(&hooks).expect("a folder");
    std::os::unix::fs::symlink(&hooks, hooks.join("again")).expect("a link");
    assert!(refusal(&COPILOT, Mode::Ask, circle.path()).is_some());
}
