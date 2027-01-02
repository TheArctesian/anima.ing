use super::*;

fn repository() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a folder");
    let root = dir.path().canonicalize().expect("its path");
    for folder in ["work/.git", "work/deep/er"] {
        std::fs::create_dir_all(root.join(folder)).expect("a folder");
    }
    (dir, root)
}

fn of(env: &[(String, String)], name: &str) -> Option<String> {
    let mut values = env.iter().filter(|(named, _)| named == name);
    let value = values.next().map(|(_, value)| value.clone());
    assert!(values.next().is_none(), "{name} comes one time");
    value
}

#[test]
fn th262_ask_gets_the_instructions_of_the_repository_and_no_file_from_outside_it() {
    let (_dir, root) = repository();
    let work = root.join("work");
    std::fs::write(root.join("AGENTS.md"), "above the repository").expect("a file");
    std::fs::write(root.join("secret"), "private").expect("a file");
    std::fs::write(work.join("AGENTS.md"), "root").expect("a file");
    std::fs::write(work.join("CLAUDE.md"), "not read beside AGENTS.md").expect("a file");
    std::os::unix::fs::symlink(root.join("secret"), work.join("deep/AGENTS.md")).expect("a link");
    std::fs::write(work.join("deep/er/CLAUDE.md"), "deep").expect("a file");
    assert_eq!(
        instruction_files(&work.join("deep/er")),
        [work.join("AGENTS.md"), work.join("deep/er/CLAUDE.md")]
    );
    assert_eq!(instruction_files(&root.join("gone")), Vec::<PathBuf>::new());
}

#[test]
fn th262_the_variables_of_the_mode_replace_those_of_the_person() {
    let (_dir, root) = repository();
    let work = root.join("work");
    std::fs::write(work.join("AGENTS.md"), "root").expect("a file");
    let person = || {
        ["OPENCODE_CONFIG_CONTENT", "HOME"]
            .map(|name| (name.to_owned(), "of the person".to_owned()))
            .to_vec()
    };
    let env = with_variables((Program::Opencode, Mode::Ask), Some(&work), person());
    let settings = of(&env, "OPENCODE_CONFIG_CONTENT").expect("the settings");
    assert!(settings.contains(&*work.join("AGENTS.md").to_string_lossy()));
    assert!(!settings.contains("of the person"));
    assert_eq!(of(&env, "HOME").as_deref(), Some("of the person"));
    assert_eq!(
        with_variables((Program::Codex, Mode::Ask), Some(&work), person()),
        person()
    );
}

#[test]
fn th262_ask_starts_only_in_a_measured_version() {
    let said = |version| match measured(Program::Opencode, Mode::Ask, version) {
        Err(Refusal::CannotStart { said }) => said,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        measured(Program::Opencode, Mode::Ask, Some("opencode v2.7.0")),
        Ok(())
    );
    assert!(said(Some("opencode v2.7.1")).contains("2.7.1"));
    assert!(said(None).contains("Full access"));
    assert_eq!(measured(Program::Opencode, Mode::FullAccess, None), Ok(()));
    assert_eq!(measured(Program::Copilot, Mode::Ask, None), Ok(()));
}
