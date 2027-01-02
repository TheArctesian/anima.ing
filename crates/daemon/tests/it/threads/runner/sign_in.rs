//! The sign-in of GitHub Copilot and `OpenCode` through the whole runner (THR-358), with made
//! programs: a file of the test stands for the approval of the person at the vendor.

use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use agent_threads::control::{
    Action, ListState, OneTime, Outcome, Refusal, Reply, RunState, SignInPhase, SignInRow,
    SignInWith,
};
use agent_threads::drive::{Mode, Program};
use uuid::Uuid;

use super::{Client, Kit};

mod vendors;
use vendors::{COPILOT, OPENCODE, PAGE, program_ended, written};

fn kit(name: &str, program: &str) -> Kit {
    // The list of models waits for each program, so the other one ends at once.
    let mut kit = Kit::unstarted("#!/bin/sh\nexit 1\n");
    let home = kit
        .path("")
        .to_string_lossy()
        .trim_end_matches('/')
        .to_owned();
    let path = kit.path(&format!("bin/{name}"));
    let text = program
        .replace("HOME/", &format!("{home}/"))
        .replace("PAGE", PAGE);
    std::fs::write(&path, text).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    // The runner takes the environment of the login shell of the person.
    let shell = kit.path("bin/login-shell");
    let login = std::fs::read_to_string(&shell).unwrap();
    let tokens = "export LOGIN_ONLY=yes GH_TOKEN=made GITHUB_TOKEN=made";
    std::fs::write(&shell, login.replace("export LOGIN_ONLY=yes", tokens)).unwrap();
    kit.start();
    kit
}

fn touch(kit: &Kit, name: &str) {
    std::fs::write(kit.path(name), "").unwrap();
}

async fn asks(client: &mut Client, action: Action) -> Outcome {
    let call = client.call(action).await;
    client.done(call).await
}

async fn signs_in(client: &mut Client, program: Program) -> Outcome {
    let start = Action::SignIn {
        program,
        with: SignInWith::GithubCopilot,
        again: false,
        key: None,
    };
    asks(client, start).await
}

/// The sign-in when its phase is one that the test waits for.
async fn phase(client: &mut Client, wanted: impl Fn(&SignInPhase) -> bool) -> SignInPhase {
    let mut last = None;
    for _ in 0..400 {
        if let Outcome::SignIn {
            sign_in: Some(SignInRow { phase, .. }),
        } = asks(client, Action::SignInState).await
        {
            if wanted(&phase) {
                return phase;
            }
            last = Some(phase);
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the sign-in stays at {last:?}");
}

async fn waits(client: &mut Client) -> SignInPhase {
    phase(client, |phase| matches!(phase, SignInPhase::Waiting { .. })).await
}

async fn ends(client: &mut Client) -> SignInPhase {
    phase(client, SignInPhase::ended).await
}

/// Starts a thread of `program` that stops because nobody is signed in.
async fn stopped(kit: &Kit, client: &mut Client, program: Program) -> Uuid {
    let start = Action::Start {
        provider_address: None,
        program,
        folder: kit.path("work"),
        mode: Mode::Ask,
        model: None,
        effort: None,
        speed: None,
        prompt: "the first words".into(),
        program_path: None,
        draft: None,
        attachments: Vec::new(),
        worktree: false,
        base: None,
        profile: None,
    };
    let Outcome::Started { thread, .. } = asks(client, start).await else {
        panic!("started")
    };
    for _ in 0..400 {
        let row = rows(client).await.into_iter().find(|row| row.id == thread);
        if let Some(row) = row.filter(|row| row.state == RunState::Stopped) {
            assert!(row.signed_out, "{row:?}");
            let ended = row.ended.unwrap_or_default();
            let name = program.acp().expect("a program of ACP").name;
            assert_eq!(ended, format!("{name} is not signed in on this computer."));
            return thread;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the thread did not stop");
}

async fn rows(client: &mut Client) -> Vec<agent_threads::control::ThreadRow> {
    match asks(client, Action::List).await {
        Outcome::Threads { threads, .. } => threads,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn th263_a_sign_in_to_copilot_lets_the_stopped_prompt_go_in_one_press() {
    let kit = kit("copilot", COPILOT);
    let mut client = kit.client().await;
    let old = stopped(&kit, &mut client, Program::Copilot).await;

    signs_in(&mut client, Program::Copilot).await;
    let SignInPhase::Waiting { page, code: None } = waits(&mut client).await else {
        panic!("a page with no code")
    };
    assert_eq!(page.shown(), PAGE);
    assert!(
        written(&kit, "login-started")
            .await
            .ends_with("  /usr/bin/true"),
        "the program opens no browser of its own and gets no token of GitHub"
    );
    touch(&kit, "approved");
    assert_eq!(ends(&mut client).await, SignInPhase::SignedIn);

    client.call(Action::SendAgain { thread: old }).await;
    let second = client.call(Action::SendAgain { thread: old }).await;
    // The refusal comes before the start ends.
    let twice = client.done(second).await;
    let again = client.until(|reply| matches!(reply, Reply::Done { .. }));
    let Reply::Done { result: again, .. } = again.await else {
        panic!("an answer")
    };
    let Outcome::Started { thread: new, .. } = again else {
        panic!("{again:?}")
    };
    assert!(
        matches!(twice, Outcome::Refused { .. }),
        "the prompt goes one time: {twice:?}"
    );
    assert!(written(&kit, "prompted").await.contains("the first words"));
    let rows = rows(&mut client).await;
    assert_eq!(rows.iter().map(|row| row.id).collect::<Vec<_>>(), [new]);
    assert_eq!((rows[0].mode, rows[0].signed_out), (Mode::Ask, false));

    assert!(matches!(
        signs_in(&mut client, Program::Copilot).await,
        Outcome::SignIn { sign_in: Some(row) } if row.phase == SignInPhase::AlreadySignedIn
    ));
}

#[tokio::test]
async fn th263_a_cancel_ends_the_program_and_a_refusal_at_the_vendor_has_its_own_state() {
    let kit = kit("copilot", COPILOT);
    let mut client = kit.client().await;
    signs_in(&mut client, Program::Copilot).await;
    waits(&mut client).await;
    asks(&mut client, Action::CancelSignIn).await;
    assert_eq!(ends(&mut client).await, SignInPhase::Cancelled);
    program_ended(&kit).await;

    touch(&kit, "denied");
    signs_in(&mut client, Program::Copilot).await;
    assert_eq!(ends(&mut client).await, SignInPhase::Refused);
    let old = stopped(&kit, &mut client, Program::Copilot).await;
    assert!(rows(&mut client).await.iter().any(|row| row.id == old));
}

#[tokio::test]
async fn th263_a_page_that_is_not_of_github_never_comes_to_the_client() {
    let program = COPILOT.replace(
        "PAGE",
        "https://github.com.example/login/oauth/authorize?a=b",
    );
    let kit = kit("copilot", &program);
    let mut client = kit.client().await;
    signs_in(&mut client, Program::Copilot).await;
    let end = phase(&mut client, |phase| *phase != SignInPhase::Starting).await;
    assert_eq!(
        end,
        SignInPhase::Failed,
        "the page ends the sign-in at once"
    );
    program_ended(&kit).await;
}

#[tokio::test]
async fn th263_opencode_signs_in_through_its_own_server_with_a_code() {
    let kit = kit("opencode", OPENCODE);
    let mut client = kit.client().await;
    let old = stopped(&kit, &mut client, Program::Opencode).await;
    signs_in(&mut client, Program::Opencode).await;
    let SignInPhase::Waiting {
        page,
        code: Some(code),
    } = waits(&mut client).await
    else {
        panic!("a page with a code")
    };
    assert_eq!(page.shown(), "https://github.com/login/device");
    assert_eq!(code.shown(), "WDJB-MJHT");
    assert!(written(&kit, "login-started").await.ends_with(" 64"));
    touch(&kit, "approved");
    assert_eq!(ends(&mut client).await, SignInPhase::SignedIn);
    program_ended(&kit).await;
    let Outcome::Models { programs, .. } = asks(&mut client, Action::Models).await else {
        panic!("models")
    };
    let state = programs
        .iter()
        .find(|state| state.program == Program::Opencode);
    assert_eq!(state.map(|state| state.state), Some(ListState::Listed));
    assert!(matches!(
        asks(&mut client, Action::SendAgain { thread: old }).await,
        Outcome::Started { .. }
    ));
}

#[tokio::test]
async fn th263_a_server_that_does_not_ask_for_its_password_gets_no_key() {
    let open = OPENCODE
        .replace("401 Unauthorized", "200 OK")
        .replace("&& $known)", ")");
    let kit = kit("opencode", &open);
    let mut client = kit.client().await;
    let start = Action::SignIn {
        program: Program::Opencode,
        with: SignInWith::AnthropicKey,
        again: false,
        key: Some(OneTime::from("made-key-of-the-test-0002".to_owned())),
    };
    asks(&mut client, start).await;
    assert_eq!(ends(&mut client).await, SignInPhase::Failed);
    program_ended(&kit).await;
    assert!(!kit.path("kept").exists());
}

#[tokio::test]
async fn th263_opencode_says_a_refusal_and_a_restart_does_not_keep_the_prompt() {
    let mut kit = kit("opencode", OPENCODE);
    let mut client = kit.client().await;
    let old = stopped(&kit, &mut client, Program::Opencode).await;
    touch(&kit, "denied");
    signs_in(&mut client, Program::Opencode).await;
    assert_eq!(ends(&mut client).await, SignInPhase::Refused);

    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let Outcome::Refused {
        why: Refusal::CannotStart { said },
    } = asks(&mut client, Action::SendAgain { thread: old }).await
    else {
        panic!("refused")
    };
    assert!(said.contains("Start a new thread"), "{said}");
}

#[tokio::test]
async fn th263_a_key_goes_to_opencode_one_time_and_stays_nowhere_else() {
    const KEY: &str = "made-key-of-the-test-0001";
    let kit = kit("opencode", OPENCODE);
    let mut client = kit.client().await;
    let keyed = |with, key: Option<&str>| Action::SignIn {
        program: Program::Opencode,
        with,
        again: false,
        key: key.map(|key| OneTime::from(key.to_owned())),
    };
    for wrong in [
        keyed(SignInWith::AnthropicKey, None),
        keyed(SignInWith::AnthropicKey, Some("a key")),
        keyed(SignInWith::GithubCopilot, Some(KEY)),
    ] {
        assert!(matches!(
            asks(&mut client, wrong).await,
            Outcome::Refused {
                why: Refusal::BadValue
            }
        ));
    }

    asks(&mut client, keyed(SignInWith::AnthropicKey, Some(KEY))).await;
    assert_eq!(ends(&mut client).await, SignInPhase::SignedIn);
    program_ended(&kit).await;
    let kept = std::fs::read_to_string(kit.path("kept")).unwrap();
    assert_eq!(kept, format!(r#"{{"key":"{KEY}"}}"#));

    std::fs::remove_file(kit.path("kept")).unwrap();
    let mut folders = vec![kit.path("")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                folders.push(entry.path());
            } else if entry.file_type().unwrap().is_file() {
                let text = std::fs::read(entry.path()).unwrap();
                let held = text.windows(KEY.len()).any(|part| part == KEY.as_bytes());
                assert!(!held, "{}", entry.path().display());
            }
        }
    }
}
