//! The account key and its signed requests (RFC 8555 Section 6.2, RFC 7638): the signature
//! verifies with the public key of the JWK, and the thumbprint stays the same after the key is
//! sealed and opened.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};
use serde_json::{Value, json};

use crate::{
    fleet::credentials::{Secret, test_vault},
    work::routes::certificates::jws::{AccountKey, Header, Signer, key_authorization},
};

fn decode(part: &str) -> Value {
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(part).unwrap()).unwrap()
}

#[test]
fn host_038_a_signed_request_verifies_with_the_key_of_its_jwk() {
    let key = AccountKey::generate().unwrap();
    let header = Header {
        signer: Signer::Jwk,
        nonce: "nonce-1",
        url: "https://acme.test/acct",
    };
    let body: Value =
        serde_json::from_slice(&key.sign(header, Some(&json!({"a": 1}))).unwrap()).unwrap();
    let (protected, payload) = (
        body["protected"].as_str().unwrap(),
        body["payload"].as_str().unwrap(),
    );
    let header = decode(protected);
    assert_eq!(header["alg"], "ES256");
    assert_eq!(header["nonce"], "nonce-1");
    assert_eq!(header["url"], "https://acme.test/acct");
    assert_eq!(header["jwk"], key.jwk());
    assert_eq!(header.get("kid"), None);
    assert_eq!(decode(payload), json!({"a": 1}));

    let jwk = key.jwk();
    let point = [
        vec![4],
        URL_SAFE_NO_PAD.decode(jwk["x"].as_str().unwrap()).unwrap(),
        URL_SAFE_NO_PAD.decode(jwk["y"].as_str().unwrap()).unwrap(),
    ]
    .concat();
    let signature = URL_SAFE_NO_PAD
        .decode(body["signature"].as_str().unwrap())
        .unwrap();
    let input = format!("{protected}.{payload}");
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point)
        .verify(input.as_bytes(), &signature)
        .unwrap();
}

#[test]
fn host_038_a_known_account_names_its_address_and_a_post_as_get_has_an_empty_payload() {
    let key = AccountKey::generate().unwrap();
    let header = Header {
        signer: Signer::Kid("https://acme.test/acct/1"),
        nonce: "n",
        url: "https://acme.test/order/1",
    };
    let body: Value = serde_json::from_slice(&key.sign(header, None).unwrap()).unwrap();
    let protected = decode(body["protected"].as_str().unwrap());
    assert_eq!(protected["kid"], "https://acme.test/acct/1");
    assert_eq!(protected.get("jwk"), None);
    assert_eq!(body["payload"], "");
}

#[test]
fn host_038_the_thumbprint_survives_the_seal_and_makes_the_key_authorization() {
    let key = AccountKey::generate().unwrap();
    let vault = test_vault();
    let sealed = vault.seal(key.pkcs8(), b"context").unwrap();
    let opened = AccountKey::from_pkcs8(vault.open(&sealed, b"context").unwrap()).unwrap();
    assert_eq!(opened.thumbprint(), key.thumbprint());
    assert_eq!(key.thumbprint().len(), 43, "base64url of 32 bytes");
    assert_eq!(key_authorization("token", "print"), "token.print");
    assert!(AccountKey::from_pkcs8(Secret::new(b"not a key".to_vec())).is_err());
}
