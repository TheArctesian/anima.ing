//! The limits of a test of an account (THR-347).

use serde_json::{Value, json};

use super::{
    decode_from_hub,
    tests::{RUN, bytes, start, with},
};

#[test]
fn thr_347_a_test_of_an_account_has_no_project_no_token_and_no_wider_access() {
    let mut check = start();
    for (member, value) in [
        ("kind", json!("check")),
        ("access", json!("ask")),
        ("workspace", Value::Null),
        ("git", Value::Null),
        ("limits", json!({"seconds": 90})),
    ] {
        check[member] = value;
    }
    assert!(decode_from_hub(&bytes(&check)).is_ok());
    for (member, value) in [
        ("access", json!("full")),
        ("workspace", start()["workspace"].clone()),
        ("git", start()["git"].clone()),
        ("limits", json!({"seconds": 91})),
        ("parent", json!(RUN)),
    ] {
        let wider = with(check.clone(), member, value);
        assert!(decode_from_hub(&bytes(&wider)).is_err(), "{member}");
    }
}
