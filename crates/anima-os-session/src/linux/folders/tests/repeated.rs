//! A request that makes a folder can come again, because its answer was lost.
use super::*;

const REQUEST: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c13";

/// What makes a folder, as the page asks for it and as the program gets it.
fn makes() -> [(&'static str, Value, Value); 2] {
    [
        (
            "folder-create",
            json!({"name":"Films","limitBytes":5}),
            json!({"action":"create","name":"Films","limitBytes":5}),
        ),
        (
            "folder-point-restore",
            of(json!({"point":POINT,"name":"Old films"})),
            json!({"action":"restore-point","id":FOLDER,"point":POINT,"name":"Old films"}),
        ),
    ]
}

fn with(mut request: Value, id: &Value) -> Value {
    request["requestId"] = id.clone();
    request
}

#[tokio::test]
async fn what_makes_a_folder_passes_the_identity_of_its_request() {
    let id = json!(REQUEST);
    sends(makes().map(|(operation, args, sent)| (operation, with(args, &id), with(sent, &id))))
        .await;
    sends(makes().map(|(operation, args, sent)| (operation, with(args, &Value::Null), sent))).await;
}

#[tokio::test]
async fn an_identity_of_another_form_or_for_another_change_reaches_no_program() {
    let fake = Fake::done(&json!({}));
    let odd = ["", "1", "../etc"].map(|id| json!(id));
    for id in odd.iter().chain(&[json!(7), json!([REQUEST])]) {
        for (operation, args, _) in makes() {
            let error = ask(&fake, operation, with(args, id)).await;
            let error = error.expect_err(operation).to_string();
            assert_eq!(error, "Invalid folder request.");
        }
    }
    let point = with(of(json!({})), &json!(REQUEST));
    assert!(ask(&fake, "folder-point-add", point).await.is_err());
    assert_eq!(fake.calls(), []);
}

#[tokio::test]
async fn an_older_program_gets_the_request_again_without_the_identity() {
    // It refuses a field that it does not know before it does anything.
    let older = r#"case $input in
        *requestId*) echo '{"version":1,"ok":false,"error":{"code":"bad_request","message":"x"}}'; exit 1;;
        *) echo '{"version":1,"ok":true,"data":{"id":"new"}}';;
    esac"#;
    let id = json!(REQUEST);
    for (operation, args, sent) in makes() {
        let fake = Fake::new(older);
        let answer = ask(&fake, operation, with(args, &id)).await;
        assert_eq!(answer.expect(operation), json!({"id":"new"}));
        let mut inputs: Vec<_> = fake.calls().into_iter().map(|(_, input)| input).collect();
        inputs.sort_by_key(|input| input.get("requestId").is_none());
        assert_eq!(inputs, [with(sent.clone(), &id), sent]);
    }
}

#[tokio::test]
async fn only_a_refusal_of_the_form_is_asked_again() {
    let id = json!(REQUEST);
    for (code, tries) in [("bad_request", 2), ("name_taken", 1), ("failed", 1)] {
        for (operation, args, _) in makes() {
            let fake = Fake::refuses(code);
            let error = ask(&fake, operation, with(args.clone(), &id)).await;
            let error = error.expect_err(code).to_string();
            assert_eq!(error, words::refusal(operation, code));
            assert_eq!(fake.calls().len(), tries, "{operation} {code}");
            let fake = Fake::refuses(code);
            assert!(ask(&fake, operation, args).await.is_err());
            assert_eq!(fake.calls().len(), 1, "{operation} {code}");
        }
    }
}
