//! The answers of the authority are hostile input (RFC 8555 Section 10): each address stays on
//! the host of the directory, a token is base64url of a sane length, an order of one name has one
//! authorization, the first certificate of the chain names the name, holds the key of the
//! request, is valid now and is no authority, and no input makes a parser panic.

use proptest::prelude::*;
use rcgen::PublicKeyData as _;
use reqwest::Url;

use crate::work::routes::{
    certificates::{
        acme::OrderState,
        wire::{self, Unreadable},
    },
    tests::support::{name, now},
};

fn base() -> Url {
    Url::parse("https://acme.test/directory").unwrap()
}

const TOKEN: &str = "evaGxfADs6pSRb2LAv9IZf17Dt3juxGJ-PCt92wr-oA";

#[test]
fn host_038_an_address_on_a_different_host_a_port_or_plain_http_is_refused() {
    assert!(wire::address("https://acme.test/order/1", &base()).is_ok());
    for refused in [
        "http://acme.test/order/1",
        "https://evil.test/order/1",
        "https://acme.test:8443/order/1",
        "https://user:pass@acme.test/order/1",
        "https://169.254.169.254/latest",
        "/order/1",
    ] {
        assert_eq!(
            wire::address(refused, &base()),
            Err(Unreadable),
            "{refused}"
        );
    }
}

#[test]
fn host_038_the_directory_and_an_order_of_one_name_are_read() {
    let directory =
        br#"{"newNonce":"https://acme.test/nonce","newAccount":"https://acme.test/acct",
        "newOrder":"https://acme.test/order","meta":{"termsOfService":"https://x.test/tos"}}"#;
    let read = wire::directory(directory, &base()).unwrap();
    assert_eq!(read.order.as_str(), "https://acme.test/order");
    let order = br#"{"status":"valid","authorizations":["https://acme.test/authz/1"],
        "finalize":"https://acme.test/finalize/1","certificate":"https://acme.test/cert/1"}"#;
    let read = wire::order(order, &base()).unwrap();
    assert_eq!(read.status, OrderState::Valid);
    assert_eq!(
        read.certificate.unwrap().as_str(),
        "https://acme.test/cert/1"
    );
    let two =
        br#"{"status":"pending","authorizations":["https://acme.test/a/1","https://acme.test/a/2"],
        "finalize":"https://acme.test/finalize/1"}"#;
    assert_eq!(wire::order(two, &base()), Err(Unreadable));
    assert_eq!(wire::state("deactivated"), Err(Unreadable));
}

#[test]
fn host_038_the_dns_challenge_is_chosen_and_a_bad_token_is_refused() {
    let authorization = format!(
        r#"{{"status":"pending","challenges":[
            {{"type":"http-01","url":"https://acme.test/c/1","token":"{TOKEN}"}},
            {{"type":"dns-01","url":"https://acme.test/c/2","token":"{TOKEN}"}}]}}"#
    );
    let challenge = wire::dns_challenge(authorization.as_bytes(), &base()).unwrap();
    assert_eq!(challenge.url.as_str(), "https://acme.test/c/2");
    assert_eq!(challenge.token, TOKEN);
    for token in [
        "short",
        "has/slash_and_more_than_twenty_two",
        &"a".repeat(300),
    ] {
        let bad = format!(
            r#"{{"challenges":[{{"type":"dns-01","url":"https://acme.test/c","token":"{token}"}}]}}"#
        );
        assert_eq!(
            wire::dns_challenge(bad.as_bytes(), &base()),
            Err(Unreadable),
            "{token}"
        );
    }
    let none =
        br#"{"challenges":[{"type":"tls-alpn-01","url":"https://acme.test/c","token":"x"}]}"#;
    assert_eq!(wire::dns_challenge(none, &base()), Err(Unreadable));
}

/// A certificate for `names` with `params` changed by `shape`, signed with its own `key`.
fn leaf(
    key: &rcgen::KeyPair,
    names: &[&str],
    shape: impl FnOnce(&mut rcgen::CertificateParams),
) -> String {
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let mut params = rcgen::CertificateParams::new(names).unwrap();
    shape(&mut params);
    params.self_signed(key).unwrap().pem()
}

#[test]
fn host_038_a_chain_must_start_with_a_certificate_for_the_name_and_the_key_of_the_request() {
    let key = rcgen::KeyPair::generate().unwrap();
    let own = key.der_bytes();
    let pem = leaf(&key, &["photos.example.com"], |_| {});
    let end = wire::not_after(&pem, &name("photos.example.com"), own, now()).unwrap();
    assert!(end > now());
    assert_eq!(
        wire::not_after(&pem, &name("other.example.com"), own, now()),
        Err(Unreadable)
    );
    assert_eq!(
        wire::not_after("not a chain", &name("photos.example.com"), own, now()),
        Err(Unreadable)
    );
    let other = rcgen::KeyPair::generate().unwrap();
    assert_eq!(
        wire::not_after(&pem, &name("photos.example.com"), other.der_bytes(), now()),
        Err(Unreadable),
        "a certificate of a different key"
    );
}

#[test]
fn host_038_a_leaf_that_is_an_authority_or_not_valid_now_is_refused() {
    let key = rcgen::KeyPair::generate().unwrap();
    let own = key.der_bytes();
    let authority = leaf(&key, &["photos.example.com"], |params| {
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    });
    assert_eq!(
        wire::not_after(&authority, &name("photos.example.com"), own, now()),
        Err(Unreadable)
    );
    let ended = leaf(&key, &["photos.example.com"], |params| {
        params.not_before = rcgen::date_time_ymd(2000, 1, 1);
        params.not_after = rcgen::date_time_ymd(2001, 1, 1);
    });
    assert_eq!(
        wire::not_after(&ended, &name("photos.example.com"), own, now()),
        Err(Unreadable)
    );
    let later = leaf(&key, &["photos.example.com"], |params| {
        params.not_before = rcgen::date_time_ymd(4000, 1, 1);
    });
    assert_eq!(
        wire::not_after(&later, &name("photos.example.com"), own, now()),
        Err(Unreadable)
    );
}

#[test]
fn host_038_only_a_bad_nonce_problem_asks_for_a_new_try() {
    assert!(wire::is_bad_nonce(
        br#"{"type":"urn:ietf:params:acme:error:badNonce"}"#
    ));
    assert!(!wire::is_bad_nonce(
        br#"{"type":"urn:ietf:params:acme:error:rateLimited"}"#
    ));
    assert!(!wire::is_bad_nonce(b"<html>"));
}

proptest! {
    #[test]
    fn host_038_no_answer_makes_a_parser_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = wire::directory(&body, &base());
        let _ = wire::order(&body, &base());
        let _ = wire::dns_challenge(&body, &base());
        let _ = wire::is_bad_nonce(&body);
        let text = String::from_utf8_lossy(&body);
        let _ = wire::address(&text, &base());
        let _ = wire::not_after(&text, &name("photos.example.com"), &body, now());
    }

    #[test]
    fn host_038_each_address_that_is_read_is_on_the_host_of_the_directory(
        host in "[a-z]{1,8}\\.test", path in "/[a-z0-9/]{0,16}",
    ) {
        let text = format!("https://{host}{path}");
        if let Ok(url) = wire::address(&text, &base()) {
            prop_assert_eq!(url.host_str(), Some("acme.test"));
        }
    }
}
