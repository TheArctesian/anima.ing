//! H181 review evidence (disposable): removal of a copy at an address that two copies of one machine share, a pulled
//! copy and a found copy (the Hub permits both: `h181_a_pulled_copy_and_a_found_copy_have_one_address_on_one_machine`
//! of the Hub tests). Production code of `anima` against the fake Hub; it pins a gap, so a correction must change it.
//! `anima model pin` refuses the same address (H100 test `h100_cli_and_mcp_require_exact_identity_before_mutating_an_ambiguous_address`).
//! Delete this file when the tests of T3 of `docs/research/hosting/h181-model-evidence.md` land.

use serde_json::{Value, json};

use super::{ADDRESS, COPY, MACHINE, OTHER_COPY, anima, listed, removes};
use crate::kit::fake_hub::data;
use crate::mcp::session::{Desk, LOGIN_TOKEN, assert_protocol_only, hub};

fn shared() -> Value {
    let mut choices = listed();
    choices[1]["place"] = choices[0]["place"].clone();
    choices[1]["origin"] = json!("FOUND");
    choices
}

#[tokio::test]
async fn h181_removal_at_a_shared_address_takes_the_first_copy_and_cannot_name_the_second() {
    let hub = hub().await;
    hub.answer("ModelCopies", data(json!({ "modelCopies": shared() })));
    hub.answer("ModelCopyRemove", data(json!({ "removeModelCopy": null })));
    let cli = anima(&hub, &["model", "remove", MACHINE, ADDRESS, "--yes"]).await;
    assert_eq!(
        cli.code, 0,
        "gap: no refusal of the shared address: {cli:?}"
    );
    assert_eq!(removes(&hub), [json!({ "id": COPY })]);

    let (mut session, _) = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await;
    let args = json!({ "device": MACHINE, "model": ADDRESS, "confirm": OTHER_COPY });
    let refused = session.call("anima_model_remove", args).await;
    assert_eq!(
        refused["isError"], true,
        "gap: the confirmed copy of this machine and address is refused: {refused}"
    );
    assert_eq!(removes(&hub).len(), 1, "no second removal");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}
