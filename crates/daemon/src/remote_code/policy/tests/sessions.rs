//! The guards of a start that continues a session or that no person asked for (TH209, K10
//! Section 6.5, R-770): the session must be in the list of this computer, in the folder
//! of the start, and an unattended start needs the switch "takes work".

use std::fs;

use super::*;
use crate::remote_code::wire::SessionId;

const CLAUDE: &str = "4f1d2c3b-0000-4000-8000-00000000c1a0";
const CODEX: &str = "019a7c2e-0000-7000-8000-00000000c0de";
const PROJECT: Uuid = Uuid::from_u128(70);

struct Machine {
    _temp: tempfile::TempDir,
    user: PathBuf,
    home: Home,
    app: PathBuf,
    other: PathBuf,
}

/// A computer where threads may start in `projects/`, with one session of each program in
/// `projects/app` and a Claude Code session in `projects/other`.
fn machine() -> Machine {
    let temp = tempfile::tempdir().unwrap();
    let user = temp.path().canonicalize().unwrap();
    let home = Home::at(user.join("daemon"));
    home.ensure().unwrap();
    let projects = user.join("projects");
    let app = repository(&projects, "app");
    let other = repository(&projects, "other");
    enable_starts(&home, &projects);
    private_file::write(
        home.dir(),
        "thread-sync.json",
        br#"{"shareTranscripts":true}"#,
    )
    .unwrap();
    claude_session(&user, CLAUDE, &app);
    claude_session(&user, "not-a-uuid", &app);
    claude_session(&user, "5e2d3c4b-0000-4000-8000-0000000000aa", &other);
    let day = user.join(".codex/sessions/2026/12/08");
    fs::create_dir_all(&day).unwrap();
    let meta = json!({
        "timestamp": "2026-12-08T10:00:00Z", "type": "session_meta",
        "payload": { "id": CODEX, "cwd": app },
    });
    fs::write(
        day.join(format!("rollout-2026-12-08T10-00-00-{CODEX}.jsonl")),
        format!("{meta}\n"),
    )
    .unwrap();
    Machine {
        _temp: temp,
        user,
        home,
        app,
        other,
    }
}

fn claude_session(user: &Path, id: &str, folder: &Path) {
    let project = user.join(".claude/projects/-projects");
    fs::create_dir_all(&project).unwrap();
    let line = json!({
        "type": "user", "timestamp": "2026-12-08T09:00:00Z", "cwd": folder,
        "message": { "content": "An earlier prompt" },
    });
    fs::write(project.join(format!("{id}.jsonl")), format!("{line}\n")).unwrap();
}

fn launch(program: Program, folder: &Path, session: Option<&str>) -> LaunchParameters {
    serde_json::from_value(json!({
        "launch": Uuid::from_u128(71), "account": Uuid::from_u128(72), "program": program,
        "folder": folder, "access": "full_access", "session": session,
    }))
    .unwrap()
}

impl Machine {
    fn check(&self, launch: &LaunchParameters) -> Result<Mode, Refusal> {
        let policy = Policy::read(&self.home, self.user.clone());
        let targets = policy.targets(
            [&self.app, &self.other]
                .into_iter()
                .flat_map(|folder| {
                    [Program::ClaudeCode, Program::Codex].map(|program| Target {
                        project: PROJECT,
                        folder: folder.clone(),
                        program,
                    })
                })
                .collect::<Vec<_>>(),
        );
        policy.check_launch(PROJECT, launch, &targets)
    }
}

#[test]
fn th209_a_listed_session_of_each_program_continues_in_its_own_folder() {
    let machine = machine();
    for (program, session) in [(Program::ClaudeCode, CLAUDE), (Program::Codex, CODEX)] {
        assert_eq!(
            machine.check(&launch(program, &machine.app, Some(session))),
            Ok(Mode::Ask),
            "{session}"
        );
    }
}

#[test]
fn wks_015_a_lead_does_not_resume_a_session_of_codex() {
    let machine = machine();
    for (program, session, expected) in [
        (Program::Codex, None, Ok(Mode::Ask)),
        (
            Program::Codex,
            Some(CODEX),
            Err(Refusal::ProgramNotPermitted),
        ),
        (Program::ClaudeCode, Some(CLAUDE), Ok(Mode::Ask)),
    ] {
        let mut lead = launch(program, &machine.app, session);
        lead.tools = Some(crate::remote_code::wire::ThreadTools::Workstream);
        assert_eq!(machine.check(&lead), expected, "{program:?} {session:?}");
    }
}

#[test]
fn th209_a_session_that_the_list_does_not_hold_here_is_session_unknown() {
    let machine = machine();
    let unknown = [
        // Not on this computer.
        (
            Program::ClaudeCode,
            &machine.app,
            "6f1d2c3b-0000-4000-8000-00000000c1a0",
        ),
        // On this computer, in a different folder.
        (Program::ClaudeCode, &machine.other, CLAUDE),
        // A session of the other program.
        (Program::Codex, &machine.app, CLAUDE),
        (Program::ClaudeCode, &machine.app, CODEX),
        // Claude Code resumes a UUID only.
        (Program::ClaudeCode, &machine.app, "not-a-uuid"),
        // Shaped as a flag, and in no list.
        (Program::Codex, &machine.app, "--settings"),
    ];
    for (program, folder, session) in unknown {
        assert_eq!(
            machine.check(&launch(program, folder, Some(session))),
            Err(Refusal::SessionUnknown),
            "{session}"
        );
    }
}

#[test]
fn th209_a_session_is_unknown_while_the_sharing_of_transcripts_is_off() {
    let machine = machine();
    private_file::write(
        machine.home.dir(),
        "thread-sync.json",
        br#"{"shareTranscripts":false}"#,
    )
    .unwrap();
    // The start fails closed before the session list is read.
    assert!(
        machine
            .check(&launch(Program::ClaudeCode, &machine.app, Some(CLAUDE)))
            .is_err()
    );
}

#[test]
fn th209_an_excluded_session_is_never_continued() {
    let machine = machine();
    private_file::write(
        machine.home.dir(),
        crate::config::agent_usage::SETTINGS_FILE,
        br#"{"excludedRepositories":["github.com/fixture/app"]}"#,
    )
    .unwrap();
    assert!(
        machine
            .check(&launch(Program::ClaudeCode, &machine.app, Some(CLAUDE)))
            .is_err()
    );
}

#[test]
fn th209_an_unattended_start_needs_the_switch_takes_work() {
    let machine = machine();
    let mut unattended = launch(Program::ClaudeCode, &machine.app, None);
    unattended.unattended = true;
    let person = launch(Program::ClaudeCode, &machine.app, None);
    assert_eq!(machine.check(&unattended), Ok(Mode::Ask), "on by default");
    crate::work_switch::set(machine.home.dir(), false).unwrap();
    assert_eq!(machine.check(&unattended), Err(Refusal::SwitchOff));
    assert_eq!(
        machine.check(&person),
        Ok(Mode::Ask),
        "a person needs no switch"
    );
    // A switch file that does not read as the private file of this user counts as off.
    let switch = machine.home.dir().join(crate::work_switch::FILE);
    fs::write(&switch, "on\n").unwrap();
    fs::set_permissions(
        &switch,
        <fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o644),
    )
    .unwrap();
    assert_eq!(machine.check(&unattended), Err(Refusal::SwitchOff));
    // "Threads may start here" off refuses first, whatever the switch says.
    private_file::write(machine.home.dir(), SETTINGS, b"{}").unwrap();
    assert_eq!(machine.check(&unattended), Err(Refusal::ThreadsOff));
}

#[test]
fn th209_each_refusal_word_names_no_session_or_folder() {
    for refusal in [Refusal::SwitchOff, Refusal::SessionUnknown] {
        let word = refusal.word();
        assert!(word.starts_with("hub start refused: "), "{word}");
        assert!(!word.contains('/') && !word.contains(CLAUDE), "{word}");
    }
}

#[test]
fn th209_the_members_session_and_unattended_read_and_a_broken_session_refuses_the_item() {
    let item = |extra: serde_json::Value| {
        let mut parameters = json!({
            "launch": Uuid::from_u128(71), "account": Uuid::from_u128(72),
            "program": "claude_code", "folder": "/w", "access": "ask",
        });
        parameters
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value::<LaunchParameters>(parameters)
    };
    let read = item(json!({ "session": CLAUDE, "unattended": true })).unwrap();
    assert_eq!(read.session.as_ref().map(SessionId::as_str), Some(CLAUDE));
    assert!(read.unattended);
    let plain = item(json!({})).unwrap();
    assert!(plain.session.is_none() && !plain.unattended);
    // The journal keeps the item as it came: no member that the hub did not send.
    let saved = serde_json::to_value(&plain).unwrap();
    assert!(saved.get("session").is_none() && saved.get("unattended").is_none());
    for broken in ["", "../etc", "a b", "a/b", &"x".repeat(65)] {
        assert!(item(json!({ "session": broken })).is_err(), "{broken:?}");
    }
    assert!(
        item(json!({ "continues": CLAUDE })).is_err(),
        "an unknown member"
    );
}

#[test]
fn th209_claude_code_resumes_its_session_by_id_and_codex_starts_its_server() {
    let runner = Uuid::from_u128(9);
    let path = PathBuf::from("/usr/bin/claude");
    let args = |launch: &LaunchParameters| {
        agent_threads::drive::Launch {
            program: launch.program,
            path: path.clone(),
            mode: Mode::Ask,
            model: None,
            effort: None,
            session: launch.session_start(runner).expect("a start"),
            mcp_config: None,
        }
        .invocation()
        .unwrap()
        .args
    };
    let resumed = args(&launch(Program::ClaudeCode, Path::new("/w"), Some(CLAUDE)));
    let at = resumed.iter().position(|arg| arg == "--resume").unwrap();
    assert_eq!(resumed[at + 1], CLAUDE);
    assert!(!resumed.iter().any(|arg| arg == "--session-id"));
    let new = args(&launch(Program::ClaudeCode, Path::new("/w"), None));
    let at = new.iter().position(|arg| arg == "--session-id").unwrap();
    assert_eq!(new[at + 1], runner.to_string());
    let codex = launch(Program::Codex, Path::new("/w"), Some(CODEX));
    assert_eq!(
        args(&codex),
        ["app-server"],
        "the thread is named on the pipe"
    );
    let flag = launch(Program::ClaudeCode, Path::new("/w"), Some("--settings"));
    assert!(flag.session_start(runner).is_none(), "never a flag");
}

#[test]
fn ch23_local_resume_requires_the_same_route_and_a_person() {
    use crate::threads::{link, runner::record};
    let machine = machine();
    let dir = link::folder(machine.home.dir());
    fs::create_dir_all(&dir).unwrap();
    let mut value = serde_json::to_value(record::Record::default()).unwrap();
    let model = "@ollama/demo:7b";
    let mut start = launch(Program::Codex, &machine.app, Some(CODEX));
    start.access = Mode::Ask;
    start.local_model = Some(model.into());
    assert_eq!(machine.check(&start), Err(Refusal::SessionUnknown));

    value["routes"][format!("codex/{CODEX}")] = json!(["2026-12-08T10:00:00Z", model]);
    let file = dir.join(record::FILE);
    fs::write(&file, serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(machine.check(&start), Ok(Mode::Ask));
    start.unattended = true;
    assert_eq!(machine.check(&start), Err(Refusal::ProgramNotPermitted));
    start.unattended = false;
    start.local_model = Some("@lmstudio/demo:7b".into());
    assert_eq!(machine.check(&start), Err(Refusal::SessionUnknown));
    start.local_model = None;
    assert_eq!(machine.check(&start), Err(Refusal::SessionUnknown));
    fs::write(file, b"unreadable").unwrap();
    assert_eq!(machine.check(&start), Err(Refusal::SessionUnknown));
}

#[test]
fn local_bot_needs_takes_work_and_cannot_resume_an_existing_session() {
    let machine = machine();
    let mut start = launch(Program::Codex, &machine.app, None);
    start.access = Mode::Ask;
    start.local_model = Some("@ollama/demo".to_owned());
    start.unattended = true;
    assert!(start.valid_route());
    assert_eq!(machine.check(&start), Ok(Mode::Ask));
    crate::work_switch::set(machine.home.dir(), false).unwrap();
    assert_eq!(machine.check(&start), Err(Refusal::SwitchOff));
    start.session = launch(Program::Codex, &machine.app, Some(CODEX)).session;
    assert!(!start.valid_route());
}
