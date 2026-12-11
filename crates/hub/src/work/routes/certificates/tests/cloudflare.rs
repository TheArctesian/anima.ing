//! The zone at Cloudflare against a server on this computer: the requests it sends, the answers
//! it accepts, and the token that stays out of `Debug` and errors (LOG-007). The token here is a
//! made-up value; no real token and no Cloudflare account is used.

use serde_json::Value;

use super::server::{Server, reply, serve};
use crate::{
    fleet::credentials::Secret,
    work::routes::certificates::{
        cloudflare::{Cloudflare, ZoneSettingsError},
        dns01::{DnsZone, RecordId, ZoneError},
    },
};

const ZONE: &str = "0123456789abcdef0123456789abcdef";
const TOKEN: &str = "made-up-token-for-the-test";
const RECORD: &str = "fedcba9876543210fedcba9876543210";

fn zone(server: &Server) -> Cloudflare {
    let token = Secret::new(format!("{TOKEN}\n").into_bytes());
    let api = server.url("/client/v4/");
    Cloudflare::at(api, (ZONE, "Example.com."), &token, server.egress()).unwrap()
}

fn created(id: &str) -> Vec<u8> {
    let body = format!(r#"{{"success":true,"errors":[],"result":{{"id":"{id}","type":"TXT"}}}}"#);
    reply(
        "200 OK",
        &[("Content-Type", "application/json")],
        body.as_bytes(),
    )
}

#[tokio::test]
async fn host_038_a_record_is_written_with_the_bearer_token_and_removed_by_its_identifier() {
    let server = serve(|seen, _| match seen.method.as_str() {
        "POST" => created(RECORD),
        _ => reply("200 OK", &[], br#"{"success":true,"result":{"id":"x"}}"#),
    })
    .await;
    let zone = zone(&server);
    assert_eq!(zone.domain(), "example.com");
    let id = zone
        .put_txt("_acme-challenge.photos.example.com", "value")
        .await
        .unwrap();
    assert_eq!(id.as_str(), RECORD);
    zone.remove(&id).await.unwrap();

    let seen = server.seen();
    assert_eq!(seen[0].method, "POST");
    assert_eq!(
        seen[0].path,
        format!("/client/v4/zones/{ZONE}/dns_records/")
    );
    assert_eq!(
        seen[0].header("authorization"),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    let body: Value = serde_json::from_slice(&seen[0].body).unwrap();
    assert_eq!(body["type"], "TXT");
    assert_eq!(body["name"], "_acme-challenge.photos.example.com");
    assert_eq!(body["content"], "value");
    assert_eq!(body["ttl"], 60);
    assert_eq!(seen[1].method, "DELETE");
    assert_eq!(
        seen[1].path,
        format!("/client/v4/zones/{ZONE}/dns_records/{RECORD}")
    );
}

#[tokio::test]
async fn host_038_a_refusal_of_the_api_is_a_typed_error_that_holds_no_token() {
    let server = serve(|seen, _| match seen.path.as_str() {
        path if path.ends_with("/dns_records/") => reply("403 Forbidden", &[], b"{}"),
        _ => reply("404 Not Found", &[], b"{}"),
    })
    .await;
    let zone = zone(&server);
    let refused = zone
        .put_txt("_acme-challenge.photos.example.com", "value")
        .await;
    assert_eq!(refused, Err(ZoneError::Unauthorised));
    let text = format!("{} {:?} {zone:?}", ZoneError::Unauthorised, refused);
    assert!(!text.contains(TOKEN), "{text}");
    let gone = RecordId::parse(RECORD).unwrap();
    assert_eq!(
        zone.remove(&gone).await,
        Ok(()),
        "a record that is gone is no error"
    );
}

#[tokio::test]
async fn host_038_an_answer_with_no_success_a_bad_identifier_or_too_many_bytes_is_refused() {
    let answers: [(Vec<u8>, ZoneError); 3] = [
        (
            reply("200 OK", &[], br#"{"success":false,"result":null}"#),
            ZoneError::Refused,
        ),
        (created("../../zones"), ZoneError::Unreadable),
        (
            reply("200 OK", &[], &vec![b' '; 70_000]),
            ZoneError::Unavailable,
        ),
    ];
    for (answer, expected) in answers {
        let server = serve(move |_, _| answer.clone()).await;
        let result = zone(&server)
            .put_txt("_acme-challenge.photos.example.com", "v")
            .await;
        assert_eq!(result, Err(expected));
    }
}

#[test]
fn host_038_the_settings_refuse_a_bad_zone_and_a_token_file_that_is_not_one_line() {
    let policy = crate::fleet::targets::AddressPolicy::new(Vec::new());
    let token = Secret::new(TOKEN.as_bytes().to_vec());
    let bad_zone = Cloudflare::new(("not-hex", "example.com"), &token, policy.clone());
    assert_eq!(bad_zone.err(), Some(ZoneSettingsError::ZoneId));
    for file in ["", "\n", "two\nlines", "with space"] {
        let token = Secret::new(file.as_bytes().to_vec());
        let refused = Cloudflare::new((ZONE, "example.com"), &token, policy.clone());
        assert_eq!(refused.err(), Some(ZoneSettingsError::Token), "{file:?}");
    }
    let zone = Cloudflare::new((ZONE, "example.com"), &token, policy).unwrap();
    assert!(!format!("{zone:?}").contains(TOKEN));
}

#[tokio::test]
async fn host_038_records_are_found_by_name_and_value_with_or_without_quotes() {
    let other = "00000000000000000000000000000001";
    let server = serve(move |_, _| {
        let body = format!(
            r#"{{"success":true,"result":[{{"id":"{RECORD}","content":"\"value\""}},{{"id":"{other}","content":"other"}},{{"id":"../zones","content":"value"}}]}}"#
        );
        reply(
            "200 OK",
            &[("Content-Type", "application/json")],
            body.as_bytes(),
        )
    })
    .await;
    let found = zone(&server)
        .find_txt("_acme-challenge.photos.example.com", "value")
        .await
        .unwrap();
    assert_eq!(found, [RecordId::parse(RECORD).unwrap()]);
    let seen = server.seen();
    assert_eq!(seen[0].method, "GET");
    assert!(
        seen[0]
            .path
            .starts_with(&format!("/client/v4/zones/{ZONE}/dns_records/?")),
        "{}",
        seen[0].path
    );
    assert!(seen[0].path.contains("type=TXT"));
    assert!(
        seen[0]
            .path
            .contains("name=_acme-challenge.photos.example.com")
    );
    assert_eq!(
        seen[0].header("authorization"),
        Some(format!("Bearer {TOKEN}").as_str())
    );
}
