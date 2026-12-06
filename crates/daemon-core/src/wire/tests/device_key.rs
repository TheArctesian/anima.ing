//! K8 Section 12: the key of a device in the messages.

use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair as _},
};
use serde_json::{Value, json};

use super::device;
use crate::device_key::{Proof, PublicKey, Signature};
use crate::wire::{
    DeviceKeyRequest, DeviceKeyState, EnrolRequest, Enrolled, KeyAlgorithm, KeyKind, KeyOffer,
    KeyState, PushAccepted, RefusalCode, RenewRequest,
};

fn offer(proof: &Proof<'_>) -> KeyOffer {
    let random = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random).unwrap();
    let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &random)
        .unwrap();
    let signed = pair.sign(&random, &proof.text()).unwrap();
    KeyOffer {
        algorithm: KeyAlgorithm::Es256,
        public: PublicKey::from_point(pair.public_key().as_ref()).unwrap(),
        kind: KeyKind::File,
        proof: Signature(signed.as_ref().try_into().unwrap()),
    }
}

#[test]
fn k8_12_an_enrol_request_with_a_key_round_trips_and_proves_the_code() {
    let code = "anima_enrol_AAECAwQFBgcICQoLDA0ODw";
    let key = offer(&Proof::Enrol { code });
    let body = json!({ "code": code, "key": key });
    assert_eq!(body["key"]["algorithm"], "ES256");
    assert_eq!(body["key"]["kind"], "file");
    let read: EnrolRequest = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), body);
    let read = read.key.unwrap();
    assert!(read.proves(&Proof::Enrol { code }));
    assert!(!read.proves(&Proof::Enrol {
        code: "anima_enrol_other"
    }));
}

#[test]
fn k8_12_a_key_of_another_algorithm_or_form_is_malformed() {
    let key = serde_json::to_value(offer(&Proof::Enrol { code: "x" })).unwrap();
    for (member, value) in [
        ("algorithm", json!("ES384")),
        ("kind", json!("tpm")),
        ("public", json!("AAAA")),
        ("proof", json!("AAAA")),
    ] {
        let mut changed = key.clone();
        changed[member] = value;
        let body = json!({ "device": device(), "key": changed });
        assert!(
            serde_json::from_value::<DeviceKeyRequest>(body).is_err(),
            "{member}"
        );
    }
}

#[test]
fn k8_12_the_device_key_route_and_its_answer_round_trip() {
    let hub = device();
    let key = offer(&Proof::Add {
        device: device(),
        hub,
    });
    let body = DeviceKeyRequest {
        device: device(),
        key,
    };
    let text = serde_json::to_value(&body).unwrap();
    assert_eq!(
        serde_json::from_value::<DeviceKeyRequest>(text).unwrap(),
        body
    );
    let answer: DeviceKeyState =
        serde_json::from_value(json!({ "hub": hub, "state": "waiting" })).unwrap();
    assert_eq!(answer.state, KeyState::Waiting);
    assert_eq!(serde_json::to_value(answer).unwrap()["state"], "waiting");
}

#[test]
fn k8_12_the_renewal_carries_the_next_key_and_stays_empty_without_one() {
    assert_eq!(
        serde_json::to_value(RenewRequest::default()).unwrap(),
        json!({})
    );
    let key = offer(&Proof::Renew {
        device: device(),
        hub: device(),
    });
    let body = RenewRequest { key: Some(key) };
    let text = serde_json::to_value(&body).unwrap();
    assert_eq!(serde_json::from_value::<RenewRequest>(text).unwrap(), body);
}

#[test]
fn k8_12_enrolled_names_the_hub_and_reads_without_it() {
    let mut body: Value = serde_json::from_str(include_str!("k8/enrolled.json")).unwrap();
    assert_eq!(
        serde_json::from_value::<Enrolled>(body.clone())
            .unwrap()
            .hub,
        None
    );
    body["hub"] = json!(device());
    let read: Enrolled = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(read.hub, Some(device()));
    assert_eq!(serde_json::to_value(&read).unwrap(), body);
}

#[test]
fn k8_12_accepted_asks_for_a_rotation_only_when_it_is_true() {
    assert_eq!(
        serde_json::to_value(PushAccepted::default()).unwrap(),
        json!({})
    );
    let read: PushAccepted = serde_json::from_value(json!({ "rotateKey": true })).unwrap();
    assert!(read.rotate_key);
    assert_eq!(
        serde_json::to_value(read).unwrap(),
        json!({ "rotateKey": true })
    );
}

#[test]
fn k8_12_signature_refused_is_401() {
    let code = RefusalCode::SignatureRefused;
    assert_eq!((code.as_str(), code.status()), ("SIGNATURE_REFUSED", 401));
    assert_eq!(
        serde_json::to_value(code).unwrap(),
        json!("SIGNATURE_REFUSED")
    );
}

#[test]
fn k8_12_accepted_gives_the_hub_only_when_it_has_it() {
    let read: PushAccepted = serde_json::from_value(json!({ "hub": device() })).unwrap();
    assert_eq!(read.hub, Some(device()));
    assert_eq!(
        serde_json::to_value(read).unwrap(),
        json!({ "hub": device() })
    );
}
