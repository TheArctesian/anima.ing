//! A sign-in of the hub itself (K12 Section 8.4, IT-3) with a script that plays the program of the
//! vendor: each end of a sign-in, the page that is checked before it leaves the runner, and the
//! home that is gone in each case.

use std::{os::unix::fs::PermissionsExt as _, path::Path, time::Duration};

use anima_runner::install::Recipe;
use anima_runner_channel::message::{
    InstallOutcome, Program,
    from_runner::FromRunner,
    login::{LoginDone, LoginState, LoginStep},
};
use serde_json::json;
use sha2::{Digest as _, Sha256};

use crate::given::{self, RESTRICTED};

const LOGIN: &str = "0193d1d8-0000-7000-8000-000000000009";
const LONG: Duration = Duration::from_secs(60);
const CLAUDE_PAGE: &str = "https://claude.com/cai/oauth/authorize?code=true&client_id=9d1c250a-e61b-44d9-88ed-5944d1962f5e&response_type=code&redirect_uri=https%3A%2F%2Fplatform.claude.com%2Foauth%2Fcode%2Fcallback&code_challenge=abc&code_challenge_method=S256&state=xyz";

/// A Codex that shows its page and its one-time code, then runs `end`.
fn codex(end: &str) -> String {
    format!(
        "#!/bin/sh\n[ \"$*\" = 'login --device-auth' ] || exit 9\necho '1. Open this link'\necho '   https://auth.openai.com/codex/device'\necho '2. Enter this one-time code'\necho '   AB12-CD34E'\n{end}\n"
    )
}

/// A Claude Code that shows `page` and takes the code `good-code#s`.
fn claude(page: &str) -> String {
    format!(
        "#!/bin/sh\n[ \"$*\" = 'auth login --claudeai' ] || exit 9\necho 'Visit: {page}'\nread -r code\n[ \"$code\" = 'good-code#s' ] || exit 1\numask 077\necho '{{\"claude\":1}}' > \"$HOME/.claude/.credentials.json\"\n"
    )
}

const WRITES: &str = "umask 077\necho '{\"codex\":1}' > \"$HOME/.codex/auth.json\"";

fn recipe(program: Program, script: &str) -> Recipe {
    Recipe {
        program,
        source: "https://127.0.0.1:1/install.sh",
        sha256: [0; 32],
        version: "1.0.0",
        arguments: &[],
        binary: "program",
        binary_sha256: Sha256::digest(script.as_bytes()).into(),
        environment: &[],
    }
}

fn place(programs: &Path, program: Program, script: &str) -> &'static [Recipe] {
    let folder = programs.join(program.as_str()).join("1.0.0");
    std::fs::create_dir_all(&folder).expect("a folder");
    let binary = folder.join("program");
    std::fs::write(&binary, script).expect("the program");
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).expect("a mode");
    Vec::leak(vec![recipe(program, script)])
}

/// A runner that has `script` as `program` and got the `login` of it.
async fn asked(program: Program, script: &str, limit: Duration) -> given::Runner {
    given::clear_inheritable();
    let mut runner = given::serving(given::vendor(&[]), RESTRICTED, |programs| {
        (place(programs, program, script), limit)
    });
    runner.next().await;
    login(&mut runner, program).await;
    runner
}

async fn login(runner: &mut given::Runner, program: Program) {
    let login = json!({"type": "login", "login": LOGIN, "program": program.as_str(), "account": given::ACCOUNT});
    runner.send(&login).await;
}

async fn step(runner: &mut given::Runner) -> LoginStep {
    match runner.next_frame().await {
        FromRunner::LoginStep(step) => step,
        other => panic!("a step, not {other:?}"),
    }
}

async fn done(runner: &mut given::Runner) -> LoginDone {
    match runner.next_frame().await {
        FromRunner::LoginDone(done) => done,
        FromRunner::LoginStep(step) => panic!("done, not {:?}", step.state),
        other => panic!("done, not {other:?}"),
    }
}

/// The home is deleted before the runner says how the sign-in ended.
fn no_home_left(runner: &given::Runner) {
    let left = std::fs::read_dir(runner.runs()).expect("runs").count();
    assert_eq!(left, 0, "no home");
}

#[tokio::test]
async fn it_3_codex_shows_its_code_and_its_login_file_goes_to_the_hub() {
    let script = codex(&format!("sleep 0.2\n{WRITES}"));
    let mut runner = asked(Program::Codex, &script, LONG).await;
    let challenge = step(&mut runner).await.challenge.expect("a challenge");
    assert_eq!(challenge.url, "https://auth.openai.com/codex/device");
    let code = challenge.code.expect("a one-time code");
    assert_eq!(code.0.expose(), "AB12-CD34E");
    let done = done(&mut runner).await;
    assert_eq!(done.sign_in.expose(), b"{\"codex\":1}\n");
    no_home_left(&runner);
}

#[tokio::test]
async fn it_3_claude_code_takes_the_code_of_the_person() {
    for (code, works) in [("good-code#s", true), ("wrong", false)] {
        let mut runner = asked(Program::ClaudeCode, &claude(CLAUDE_PAGE), LONG).await;
        let challenge = step(&mut runner).await.challenge.expect("a challenge");
        assert_eq!(challenge.url, CLAUDE_PAGE);
        assert!(challenge.code.is_none());
        let reply = json!({"type": "loginReply", "login": LOGIN, "code": code});
        runner.send(&reply).await;
        assert_eq!(step(&mut runner).await.state, LoginState::Checking);
        if works {
            assert_eq!(
                done(&mut runner).await.sign_in.expose(),
                b"{\"claude\":1}\n"
            );
        } else {
            assert_eq!(step(&mut runner).await.state, LoginState::Failed);
        }
        no_home_left(&runner);
    }
}

#[tokio::test]
async fn it_3_a_page_that_is_not_of_the_vendor_never_leaves_the_runner() {
    let page = CLAUDE_PAGE.replace("claude.com/cai", "claude.com.evil.example/cai");
    let script = claude(&page).replace("read -r code", "exit 0");
    let mut runner = asked(Program::ClaudeCode, &script, LONG).await;
    let ended = step(&mut runner).await;
    assert_eq!(ended.state, LoginState::Failed);
    assert!(ended.challenge.is_none());
    no_home_left(&runner);
}

#[tokio::test]
async fn it_3_a_cancel_and_the_end_of_the_time_end_the_program() {
    let script = codex("exec sleep 30");
    let mut runner = asked(Program::Codex, &script, LONG).await;
    step(&mut runner).await;
    runner
        .send(&json!({"type": "loginCancel", "login": LOGIN}))
        .await;
    assert_eq!(step(&mut runner).await.state, LoginState::Cancelled);
    no_home_left(&runner);

    let mut runner = asked(Program::Codex, &script, Duration::from_secs(2)).await;
    step(&mut runner).await;
    assert_eq!(step(&mut runner).await.state, LoginState::Expired);
    no_home_left(&runner);
}

#[tokio::test]
async fn it_3_a_lost_channel_ends_the_sign_in() {
    let script = codex("exec sleep 30");
    let mut runner = asked(Program::Codex, &script, LONG).await;
    step(&mut runner).await;
    let (other, _) = tokio::io::duplex(16);
    drop(std::mem::replace(&mut runner.hub, other));
    for _ in 0..200 {
        if std::fs::read_dir(runner.runs()).expect("runs").count() == 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the home outlived the channel");
}

#[tokio::test]
async fn it_3_a_success_without_a_page_or_a_private_login_file_fails() {
    let silent = format!("#!/bin/sh\n{WRITES}\n");
    let open = codex(&format!(
        "sleep 0.2\n{WRITES}\nchmod 644 \"$HOME/.codex/auth.json\""
    ));
    let mut runner = asked(Program::Codex, &silent, LONG).await;
    assert_eq!(step(&mut runner).await.state, LoginState::Failed);
    let mut runner = asked(Program::Codex, &open, LONG).await;
    assert_eq!(step(&mut runner).await.state, LoginState::Challenge);
    assert_eq!(step(&mut runner).await.state, LoginState::Failed);
    no_home_left(&runner);
}

#[tokio::test]
async fn it_3_a_missing_program_is_installed_first_and_a_program_with_no_recipe_fails() {
    given::clear_inheritable();
    let mut runner = given::serving(given::vendor(&[]), RESTRICTED, |_| {
        (Vec::leak(vec![recipe(Program::Codex, "")]), LONG)
    });
    runner.next().await;
    login(&mut runner, Program::Codex).await;
    assert_eq!(step(&mut runner).await.state, LoginState::Installing);
    let FromRunner::Installed(installed) = runner.next_frame().await else {
        panic!("the frame of the install");
    };
    assert_eq!(installed.outcome, InstallOutcome::Failed);
    assert_eq!(step(&mut runner).await.state, LoginState::Failed);

    login(&mut runner, Program::ClaudeCode).await;
    assert_eq!(step(&mut runner).await.state, LoginState::Failed);
}
