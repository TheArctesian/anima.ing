use std::path::PathBuf;

use agent_threads::control::{BadProfile, MAX_PROFILES, ProfileRow, Refusal, USUAL, handle_ok};
use agent_threads::drive::Program;

use super::{Profiles, bound, made};

fn row(program: Program, handle: &str, folder: &str) -> ProfileRow {
    ProfileRow {
        program,
        handle: handle.to_owned(),
        description: None,
        folder: Some(PathBuf::from(folder)),
        default: false,
    }
}

fn two() -> Profiles {
    Profiles::default()
        .added(row(Program::ClaudeCode, "work", "/home/a/.claude-work"))
        .and_then(|profiles| profiles.added(row(Program::Codex, "work", "/home/a/.codex-work")))
        .expect("two profiles")
}

#[test]
fn au16_r784_a_handle_is_short_lower_case_and_never_the_usual_folder() {
    for good in ["work", "a", "client-2", "0", &"a".repeat(32)] {
        assert!(handle_ok(good), "{good}");
    }
    let long = "a".repeat(33);
    for bad in [
        "", USUAL, "-work", "Work", "wo rk", "wo_rk", "work\n", "é", &long, "../x",
    ] {
        assert!(!handle_ok(bad), "{bad:?}");
    }
}

#[test]
fn au16_r784_each_byte_that_is_not_of_the_alphabet_refuses_a_handle() {
    for byte in 0..=u8::MAX {
        let handle = format!("a{}", char::from(byte));
        let allowed = byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        assert_eq!(handle_ok(&handle), allowed, "byte {byte}");
    }
}

#[test]
fn au16_r784_a_profile_needs_an_absolute_folder_of_its_own() {
    let profiles = two();
    for folder in [
        "relative",
        "/",
        "/home/a/../b",
        "/home/./a",
        "/home//a",
        "/home/a/",
        "",
    ] {
        let added = profiles.added(row(Program::ClaudeCode, "other", folder));
        assert_eq!(added, Err(BadProfile::Folder), "{folder:?}");
    }
    let same_folder = row(Program::ClaudeCode, "other", "/home/a/.claude-work");
    assert_eq!(profiles.added(same_folder), Err(BadProfile::Taken));
    let same_handle = row(Program::ClaudeCode, "work", "/home/a/.claude-3");
    assert_eq!(profiles.added(same_handle), Err(BadProfile::Taken));
    let grok = row(Program::Grok, "work", "/home/a/.grok-work");
    assert_eq!(profiles.added(grok), Err(BadProfile::Program));
    let mut worded = row(Program::Codex, "home", "/home/a/.codex-home");
    worded.description = Some("line\nbreak".to_owned());
    assert_eq!(profiles.added(worded), Err(BadProfile::Description));
}

#[test]
fn au16_r784_a_computer_keeps_at_most_six_profiles_so_eight_accounts() {
    let mut profiles = Profiles::default();
    for number in 0..MAX_PROFILES {
        let folder = format!("/home/a/.claude-{number}");
        profiles = profiles
            .added(row(Program::ClaudeCode, &format!("p{number}"), &folder))
            .expect("room");
    }
    let one_more = row(Program::Codex, "more", "/home/a/.codex-more");
    assert_eq!(profiles.added(one_more), Err(BadProfile::Full));
    assert_eq!(
        profiles.rows().len(),
        MAX_PROFILES + 2,
        "with the two usual folders"
    );
}

#[test]
fn au16_r784_the_default_is_one_profile_of_each_program_and_usual_takes_it_back() {
    let profiles = two();
    let rows = profiles.rows();
    let defaults: Vec<_> = rows.iter().filter(|row| row.default).collect();
    assert_eq!(defaults.len(), 2, "the usual folder of each program");
    assert!(
        defaults
            .iter()
            .all(|row| row.handle == USUAL && row.folder.is_none())
    );

    let work = profiles
        .defaulted(Program::Codex, "work")
        .expect("a known handle");
    let chosen = work.chosen(Program::Codex, None).expect("the default");
    assert_eq!(chosen.map(|row| row.handle.as_str()), Some("work"));
    assert_eq!(
        work.chosen(Program::ClaudeCode, None).expect("its default"),
        None,
        "Claude Code keeps its usual folder"
    );
    assert_eq!(
        work.chosen(Program::Codex, Some(USUAL)).expect("usual"),
        None
    );

    let back = work.defaulted(Program::Codex, USUAL).expect("usual");
    assert_eq!(back.chosen(Program::Codex, None).expect("default"), None);
    assert_eq!(
        profiles.defaulted(Program::Codex, "home"),
        Err(Refusal::UnknownProfile)
    );
}

#[test]
fn au16_r784_an_unknown_handle_refuses_the_start_and_never_falls_back() {
    let profiles = two().defaulted(Program::ClaudeCode, "work").expect("known");
    assert_eq!(
        profiles.chosen(Program::ClaudeCode, Some("home")),
        Err(Refusal::UnknownProfile)
    );
    assert_eq!(
        profiles.chosen(Program::Grok, Some("work")),
        Err(Refusal::UnknownProfile),
        "a program with no profiles"
    );
    assert_eq!(profiles.chosen(Program::Grok, None), Ok(None));
}

#[test]
fn au16_r784_a_thread_is_bound_only_by_the_variable_of_its_program() {
    let profiles = two();
    let login = vec![
        ("HOME".to_owned(), "/home/a".to_owned()),
        (
            "CLAUDE_CONFIG_DIR".to_owned(),
            "/home/a/.claude-login".to_owned(),
        ),
        ("CODEX_HOME".to_owned(), "/home/a/.codex".to_owned()),
    ];
    let claude = profiles
        .chosen(Program::ClaudeCode, Some("work"))
        .expect("known");
    let env = bound(login.clone(), claude);
    let named: Vec<_> = env
        .iter()
        .filter(|(name, _)| name == "CLAUDE_CONFIG_DIR")
        .collect();
    assert_eq!(named.len(), 1, "the value of the login is replaced");
    assert_eq!(named[0].1, "/home/a/.claude-work");
    assert!(env.contains(&("CODEX_HOME".to_owned(), "/home/a/.codex".to_owned())));
    assert!(env.contains(&("HOME".to_owned(), "/home/a".to_owned())));

    let codex = profiles
        .chosen(Program::Codex, Some("work"))
        .expect("known");
    let env = bound(login.clone(), codex);
    assert!(env.contains(&("CODEX_HOME".to_owned(), "/home/a/.codex-work".to_owned())));
    assert!(env.contains(&(
        "CLAUDE_CONFIG_DIR".to_owned(),
        "/home/a/.claude-login".to_owned()
    )));

    assert_eq!(bound(login.clone(), None), login, "the usual folder");
}

#[test]
fn au16_r784_a_record_changed_by_hand_names_no_folder_that_a_call_could_not() {
    let mut second_default = row(Program::ClaudeCode, "home", "/home/a/.claude-home");
    second_default.default = true;
    let mut first_default = row(Program::ClaudeCode, "work", "/home/a/.claude-work");
    first_default.default = true;
    let saved = vec![
        first_default,
        row(Program::ClaudeCode, "work", "/home/a/.claude-again"),
        row(Program::Codex, "Bad Handle", "/home/a/.codex-x"),
        row(Program::Codex, "root", "/"),
        row(Program::Codex, "up", "/home/a/../etc"),
        second_default,
        ProfileRow {
            folder: None,
            ..row(Program::Codex, "none", "/x")
        },
    ];
    let (profiles, left_out) = Profiles::of_record(saved);
    assert_eq!(left_out, 5);
    let handles: Vec<_> = profiles
        .named()
        .iter()
        .map(|row| row.handle.as_str())
        .collect();
    assert_eq!(handles, ["work", "home"]);
    let defaults: Vec<_> = profiles
        .named()
        .iter()
        .filter(|row| row.default)
        .map(|row| row.handle.as_str())
        .collect();
    assert_eq!(defaults, ["work"], "one default of each program");
}

#[test]
fn au16_r784_the_folder_of_a_new_profile_is_made_private_and_a_file_is_refused() {
    use std::os::unix::fs::PermissionsExt as _;
    let scratch = tempfile::tempdir().expect("a folder");
    let folder = scratch.path().join("profiles/work");
    made(&folder).expect("made");
    let mode = std::fs::metadata(&folder)
        .expect("there")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o700);
    std::fs::write(folder.join("kept"), b"x").expect("a file of the person");
    made(&folder).expect("a folder that is there is left as it is");
    assert!(
        folder.join("kept").exists(),
        "nothing in it is moved or deleted"
    );

    let file = scratch.path().join("a-file");
    std::fs::write(&file, b"x").expect("a file");
    assert!(made(&file).is_err());
}
