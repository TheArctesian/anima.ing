mod told;

use super::*;
use crate::linux::{owner::fake::Fake, session::Session};
use serde_json::json;

const JOB: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
const FOLDER: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c12";
/// With spaces, as the filter of `command` for error output knows only unbroken tokens.
const PASSWORD: &str = "planted pass word $HOME";

async fn ask(fake: &Fake, operation: &str, args: Value) -> Result<Value> {
    dispatch(&fake.owner(&INSTALLED), operation, args).await
}

fn server() -> Value {
    json!({"kind":"server","address":"192.168.1.20","name":"zoë","password":PASSWORD})
}

fn start(source: &Value, items: &Value) -> Value {
    json!({"requestId":JOB,"source":source,"items":items,"folder":FOLDER})
}

#[tokio::test]
async fn each_operation_is_one_verb_with_its_request_on_the_input() {
    let drive = json!({"kind":"drive","id":"8A1B-22C4"});
    let guest = json!({"kind":"server","address":"nas.local","name":null,"password":null});
    let items = json!([{"path":"Photos","skip":["Photos/old"]},{"path":"Films","skip":[]}]);
    let whole = json!([{"path":"","skip":["Trash"]}]);
    let job = json!({"job":JOB});
    let rows = [
        ("bring-status", "status", json!({})),
        ("bring-sources", "sources", json!({})),
        ("bring-probe", "probe", json!({"address":"[fe80::1%eth0]"})),
        ("bring-browse", "browse", json!({"source":drive,"path":""})),
        (
            "bring-browse",
            "browse",
            json!({"source":guest,"path":"Media","after":"Films"}),
        ),
        ("bring-start", "start", start(&server(), &items)),
        ("bring-start", "start", start(&drive, &whole)),
        ("bring-approve", "approve", job.clone()),
        ("bring-pause", "pause", job.clone()),
        ("bring-resume", "resume", job.clone()),
        ("bring-cancel", "cancel", job.clone()),
        ("bring-dismiss", "dismiss", job),
    ];
    for (operation, verb, args) in rows {
        let data = json!({"jobs":[],"job":JOB,"unreadable":0});
        let fake = Fake::done(&data);
        let answer = ask(&fake, operation, args.clone()).await;
        assert_eq!(answer.expect(operation), data);
        assert_eq!(fake.calls(), [(verb.to_owned(), args)], "{operation}");
    }
}

#[tokio::test]
async fn a_request_that_is_not_exact_reaches_no_program() {
    let long = "a".repeat(5_000);
    let drive = |id: &str| json!({"source":{"kind":"drive","id":id},"path":""});
    let with = |member: &str, value: Value| {
        let mut source = server();
        source[member] = value;
        json!({"source":source,"path":""})
    };
    let refused = [
        ("bring-status", json!({"x":1})),
        ("bring-sources", json!({"x":1})),
        ("bring-probe", json!({"address":""})),
        ("bring-probe", json!({"address":"-oProxy"})),
        ("bring-probe", json!({"address":"nas/share"})),
        ("bring-probe", json!({"address":"a".repeat(254)})),
        ("bring-probe", json!({"address":"nas","password":PASSWORD})),
        ("bring-browse", drive("../sda")),
        ("bring-browse", drive(&long)),
        ("bring-browse", with("kind", json!("cloud"))),
        ("bring-browse", with("id", json!("8A1B"))),
        ("bring-browse", with("name", json!("a\nb"))),
        ("bring-browse", with("name", json!(long))),
        ("bring-browse", with("password", json!("a\nb"))),
        ("bring-browse", with("password", json!(long))),
        ("bring-browse", json!({"source":server(),"path":"a/../b"})),
        (
            "bring-browse",
            json!({"source":server(),"path":"","after":long}),
        ),
        ("bring-start", start(&server(), &json!([]))),
        ("bring-start", start(&server(), &json!([{"path":""}]))),
        (
            "bring-start",
            start(&server(), &json!([{"path":"a"},{"path":""}])),
        ),
        (
            "bring-start",
            start(&server(), &json!([{"path":"a","skip":[""]}])),
        ),
        ("bring-start", start(&server(), &json!([{"path":"a\0b"}]))),
        (
            "bring-start",
            start(&server(), &json!([{"path":"a","skip":[],"to":"/etc"}])),
        ),
        ("bring-approve", json!({"job":"1"})),
        ("bring-cancel", json!({"job":JOB,"force":true})),
        ("bring-everything", json!({})),
    ];
    let fake = Fake::done(&json!({"jobs":[]}));
    for (operation, args) in refused {
        let asked = ask(&fake, operation, args).await;
        let text = asked.expect_err(operation).to_string();
        let own = [
            "Invalid bring-over request.",
            "Unsupported bring-over operation.",
        ];
        assert!(own.contains(&&*text), "{operation}: {text}");
    }
    assert_eq!(fake.calls(), []);
}

/// A program that quotes the password in all that it writes must not carry it further.
#[tokio::test]
async fn the_password_is_only_in_the_input_and_never_in_an_argument_or_an_error() {
    let refusal = json!({"version":1,"ok":false,"error":{"code":PASSWORD,"message":PASSWORD}});
    let quote = "printf '%s' \"$input\" >&2; ";
    let endings = [
        format!("echo '{refusal}'; exit 1"),
        "printf '%s' \"$input\"; exit 1".to_owned(),
        format!("echo '{{\"version\":\"{PASSWORD}\"}}'"),
        "exit 1".to_owned(),
    ];
    let requests = [
        ("bring-browse", json!({"source":server(),"path":""})),
        ("bring-start", start(&server(), &json!([{"path":"a"}]))),
    ];
    for ending in &endings {
        for (operation, args) in &requests {
            let fake = Fake::new(&format!("{quote}{ending}"));
            let error = ask(&fake, operation, args.clone()).await;
            let error = error.expect_err("refused");
            assert!(!format!("{error} {error:?}").contains(PASSWORD));
            let calls = fake.calls();
            assert_eq!(calls.len(), 1);
            assert!(!calls[0].0.contains("planted"), "{operation}");
            assert_eq!(calls[0].1["source"]["password"], PASSWORD);
        }
    }
}

#[tokio::test]
async fn a_refused_request_does_not_quote_the_password() {
    let session = Session::new();
    for source in [
        json!({"kind":PASSWORD}),
        json!({"kind":"server","address":PASSWORD,"password":PASSWORD}),
        json!({"kind":"server","address":"nas","password":[PASSWORD]}),
        json!({"kind":"server","address":"nas","password":PASSWORD, PASSWORD:1}),
    ] {
        let args = json!({"source":source,"path":""});
        let error = session.dispatch("bring-browse", args).await;
        let error = error.expect_err("refused");
        assert_eq!(error.to_string(), "Invalid bring-over request.");
        assert!(!format!("{error:?}").contains(PASSWORD));
    }
}

#[test]
fn all_text_of_a_request_is_cleared() {
    let mut args = start(&server(), &json!([{"path":"a","skip":["b"]}]));
    wipe(&mut args);
    let cleared = json!({"kind":"","address":"","name":"","password":""});
    assert_eq!(args["source"], cleared);
    assert_eq!(args["items"], json!([{"path":"","skip":[""]}]));
}

#[tokio::test]
async fn a_refusal_has_our_words_and_never_those_of_the_program() {
    let general = words::refusal("");
    for code in [
        "not_private",
        "no_answer",
        "sign_in_refused",
        "old_protocol",
        "not_found",
        "name_taken",
        "no_space",
        "source_changed",
        "source_gone",
        "not_closed_well",
        "busy",
        "bad_path",
        "not_ready",
        "too_many",
        "bad_checksum",
        "bad_request",
    ] {
        let error = ask(&Fake::refuses(code), "bring-sources", json!({})).await;
        let text = error.expect_err(code).to_string();
        assert_eq!(text, words::refusal(code));
        assert_ne!(text, general, "{code}");
    }
    let error = ask(&Fake::refuses("new"), "bring-sources", json!({})).await;
    assert_eq!(error.expect_err("new").to_string(), general);
}

#[tokio::test]
async fn too_much_for_one_time_is_told_before_the_program_starts() {
    let picks = |count: usize| json!(vec![json!({"path":"a","skip":[]}); count]);
    let skips = |count: usize| json!([{"path":"a","skip":vec!["a/b"; count]}]);
    let fake = Fake::done(&json!({"job":JOB}));
    for items in [picks(101), skips(1_001)] {
        let error = ask(&fake, "bring-start", start(&server(), &items)).await;
        assert_eq!(
            error.expect_err("many").to_string(),
            words::refusal("too_many")
        );
    }
    assert_eq!(fake.calls(), []);
    for items in [picks(100), skips(1_000)] {
        let answer = ask(&fake, "bring-start", start(&server(), &items)).await;
        answer.expect("allowed");
    }
}

#[tokio::test]
async fn an_older_program_gives_null_for_what_it_does_not_know() {
    let check = |more: Value| {
        let mut check = json!({"files":1,"bytes":2,"left":[],"leftCount":0,"words":{}});
        for (name, value) in more.as_object().into_iter().flatten() {
            check[name] = value.clone();
        }
        check
    };
    let changed = json!({"files":1,"bytes":2,"leftCount":0});
    let new = json!({"id":JOB,"error":null,"skipped":["a/b"],"changed":changed,"cancelling":false,
        "check":check(json!({"warnings":[]}))});
    let old = json!({"id":JOB,"error":null,"check":check(json!({}))});
    let fake = Fake::done(&json!({"jobs":[new, old, {"id":JOB,"error":null,"check":null}]}));
    let answer = ask(&fake, "bring-status", json!({})).await.expect("jobs");
    let filled = json!({"id":JOB,"error":null,"skipped":null,"changed":null,"cancelling":null,
        "check":check(json!({"warnings":null}))});
    let none =
        json!({"id":JOB,"error":null,"skipped":null,"changed":null,"cancelling":null,"check":null});
    assert_eq!(answer["jobs"], json!([new, filled, none]));

    let page = json!({"entries":[],"next":null});
    let args = json!({"source":server(),"path":""});
    let answer = ask(&Fake::done(&page), "bring-browse", args).await;
    assert_eq!(answer.expect("page").get("unreadable"), Some(&Value::Null));
}

#[tokio::test]
async fn each_code_of_a_check_has_our_words() {
    let codes = [
        "link",
        "special",
        "bad_path",
        "name_taken",
        "no_access",
        "other_drive",
        "system",
        "unreadable",
        "changing",
        "not_found",
    ];
    let left: Vec<_> = codes
        .iter()
        .chain(&["later"])
        .map(|code| json!({"path":"a","code":code}))
        .collect();
    let check = json!({"left":left,"warnings":[{"code":"not_closed_well"},{"code":"part_not_found","path":"a"}]});
    let fake = Fake::done(&json!({"jobs":[{"id":JOB,"check":check}]}));
    let answer = ask(&fake, "bring-status", json!({})).await.expect("jobs");
    let told = &answer["jobs"][0]["check"];
    assert_eq!(told["left"], check["left"]);
    let general = &told["words"]["later"];
    assert!(general.is_string());
    for code in codes.iter().chain(&["not_closed_well", "part_not_found"]) {
        let words = &told["words"][code];
        assert!(words.is_string() && words != general, "{code}");
    }
}

#[tokio::test]
async fn a_failed_job_has_our_words_too() {
    let failed = |message: &str| {
        let error = json!({"code":"no_space","message":message});
        json!({"jobs":[{"id":JOB,"error":error,"skipped":null,"changed":null,"cancelling":null},{"id":JOB,"error":null,"skipped":null,"changed":null,"cancelling":null}]})
    };
    let fake = Fake::done(&failed("private/name"));
    let answer = ask(&fake, "bring-status", json!({})).await;
    assert_eq!(answer.expect("jobs"), failed(words::refusal("no_space")));
}

#[tokio::test]
async fn an_absent_program_and_a_status_of_another_form_are_told() {
    let error = ask(&Fake::absent(), "bring-status", json!({})).await;
    assert_eq!(error.expect_err("absent").to_string(), INSTALLED.absent);
    let error = ask(&Fake::done(&json!({"jobs":{}})), "bring-status", json!({})).await;
    assert!(error.is_err());
}

#[tokio::test(start_paused = true)]
async fn a_program_that_hangs_ends_at_the_limit_of_its_read() {
    let fake = Fake::new("exec sleep 5");
    let browse = json!({"source":server(),"path":""});
    for (operation, args) in [
        ("bring-status", json!({})),
        ("bring-sources", json!({})),
        ("bring-probe", json!({"address":"nas"})),
        ("bring-browse", browse),
    ] {
        // The clock of the test jumps to the end of the limit while the program still sleeps.
        let start = tokio::time::Instant::now();
        assert!(ask(&fake, operation, args).await.is_err());
        assert_eq!(start.elapsed().as_secs(), READ_SECONDS, "{operation}");
    }
}
