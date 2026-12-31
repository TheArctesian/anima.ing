mod told;

use super::*;
use crate::linux::{owner::fake::Fake, session::Session};

const PERSON: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
const FOLDER: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c12";
const REQUEST: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c13";
/// With spaces, as the filter of `command` for error output knows only unbroken tokens.
const PASSWORD: &str = "planted pass word $HOME";

async fn ask(fake: &Fake, operation: &str, args: Value) -> Result<Value> {
    dispatch(&fake.owner(&INSTALLED), operation, args).await
}

fn done() -> Fake {
    Fake::done(&json!({"id":PERSON,"state":"on"}))
}

fn folders() -> Value {
    json!([{"id":FOLDER,"right":"write"}])
}

fn new_person() -> Value {
    json!({"name":"Zoë","password":PASSWORD,"folders":folders(),"requestId":REQUEST})
}

#[tokio::test]
async fn each_change_is_one_request_on_the_input() {
    let home = json!({"interface":"enp1s0","router":"aa:bb:cc:dd:ee:ff"});
    let rows = [
        (
            "sharing-person-add",
            new_person(),
            json!({"action":"add-person","name":"Zoë","password":PASSWORD,"folders":folders(),"requestId":REQUEST}),
        ),
        (
            "sharing-password-set",
            json!({"person":PERSON,"password":PASSWORD}),
            json!({"action":"set-password","id":PERSON,"password":PASSWORD}),
        ),
        (
            "sharing-folders-set",
            json!({"person":PERSON,"folders":[]}),
            json!({"action":"set-folders","id":PERSON,"folders":[]}),
        ),
        (
            "sharing-person-remove",
            json!({"person":PERSON,"confirm":"Zoë","confirmed":true}),
            json!({"action":"remove-person","id":PERSON,"confirm":"Zoë"}),
        ),
        (
            "sharing-network-set",
            json!({"network":home,"requestId":REQUEST}),
            json!({"action":"set-network","network":home,"requestId":REQUEST}),
        ),
        (
            "sharing-network-clear",
            json!({"confirmed":true}),
            json!({"action":"set-network","network":null}),
        ),
    ];
    for (operation, args, sent) in rows {
        let fake = done();
        let answer = ask(&fake, operation, args).await.expect(operation);
        assert_eq!(answer["id"], PERSON, "{operation}");
        assert_eq!(answer["state"], "on", "{operation}");
        assert_eq!(fake.calls(), [("request".to_owned(), sent)], "{operation}");
    }
}

#[tokio::test]
async fn the_list_passes_with_the_words_of_its_state() {
    let data = json!({"state":"away","network":null,"networks":[],"people":[],"folders":[]});
    let fake = Fake::done(&data);
    let answer = ask(&fake, "sharing-list", json!({})).await.expect("list");
    let mut expected = data;
    expected["words"] = json!(words::state("away"));
    assert_eq!(answer, expected);
    let sent = ("request".to_owned(), json!({"action":"list"}));
    assert_eq!(fake.calls(), [sent]);
    for member in ["networks", "people", "folders"] {
        let mut odd = answer.clone();
        odd[member] = json!({});
        let odd = ask(&Fake::done(&odd), "sharing-list", json!({})).await;
        assert!(odd.is_err(), "{member}");
    }
}

#[tokio::test]
async fn a_suggested_password_is_the_only_one_in_an_answer() {
    let suggested = json!({"password":"k7mw-9hqx-t3ra-vd5n"});
    let fake = Fake::done(&suggested);
    let answer = ask(&fake, "sharing-suggest-password", json!({})).await;
    assert_eq!(answer.expect("password"), suggested);
    for odd in [json!({"password":7}), json!({})] {
        let odd = ask(&Fake::done(&odd), "sharing-suggest-password", json!({})).await;
        assert!(odd.is_err());
    }
}

async fn all_refused(requests: Vec<(&str, Value)>) {
    let fake = done();
    for (operation, args) in requests {
        let asked = ask(&fake, operation, args).await;
        let text = asked.expect_err(operation).to_string();
        let own = ["Invalid sharing request.", "Unsupported sharing operation."];
        assert!(own.contains(&&*text), "{operation}: {text}");
    }
    assert_eq!(fake.calls(), []);
}

#[tokio::test]
async fn a_request_that_is_not_exact_reaches_no_program() {
    let long = "a".repeat(5_000);
    let person = |member: &str, value: Value| {
        let mut args = new_person();
        args[member] = value;
        args
    };
    let refused = vec![
        ("sharing-list", json!({"x":1})),
        ("sharing-suggest-password", json!({"length":4})),
        ("sharing-person-add", person("name", json!(long))),
        ("sharing-person-add", person("name", json!(""))),
        ("sharing-person-add", person("name", json!("a\0b"))),
        ("sharing-person-add", person("password", json!(long))),
        ("sharing-person-add", person("password", json!("a\nb"))),
        ("sharing-person-add", person("password", Value::Null)),
        ("sharing-person-add", person("folders", json!([FOLDER]))),
        (
            "sharing-person-add",
            person("folders", json!([{"id":FOLDER,"right":"own"}])),
        ),
        ("sharing-person-add", person("requestId", json!("1"))),
        ("sharing-person-add", person("admin", json!(true))),
        ("sharing-password-set", json!({"person":PERSON})),
        (
            "sharing-password-set",
            json!({"person":"../x","password":PASSWORD}),
        ),
        ("sharing-folders-set", json!({"person":PERSON})),
        (
            "sharing-person-remove",
            json!({"person":PERSON,"confirm":"Zoë"}),
        ),
        (
            "sharing-person-remove",
            json!({"person":PERSON,"confirmed":true}),
        ),
        ("sharing-network-clear", json!({})),
        ("sharing-network-clear", json!({"confirmed":false})),
        ("sharing-restore-people", json!({})),
        ("sharing-follow", json!({})),
    ];
    all_refused(refused).await;
}

/// A network that is left out must never end all sharing.
#[tokio::test]
async fn a_network_is_whole_or_the_request_reaches_no_program() {
    all_refused(vec![
        ("sharing-network-set", json!({})),
        ("sharing-network-set", json!({"network":null})),
        (
            "sharing-network-set",
            json!({"network":{"interface":"enp1s0"}}),
        ),
        (
            "sharing-network-set",
            json!({"network":{"interface":"enp1s0","router":null}}),
        ),
        (
            "sharing-network-set",
            json!({"network":{"interface":"a b","router":"aa"}}),
        ),
    ])
    .await;
}

/// A program that quotes the password in all that it writes must not carry it further.
#[tokio::test]
async fn the_password_is_only_in_the_input_and_never_in_an_argument_an_error_or_an_answer() {
    let refusal = json!({"version":1,"ok":false,"error":{"code":PASSWORD,"message":PASSWORD}});
    let answer =
        json!({"version":1,"ok":true,"data":{"id":PASSWORD,"state":PASSWORD,"password":PASSWORD}});
    let quote = "printf '%s' \"$input\" >&2; ";
    for ending in [
        format!("echo '{refusal}'; exit 1"),
        format!("echo '{answer}'"),
        "printf '%s' \"$input\"; exit 1".to_owned(),
        format!("echo '{{\"version\":\"{PASSWORD}\"}}'"),
        "exit 1".to_owned(),
    ] {
        for (operation, args) in [
            ("sharing-person-add", new_person()),
            (
                "sharing-password-set",
                json!({"person":PERSON,"password":PASSWORD}),
            ),
        ] {
            let fake = Fake::new(&format!("{quote}{ending}"));
            let told = ask(&fake, operation, args).await;
            assert!(!format!("{told:?}").contains("planted"), "{operation}");
            let calls = fake.calls();
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].0, "request");
            assert_eq!(calls[0].1["password"], PASSWORD);
        }
    }
}

#[tokio::test]
async fn a_refused_request_does_not_quote_the_password() {
    let session = Session::new();
    for args in [
        json!({"name":PASSWORD,"password":[PASSWORD],"folders":[]}),
        json!({"name":"Zoë","password":PASSWORD,"folders":PASSWORD}),
        json!({"name":"Zoë","password":PASSWORD,"folders":[],PASSWORD:1}),
    ] {
        let error = session.dispatch("sharing-person-add", args).await;
        let error = error.expect_err("refused");
        assert_eq!(error.to_string(), "Invalid sharing request.");
        assert!(!format!("{error:?}").contains(PASSWORD));
    }
}

#[tokio::test(start_paused = true)]
async fn a_program_that_hangs_ends_at_its_limit() {
    let fake = Fake::new("exec sleep 5");
    let late = "This takes longer than expected and may still finish. Look at the list before you try again.";
    let busy =
        "Sharing does not answer yet. It may still be busy with a change. Try again in a moment.";
    for (operation, args, seconds, told) in [
        ("sharing-list", json!({}), 30, busy),
        ("sharing-person-add", new_person(), 90, late),
        ("sharing-network-clear", json!({"confirmed":true}), 90, late),
    ] {
        // The clock of the test jumps to the end of the limit while the program still sleeps.
        let start = tokio::time::Instant::now();
        let error = ask(&fake, operation, args).await.expect_err(operation);
        assert_eq!(error.to_string(), told, "{operation}");
        assert_eq!(start.elapsed().as_secs(), seconds, "{operation}");
    }
}
