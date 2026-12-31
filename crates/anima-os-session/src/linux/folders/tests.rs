mod repeated;
mod told;

use super::*;
use crate::linux::{owner::fake::Fake, session::Session};

const FOLDER: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
const POINT: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c12";

async fn ask(fake: &Fake, operation: &str, args: Value) -> Result<Value> {
    dispatch(&fake.owner(&INSTALLED), operation, &args).await
}

/// `args` for the folder of these tests.
fn of(mut args: Value) -> Value {
    args["folder"] = json!(FOLDER);
    args
}

async fn sends(rows: impl IntoIterator<Item = (&str, Value, Value)>) {
    for (operation, args, sent) in rows {
        let fake = Fake::done(&json!({"id":FOLDER}));
        let answer = ask(&fake, operation, args).await.expect(operation);
        assert_eq!(answer, json!({"id":FOLDER}), "{operation}");
        assert_eq!(fake.calls(), [("request".to_owned(), sent)], "{operation}");
    }
}

#[tokio::test]
async fn each_change_is_one_request_on_the_input() {
    sends([
        (
            "folder-create",
            json!({"name":"Films","limitBytes":5}),
            json!({"action":"create","name":"Films","limitBytes":5}),
        ),
        (
            "folder-rename",
            of(json!({"name":"Zoë's $HOME"})),
            json!({"action":"rename","id":FOLDER,"name":"Zoë's $HOME"}),
        ),
        (
            "folder-set-limit",
            of(json!({"limitBytes":7})),
            json!({"action":"set-limit","id":FOLDER,"limitBytes":7}),
        ),
        (
            "folder-undelete",
            of(json!({})),
            json!({"action":"undelete","id":FOLDER}),
        ),
        (
            "folder-point-add",
            of(json!({})),
            json!({"action":"add-point","id":FOLDER}),
        ),
        (
            "folder-point-restore",
            of(json!({"point":POINT,"name":"Old films"})),
            json!({"action":"restore-point","id":FOLDER,"point":POINT,"name":"Old films"}),
        ),
        (
            "folder-make-directory",
            of(json!({"path":"2026/May"})),
            json!({"action":"make-directory","id":FOLDER,"path":"2026/May"}),
        ),
        (
            "folder-move-file",
            of(json!({"from":"a.txt","to":"2026/a.txt"})),
            json!({"action":"move-file","id":FOLDER,"from":"a.txt","to":"2026/a.txt"}),
        ),
    ])
    .await;
}

#[tokio::test]
async fn what_erases_goes_with_the_typed_name() {
    sends([
        (
            "folder-remove",
            of(json!({"confirm":"Films","confirmed":true})),
            json!({"action":"remove","id":FOLDER,"confirm":"Films"}),
        ),
        (
            "folder-purge",
            of(json!({"confirm":"Films","confirmed":true})),
            json!({"action":"purge","id":FOLDER,"confirm":"Films"}),
        ),
        (
            "folder-point-remove",
            of(json!({"point":POINT,"confirm":"Films","confirmed":true})),
            json!({"action":"remove-point","id":FOLDER,"point":POINT,"confirm":"Films"}),
        ),
        (
            "folder-file-remove",
            of(json!({"path":"2026/a.txt","kind":"file","confirm":"a.txt","confirmed":true})),
            json!({"action":"remove-file","id":FOLDER,"path":"2026/a.txt","kind":"file","confirm":"a.txt"}),
        ),
    ])
    .await;
}

#[tokio::test]
async fn the_details_are_the_folder_with_its_points() {
    let fake = Fake::new(
        r#"case $input in
            *list-points*) echo '{"version":1,"ok":true,"data":{"points":[{"kind":"daily"}]}}';;
            *) echo '{"version":1,"ok":true,"data":{"name":"Films"}}';;
        esac"#,
    );
    let answer = ask(&fake, "folder-details", of(json!({}))).await;
    assert_eq!(
        answer.expect("details"),
        json!({"folder":{"name":"Films","lastPointAt":null},"points":[{"kind":"daily"}]})
    );
    let sent = |action| ("request".to_owned(), json!({"action":action,"id":FOLDER}));
    assert_eq!(fake.calls(), [sent("list-points"), sent("show")]);
}

#[tokio::test]
async fn the_time_of_the_last_point_passes() {
    let fake = Fake::done(&json!({"lastPointAt":7,"points":[]}));
    let answer = ask(&fake, "folder-details", of(json!({}))).await;
    assert_eq!(answer.expect("details")["folder"]["lastPointAt"], 7);
}

#[tokio::test]
async fn a_page_of_files_is_bounded_and_goes_on_after_a_name() {
    let page = |count: usize| {
        let entry = json!({"name":"a\nb","kind":"file","bytes":1,"changedAt":null});
        json!({"entries":vec![entry; count],"next":null,"unreadable":0,"hidden":2})
    };
    let first = of(json!({"path":"","after":null}));
    let fake = Fake::done(&page(1));
    let answer = ask(&fake, "folder-files", first.clone()).await;
    assert_eq!(answer.expect("page"), page(1));
    let after = format!("folder/{}", "b".repeat(255));
    let next = of(json!({"path":"2026","after":after}));
    ask(&fake, "folder-files", next).await.expect("page");
    let sent: Vec<_> = fake.calls().into_iter().map(|(_, input)| input).collect();
    assert_eq!(
        sent,
        [
            json!({"action":"list-files","id":FOLDER,"path":"2026","after":after}),
            json!({"action":"list-files","id":FOLDER,"path":""}),
        ]
    );
    let older = Fake::done(&json!({"entries":[],"next":null,"unreadable":0}));
    let answer = ask(&older, "folder-files", first.clone()).await;
    assert_eq!(answer.expect("page").get("hidden"), Some(&Value::Null));
    let long = Fake::done(&page(MOST_ENTRIES + 1));
    assert!(ask(&long, "folder-files", first).await.is_err());
}

#[tokio::test]
async fn a_request_that_is_not_exact_reaches_no_program() {
    let long = "a".repeat(5_000);
    let refused = [
        ("folder-details", json!({})),
        ("folder-details", of(json!({"x":1}))),
        ("folder-details", json!({"folder":"../etc"})),
        ("folder-files", of(json!({}))),
        ("folder-files", of(json!({"path":"a/../b"}))),
        ("folder-files", of(json!({"path":"a\0b"}))),
        ("folder-files", of(json!({"path":long}))),
        ("folder-files", of(json!({"path":"","after":long}))),
        ("folder-create", json!({"name":"Films"})),
        ("folder-create", json!({"name":"Films","limitBytes":-1})),
        ("folder-create", json!({"name":" ","limitBytes":5})),
        ("folder-create", json!({"name":"a\u{202e}b","limitBytes":5})),
        (
            "folder-create",
            json!({"name":"a".repeat(65),"limitBytes":5}),
        ),
        (
            "folder-create",
            json!({"name":"a","limitBytes":5,"access":[]}),
        ),
        ("folder-set-limit", of(json!({"limitBytes":"7"}))),
        ("folder-point-restore", of(json!({"point":"1","name":"a"}))),
        ("folder-make-directory", of(json!({"path":"./a"}))),
        ("folder-move-file", of(json!({"from":"a","to":"../b"}))),
        ("folder-remove", of(json!({"confirm":"Films"}))),
        (
            "folder-remove",
            of(json!({"confirm":"Films","confirmed":false})),
        ),
        ("folder-purge", of(json!({"confirmed":true}))),
        ("folder-purge", of(json!({"confirm":long,"confirmed":true}))),
        (
            "folder-point-remove",
            of(json!({"confirm":"Films","confirmed":true})),
        ),
        (
            "folder-file-remove",
            of(json!({"path":"a","kind":"file","confirm":"a"})),
        ),
        (
            "folder-file-remove",
            of(json!({"path":"a","confirm":"a","confirmed":true})),
        ),
        (
            "folder-file-remove",
            of(json!({"path":"a","kind":"link","confirm":"a","confirmed":true})),
        ),
        ("folder-share", of(json!({}))),
    ];
    let fake = Fake::done(&json!({}));
    for (operation, args) in refused {
        let asked = ask(&fake, operation, args.clone()).await;
        let text = asked.expect_err(operation).to_string();
        let own = ["Invalid folder request.", "Unsupported folder operation."];
        assert!(own.contains(&&*text), "{operation}: {text}");
    }
    assert_eq!(fake.calls(), []);
}

#[tokio::test]
async fn a_refusal_has_our_words_and_never_those_of_the_program() {
    let refusal = |code: &str| words::refusal("folder-point-remove", code);
    let point = || of(json!({"point":POINT,"confirm":"Films","confirmed":true}));
    let general = refusal("");
    for code in [
        "bad_request",
        "bad_path",
        "not_a_folder",
        "not_found",
        "name_taken",
        "no_space",
        "in_use",
        "not_confirmed",
        "busy",
        "clock_not_set",
        "missing",
        "changed",
        "unfinished",
        "erase_began",
        "too_many",
        "limit_below_use",
        "still_shared",
        "not_running",
    ] {
        let fake = Fake::refuses(code);
        let error = ask(&fake, "folder-point-remove", point()).await;
        let text = error.expect_err(code).to_string();
        assert_eq!(text, refusal(code));
        assert_ne!(text, general, "{code}");
    }
    for code in ["failed", "a code of a later version"] {
        let error = ask(&Fake::refuses(code), "folder-point-remove", point()).await;
        assert_eq!(error.expect_err(code).to_string(), general);
    }
}

#[tokio::test]
async fn a_program_that_is_absent_or_gives_another_form_is_told_as_such() {
    let error = ask(&Fake::absent(), "folder-details", of(json!({}))).await;
    assert_eq!(error.expect_err("absent").to_string(), INSTALLED.absent);
    for reply in [
        json!({"version":2,"ok":true,"data":{}}),
        json!({"version":1,"ok":"true","data":{}}),
        json!({"version":1,"ok":true}),
    ] {
        let fake = Fake::says(&reply);
        assert!(ask(&fake, "folder-undelete", of(json!({}))).await.is_err());
    }
}

#[tokio::test(start_paused = true)]
async fn a_program_that_hangs_ends_at_its_limit() {
    let fake = Fake::new("exec sleep 5");
    let erase = json!({"path":"a","kind":"folder","confirm":"a","confirmed":true});
    for (operation, args, seconds) in [
        ("folder-details", of(json!({})), 15),
        ("folder-files", of(json!({"path":""})), 15),
        // The program itself stops an erase after a minute, and its answer must arrive.
        ("folder-file-remove", of(erase), 120),
        // The word to sharing comes after the change and can take more than a minute.
        ("folder-rename", of(json!({"name":"a"})), 90),
        (
            "folder-purge",
            of(json!({"confirm":"a","confirmed":true})),
            150,
        ),
    ] {
        // The clock of the test jumps to the end of the limit while the program still sleeps.
        let start = tokio::time::Instant::now();
        assert!(ask(&fake, operation, args).await.is_err());
        assert_eq!(start.elapsed().as_secs(), seconds, "{operation}");
    }
}

#[tokio::test]
async fn the_session_gives_the_folder_operations_to_the_folder_program() {
    let session = Session::new();
    let error = session.dispatch("folder-details", json!({})).await;
    let text = error.expect_err("refused").to_string();
    assert_eq!(text, "Invalid folder request.");
}
