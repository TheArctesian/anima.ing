use super::*;
use crate::linux::{owner::fake::Fake, session::Session};
use std::fs;

const DRIVE: &str = "0123456789abcdef";
const SERIAL: &str = "WD-WX12 a9F3";

fn token() -> String {
    "ab".repeat(32)
}

fn erase_args(last_four: &str) -> Value {
    json!({"kind":"protect","plan":token(),"drive":{"model":"Disk $HOME","serial":SERIAL},
        "lastFour":last_four,"confirmed":true})
}

async fn ask(fake: &Fake, operation: &str, args: Value) -> Result<Value> {
    let programs = Programs {
        storage: fake.program(),
        systemctl: fake.program(),
        started: "/nonexistent/state",
    };
    dispatch(&programs, operation, &args).await
}

/// Answers with its own words as the only text.
fn echo() -> Fake {
    Fake::new(r#"printf '{"schema":1,"words":"%s"}' "$*""#)
}

fn refusing(exit: i32, reply: &Value) -> Fake {
    Fake::new(&format!("printf '%s' '{reply}'; exit {exit}"))
}

fn code_of(result: Result<Value>) -> (String, String) {
    match result {
        Err(Error::Coded { code, message }) => (code, message),
        other => panic!("not a coded refusal: {other:?}"),
    }
}

#[tokio::test]
async fn each_question_has_its_words_for_the_program() {
    let rows = [
        (
            "drive-plan",
            json!({"kind":"protect","drive":DRIVE}),
            "protect plan --drive 0123456789abcdef",
        ),
        (
            "drive-plan",
            json!({"kind":"replace","drive":DRIVE}),
            "replace plan --drive 0123456789abcdef",
        ),
        ("drive-job", json!({}), "operation status"),
        ("drive-resume", json!({}), "operation resume"),
        ("drive-erase", erase_args("a9F3"), "protect apply"),
    ];
    for (operation, args, words) in rows {
        let answer = ask(&echo(), operation, args).await.expect(operation);
        assert_eq!(answer["words"], words, "{operation}");
    }
}

#[tokio::test]
async fn the_whole_model_and_serial_of_the_plan_go_to_the_input() {
    let fake = echo();
    ask(&fake, "drive-erase", erase_args(" A9f3 "))
        .await
        .expect("erase");
    let expected = json!({"plan":token(),"confirmed":[{"model":"Disk $HOME","serial":SERIAL}]});
    assert_eq!(fake.calls(), [("protect apply".to_owned(), expected)]);
}

#[tokio::test]
async fn four_wrong_characters_never_reach_the_program() {
    for typed in ["a9F4", "9F3", "2 a9F3", SERIAL, "WD-W"] {
        let fake = echo();
        let (code, _) = code_of(ask(&fake, "drive-erase", erase_args(typed)).await);
        assert_eq!(code, "last-four", "{typed}");
        assert!(fake.calls().is_empty(), "{typed}");
    }
}

#[tokio::test]
async fn a_short_serial_is_typed_whole_and_an_empty_one_is_never_right() {
    for (serial, typed, right) in [("7K", "7k", true), ("7K", "K", false), ("  ", " ", false)] {
        let fake = echo();
        let mut args = erase_args(typed);
        args["drive"]["serial"] = json!(serial);
        let answer = ask(&fake, "drive-erase", args).await;
        assert_eq!(answer.is_ok(), right, "{serial:?} {typed:?}");
        assert_eq!(fake.calls().len(), usize::from(right));
    }
}

#[tokio::test]
async fn a_wrong_request_never_reaches_the_program() {
    let mut rows = vec![
        ("drive-job", json!({"more":1})),
        ("drive-look", json!({"more":1})),
        ("drive-resume", json!({"more":1})),
        ("drive-plan", json!({"kind":"wipe","drive":DRIVE})),
        ("drive-plan", json!({"kind":"protect","drive":"--help"})),
        ("drive-plan", json!({"kind":"protect","drive":"/dev/sda"})),
    ];
    for (member, value) in [
        ("plan", json!("ab")),
        ("confirmed", json!(false)),
        ("drive", json!({"serial":SERIAL,"path":"/dev/sda"})),
        ("more", json!(1)),
    ] {
        let mut args = erase_args("a9F3");
        args[member] = value;
        rows.push(("drive-erase", args));
    }
    for (operation, args) in rows {
        let fake = echo();
        let error = ask(&fake, operation, args).await.expect_err(operation);
        assert_eq!(error.to_string(), INVALID, "{operation}");
        assert!(fake.calls().is_empty(), "{operation}");
    }
}

#[tokio::test]
async fn an_exit_for_a_refusal_keeps_the_code_and_the_message() {
    for (exit, code) in [(3, "too-small"), (4, "busy"), (5, "plan-expired")] {
        let fake = refusing(exit, &json!({"refused":code,"message":"Words."}));
        for (operation, args) in [
            ("drive-plan", json!({"kind":"protect","drive":DRIVE})),
            ("drive-erase", erase_args("a9F3")),
            ("drive-resume", json!({})),
        ] {
            let told = code_of(ask(&fake, operation, args).await);
            assert_eq!(told, (code.to_owned(), "Words.".to_owned()));
        }
    }
}

#[tokio::test]
async fn a_refusal_without_a_usable_code_gets_the_one_of_its_exit() {
    for (exit, general) in [(3, "refused"), (4, "busy"), (5, "plan-changed")] {
        for reply in [
            json!({}),
            json!({"refused":"Not a <code>"}),
            json!({"refused":"a".repeat(65)}),
        ] {
            let (code, message) =
                code_of(ask(&refusing(exit, &reply), "drive-resume", json!({})).await);
            assert_eq!(code, general);
            assert_ne!(message, "");
        }
    }
}

#[tokio::test]
async fn a_failure_an_odd_answer_and_an_older_system_have_no_code() {
    for fake in [
        Fake::new(r#"printf '{"refused":"too-small"}'; exit 1"#),
        Fake::new("exit 2"),
        Fake::new("printf 'no JSON'"),
        Fake::says(&json!({"schema":2})),
    ] {
        let error = ask(&fake, "drive-job", json!({})).await;
        assert!(!matches!(
            error.expect_err("no answer"),
            Error::Coded { .. }
        ));
    }
    let error = ask(&Fake::absent(), "drive-job", json!({})).await;
    let said = error.expect_err("absent").to_string();
    assert_eq!(
        said,
        "This version of Anima OS cannot keep the files on two drives."
    );
}

#[tokio::test]
async fn the_job_comes_with_how_the_server_started() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("state");
    for (text, word) in [
        ("single S1\n", "single"),
        ("both\n", "both"),
        ("alone S1 missing\n", "alone"),
        ("alone S1 old-copy\n", "alone"),
        ("joining S1 S2\n", "joining"),
        ("stopped no-rule\n", "stopped"),
        ("new words\n", "unknown"),
        ("", "unknown"),
    ] {
        fs::write(&path, text).expect("state");
        let fake = Fake::says(&json!({"schema":1,"operation":null}));
        let programs = Programs {
            storage: fake.program(),
            systemctl: "false",
            started: path.to_str().expect("path"),
        };
        let answer = dispatch(&programs, "drive-job", &json!({}))
            .await
            .expect("job");
        assert_eq!(answer, json!({"schema":1,"operation":null,"start":word}));
    }
}

#[tokio::test]
async fn the_look_starts_the_reading_of_the_timer_and_nothing_else() {
    let fake = Fake::new(r#"[ "$*" = "start anima-drive-health.service" ]"#);
    assert_eq!(
        ask(&fake, "drive-look", json!({})).await.expect("look"),
        json!({})
    );
}

#[tokio::test]
async fn the_session_wants_the_confirmation_before_an_erase() {
    for confirmed in [json!(false), json!("true"), Value::Null] {
        let mut args = erase_args("a9F3");
        args["confirmed"] = confirmed;
        let error = Session::new().dispatch("drive-erase", args).await;
        let error = error.expect_err("not confirmed");
        assert_eq!(error.to_string(), "Confirm erasing this drive first.");
    }
}

#[test]
fn only_a_coded_error_has_a_code_in_the_reply() {
    let reply = crate::linux::refusal("7", &coded("busy", "Wait."));
    assert_eq!(
        reply,
        json!({"id":"7","ok":false,"error":"Wait.","code":"busy"})
    );
    let reply = crate::linux::refusal("7", &Error::Refused("No."));
    assert_eq!(reply, json!({"id":"7","ok":false,"error":"No."}));
}
