use std::path::Path;

#[test]
fn th49_the_child_refuses_a_substituted_worktree_inode() {
    let workspace = tempfile::tempdir().expect("workspace");
    let executable = Path::new(env!("CARGO_BIN_EXE_anima-daemon"));
    let checked = std::process::Command::new(executable)
        .arg("local-terminal-helper")
        .arg(workspace.path())
        .args(["0", "0", "/dev/null", "24", "80"])
        .status()
        .expect("run helper");
    assert!(!checked.success());
}
