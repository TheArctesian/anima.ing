use chrono::{TimeZone as _, Utc};
use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair as _},
};
use uuid::Uuid;

use super::{Header, KeyId, Proof, PublicKey, Request, Signature, Subject};

struct Key(EcdsaKeyPair);

impl Key {
    fn new() -> Self {
        let random = SystemRandom::new();
        let pkcs8 =
            EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random).expect("a key");
        let pair =
            EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &random)
                .expect("the key");
        Self(pair)
    }

    fn public(&self) -> PublicKey {
        PublicKey::from_point(self.0.public_key().as_ref()).expect("a P-256 point")
    }

    fn sign(&self, message: &[u8]) -> Signature {
        let signed = self.0.sign(&SystemRandom::new(), message).expect("signed");
        Signature(signed.as_ref().try_into().expect("64 bytes"))
    }
}

fn request(body: &[u8]) -> Request<'_> {
    Request {
        hub: Uuid::from_u128(1),
        method: "POST",
        path: "/work/v1/secret",
        device: Uuid::from_u128(2),
        time: Utc.with_ymd_and_hms(2026, 12, 5, 10, 0, 10).unwrap(),
        nonce: "AAAAAAAAAAAAAAAAAAAAAA",
        subject: Subject::Body(body),
    }
}

#[test]
fn w7_a_signature_verifies_only_for_its_key_and_its_exact_request() {
    let key = Key::new();
    let signature = key.sign(&request(b"{}").text());
    assert!(key.public().verifies(&request(b"{}").text(), &signature));
    assert!(!key.public().verifies(&request(b"{ }").text(), &signature));
    assert!(
        !Key::new()
            .public()
            .verifies(&request(b"{}").text(), &signature)
    );
    let other_hub = Request {
        hub: Uuid::from_u128(9),
        ..request(b"{}")
    };
    assert!(!key.public().verifies(&other_hub.text(), &signature));
}

#[test]
fn w7_the_signed_text_is_the_seven_lines_of_k10_section_15_5() {
    let text = String::from_utf8(request(b"{}").text()).unwrap();
    assert_eq!(
        text,
        "anima-work-signature-v1\n00000000-0000-0000-0000-000000000001\nPOST /work/v1/secret\n\
         00000000-0000-0000-0000-000000000002\n2026-12-05T10:00:10Z\nAAAAAAAAAAAAAAAAAAAAAA\n\
         44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
    );
    let artifact = Request {
        subject: Subject::Artifact(["j", "1", "10", "a", "m"]),
        ..request(b"")
    };
    let text = String::from_utf8(artifact.text()).unwrap();
    assert!(text.ends_with("\nj 1 10 a m"));
}

#[test]
fn w7_a_key_has_one_spelling_and_a_43_character_identifier() {
    let public = Key::new().public();
    assert_eq!(PublicKey::decode(&public.encode()), Some(public.clone()));
    assert_eq!(public.id().as_str().len(), 43);
    assert_eq!(KeyId::parse(public.id().as_str()), Some(public.id()));
    assert!(PublicKey::from_der(&public.der()[1..]).is_none());
    let mut compressed = public.der().to_vec();
    compressed[26] = 0x02;
    assert!(PublicKey::from_der(&compressed).is_none());
    assert!(KeyId::parse("short").is_none());
}

#[test]
fn w7_the_header_reads_back_only_in_its_one_form() {
    let key = Key::new();
    let header = Header::new(
        key.public().id(),
        Utc.with_ymd_and_hms(2026, 12, 5, 10, 0, 10).unwrap(),
        [7; 16],
        key.sign(b"x"),
    );
    let text = header.render();
    let back = Header::parse(&text).expect("its own form");
    assert_eq!(back.key, header.key);
    assert_eq!(back.time, header.time);
    assert_eq!(back.nonce, header.nonce);
    assert_eq!(back.signature.encode(), header.signature.encode());
    assert!(Header::parse(&text.replace("; ", ";")).is_none());
    assert!(Header::parse(&text.replace("v1", "v2")).is_none());
    assert!(Header::parse(&format!("{text}; extra=1")).is_none());
    assert!(Header::parse(&text.replace(&header.nonce, "AAAA")).is_none());
}

#[test]
fn w7_each_proof_names_what_it_binds() {
    let device = Uuid::from_u128(2);
    let hub = Uuid::from_u128(1);
    let add = Proof::Add { device, hub }.text();
    let renew = Proof::Renew { device, hub }.text();
    assert_ne!(add, renew);
    assert_eq!(
        Proof::Enrol {
            code: "anima_enrol_x"
        }
        .text(),
        b"anima-device-key-v1 enrol\nanima_enrol_x"
    );
    assert!(String::from_utf8(add).unwrap().ends_with(&hub.to_string()));
}
