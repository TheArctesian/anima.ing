use reqwest::StatusCode;

use super::{CloudError, api, device::cloud_device, name::device_name, phone, workos};
use crate::this_machine::OperatingSystem;

#[test]
fn hmd_043_a_device_name_is_lowercase_letters_digits_and_dashes_from_a_letter() {
    assert_eq!(
        device_name("Stephen's MacBook Pro"),
        "stephen-s-macbook-pro"
    );
    assert_eq!(device_name("  studio.local  "), "studio-local");
    assert_eq!(device_name("2024 Mini"), "computer-2024-mini");
    assert_eq!(device_name("Ünïcode—Box"), "n-code-box");
    assert_eq!(device_name(""), "computer");
    assert_eq!(device_name("---"), "computer");
    let long = device_name(&"a".repeat(80));
    assert_eq!(long.len(), 40);
    assert!(!device_name("a234567890123456789012345678901234567-9z").ends_with('-'));
}

#[test]
fn hmd_044_the_cloud_device_has_the_link_name_the_computer_name_and_the_os() {
    let device = cloud_device("Stephen's MacBook Pro", OperatingSystem::Macos);
    assert_eq!(
        serde_json::to_value(&device).ok(),
        Some(serde_json::json!({
            "name": "stephen-s-macbook-pro",
            "computer": "Stephen's MacBook Pro",
            "os": "MACOS",
        }))
    );
    let unnamed = serde_json::to_value(cloud_device("", OperatingSystem::Linux)).ok();
    assert_eq!(
        unnamed,
        Some(serde_json::json!({ "name": "computer", "computer": "", "os": "LINUX" }))
    );
}

#[test]
fn hmd_032_the_device_answer_gives_the_code_and_the_page_and_keeps_the_device_code() {
    let body = br#"{"device_code":"secret-device","user_code":"BCDF-GHJK",
        "verification_uri":"https://x/device","verification_uri_complete":"https://x/device?user_code=BCDF-GHJK",
        "expires_in":300,"interval":5}"#;
    let code = workos::device_code(StatusCode::OK, body).ok().unwrap();
    assert_eq!(code.user_code, "BCDF-GHJK");
    assert_eq!(code.page, "https://x/device?user_code=BCDF-GHJK");
    assert_eq!(code.interval, 5);
    assert_eq!(code.secret.as_str(), "secret-device");
}

#[test]
fn hmd_023_each_poll_answer_of_the_reference_has_its_meaning() {
    let poll = |status: u16, body: &str| {
        workos::polled(StatusCode::from_u16(status).unwrap(), body.as_bytes())
    };
    assert!(matches!(
        poll(400, r#"{"error":"authorization_pending"}"#),
        Ok(workos::Poll::Waiting)
    ));
    assert!(matches!(
        poll(400, r#"{"error":"slow_down"}"#),
        Ok(workos::Poll::SlowDown)
    ));
    assert_eq!(
        poll(400, r#"{"error":"access_denied"}"#).err(),
        Some(CloudError::Cancelled)
    );
    assert_eq!(
        poll(400, r#"{"error":"expired_token"}"#).err(),
        Some(CloudError::Expired)
    );
    assert_eq!(
        poll(400, r#"{"error":"invalid_grant"}"#).err(),
        Some(CloudError::Unauthenticated)
    );
    assert_eq!(
        poll(400, r#"{"error":"invalid_client"}"#).err(),
        Some(CloudError::Refused)
    );
    assert_eq!(poll(503, "").err(), Some(CloudError::Offline));
    let signed_in = poll(200, r#"{"access_token":"a","refresh_token":"r","user":{}}"#);
    assert!(
        matches!(signed_in, Ok(workos::Poll::SignedIn(tokens)) if tokens.refresh.as_str() == "r")
    );
}

#[test]
fn m5_10_the_answers_of_the_contract_are_read() {
    use api::apple::Answer;
    let read = |value: serde_json::Value| serde_json::from_value::<Answer>(value).ok();
    assert_eq!(
        read(serde_json::json!({ "state": "off" })),
        Some(Answer::Off)
    );
    assert_eq!(
        read(serde_json::json!({ "state": "card" })),
        Some(Answer::Card)
    );
    assert_eq!(
        read(serde_json::json!({ "state": "offer", "product": "p", "token": "t" })),
        Some(Answer::Offer {
            product: "p".into(),
            token: "t".into()
        })
    );
    assert_eq!(
        read(
            serde_json::json!({ "state": "apple", "until": null, "renews": false, "failed": true })
        ),
        Some(Answer::Apple {
            until: None,
            renews: false,
            failed: true
        })
    );
    assert_eq!(read(serde_json::json!({ "state": "offer" })), None);
}

#[test]
fn m5_10_a_transaction_is_finished_only_when_the_account_needs_it_no_more() {
    let taken = |state: &str| {
        serde_json::from_value::<api::apple::Taken>(serde_json::json!(state))
            .ok()
            .map(api::apple::Taken::is_final)
    };
    for state in ["solo", "lapsed", "other_account"] {
        assert_eq!(taken(state), Some(true), "{state}");
    }
    for state in ["waiting", "card"] {
        assert_eq!(taken(state), Some(false), "{state}");
    }
    assert_eq!(taken("gift"), None);
}

#[test]
fn hmd_043_the_cloud_errors_of_the_contract() {
    let refusal = |status: u16, body: &str| {
        api::refusal(StatusCode::from_u16(status).unwrap(), body.as_bytes())
    };
    assert_eq!(
        refusal(401, r#"{"error":{"code":"unauthenticated"}}"#),
        CloudError::Unauthenticated
    );
    assert_eq!(
        refusal(409, r#"{"error":{"code":"not_ready"}}"#),
        CloudError::NotReady
    );
    assert_eq!(
        refusal(409, r#"{"error":{"code":"other"}}"#),
        CloudError::Refused
    );
    assert_eq!(refusal(403, ""), CloudError::Refused);
    assert_eq!(
        refusal(402, r#"{"error":{"code":"payment_failed"}}"#),
        CloudError::PaymentFailed
    );
    assert_eq!(
        refusal(400, r#"{"error":{"code":"bad_request"}}"#),
        CloudError::Refused
    );
    assert_eq!(
        refusal(503, r#"{"error":{"code":"not_configured"}}"#),
        CloudError::Offline
    );
    assert_eq!(refusal(502, ""), CloudError::Offline);
}

#[test]
fn log_007_an_error_serialises_as_its_code_only() {
    assert_eq!(
        serde_json::to_string(&CloudError::NotReady).unwrap(),
        r#"{"code":"not-ready"}"#
    );
}

fn phone_folder(test: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(&format!("anima-phone-{test}-"))
        .tempdir()
        .unwrap()
}

#[test]
fn m3_4_a_phone_makes_its_device_name_one_time_and_keeps_it() {
    let folder = phone_folder("kept");
    let first = phone::device_name(Some(folder.path()), "iphone", || Some([0xab, 0x01, 0xff]));
    assert_eq!(first, "iphone-ab01ff");
    assert_eq!(device_name(&first), first, "the cloud takes the name");
    let second = phone::device_name(Some(folder.path()), "iphone", || Some([1, 2, 3]));
    assert_eq!(second, first, "a second sign-in sends the same name");
}

#[test]
fn m3_4_a_kept_name_that_the_cloud_does_not_take_is_made_again() {
    let folder = phone_folder("damaged");
    for damaged in ["", "Not A Name", "9lives", "a/../b"] {
        std::fs::write(folder.path().join("cloud-device"), damaged).unwrap();
        let name = phone::device_name(Some(folder.path()), "android", || Some([0, 0, 7]));
        assert_eq!(name, "android-000007", "{damaged:?}");
    }
}

#[test]
fn m3_4_a_phone_with_no_folder_or_no_random_bytes_still_has_a_name() {
    assert_eq!(
        phone::device_name(None, "android", || Some([9, 9, 9])),
        "android-090909"
    );
    let folder = phone_folder("no-random");
    assert_eq!(
        phone::device_name(Some(folder.path()), "iphone", || None),
        "iphone"
    );
    let missing = folder.path().join("not-there");
    assert_eq!(
        phone::device_name(Some(&missing), "iphone", || Some([1, 2, 3])),
        "iphone-010203"
    );
}

#[test]
fn m3_5_the_trade_of_a_code_sends_the_verifier_and_no_secret() {
    let form = workos::code_form("client_123", "the-code", "the-verifier");
    assert_eq!(
        form,
        [
            ("grant_type", "authorization_code"),
            ("client_id", "client_123"),
            ("code", "the-code"),
            ("code_verifier", "the-verifier"),
        ]
    );
}

#[cfg(desktop)]
#[test]
fn hmd_082_only_a_joined_device_gets_the_address_to_offer_and_the_web_view_never_does() {
    let read = |body: &str| serde_json::from_str::<api::HubAccess>(body).unwrap();
    let joined = read(r#"{"invite":null,"claim":"c","address":"hub-address-secret"}"#);
    assert_eq!(joined.address_to_offer(), Some("hub-address-secret"));
    assert_eq!(
        serde_json::to_string(&joined).unwrap(),
        r#"{"invite":null,"claim":"c"}"#
    );
    let joining = read(r#"{"invite":"i","claim":"c","address":"hub-address-secret"}"#);
    assert_eq!(joining.address_to_offer(), None);
    assert_eq!(
        read(r#"{"invite":null,"claim":"c"}"#).address_to_offer(),
        None
    );
}
