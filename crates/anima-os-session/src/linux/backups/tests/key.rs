use super::*;
use crate::linux::session::Session;

/// Typed with spaces: the filter of `command` for error output knows only unbroken tokens.
const KEY: &str = "ANMA PLNT ED00 SECR ET00 KEY0 0000 0001";

/// A program that quotes the key in all that it writes must not carry it further.
#[tokio::test]
async fn the_key_is_only_in_the_input_and_never_in_an_argument_or_an_error() {
    let input = format!("tee {{}} >&2; echo '{KEY}' >&2; ");
    let refusal = json!({"version":1,"ok":false,"error":{"code":KEY,"message":KEY,"retry":false}});
    let endings = [
        format!("echo '{refusal}'; exit 5"),
        format!("echo '{KEY}'; exit 1"),
        format!("echo '{{\"version\":\"{KEY}\"}}'"),
        "exit 1".to_owned(),
    ];
    let adopt = json!({"fileSystem":"8A1B-22C4","name":"Attic","recoveryKey":KEY});
    let requests = [
        ("backup-key-check", json!({"place":PLACE,"recoveryKey":KEY})),
        ("backup-adopt", adopt),
        ("backup-key-create", json!({"place":PLACE})),
    ];
    for ending in &endings {
        for (operation, args) in &requests {
            let machine = Machine::new("");
            let kept = machine.path("input");
            let body = input.replace("{}", kept.to_str().expect("path")) + ending;
            machine.script("backup", &body);
            let error = machine.ask(operation, args.clone()).await;
            let error = error.expect_err("refused");
            assert!(!format!("{error} {error:?}").contains(KEY), "{operation}");
            assert!(!machine.words("backup").contains(KEY), "{operation}");
            let given = fs::read_to_string(kept).expect("input").contains(KEY);
            assert_eq!(given, *operation != "backup-key-create", "{operation}");
        }
    }
}

#[tokio::test]
async fn a_refused_request_does_not_quote_the_key() {
    let session = Session::new();
    for args in [
        json!({"place":KEY,"recoveryKey":KEY}),
        json!({"place":PLACE,"recoveryKey":[KEY]}),
        json!({"place":PLACE,"recoveryKey":KEY, KEY:1}),
    ] {
        let error = session.dispatch("backup-key-check", args).await;
        let error = error.expect_err("refused");
        assert!(!format!("{error} {error:?}").contains(KEY));
    }
}
