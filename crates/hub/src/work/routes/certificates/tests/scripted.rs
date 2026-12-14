//! A scripted ACME authority on this computer (RFC 8555), for the tests of the real authority: it
//! walks one order of one name, keeps the request of the certificate it receives and issues a
//! leaf for its key, signed by an authority of its own, or a leaf of a different key.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use x509_parser::prelude::FromDer as _;

use super::server::{Seen, Server, reply, serve};
use crate::{
    clock::FixedClock, fleet::credentials::test_vault,
    work::routes::certificates::authority::HttpAuthority,
};

pub(super) const TOKEN: &str = "evaGxfADs6pSRb2LAv9IZf17Dt3juxGJ-PCt92wr-oA";
pub(super) const NAME: &str = "photos.example.com";

/// What the scripted authority does differently in one test, and what it saw.
#[derive(Default)]
pub(super) struct Script {
    pub bad_nonce_once: AtomicBool,
    pub refuse_accounts: bool,
    pub foreign_authorization: bool,
    /// Issues a leaf of a key of its own, not of the request.
    pub foreign_leaf: bool,
    pub finalised: AtomicBool,
    pub nonces: AtomicUsize,
    /// The request of the certificate, in DER, as `/finalize/1` received it.
    pub request: Mutex<Option<Vec<u8>>>,
    /// The chain that `/cert/1` gave last.
    pub served: Mutex<String>,
}

/// The public key of a request, for rcgen to sign.
struct RequestKey(Vec<u8>);

impl rcgen::PublicKeyData for RequestKey {
    fn der_bytes(&self) -> &[u8] {
        &self.0
    }

    fn algorithm(&self) -> &'static rcgen::SignatureAlgorithm {
        &rcgen::PKCS_ECDSA_P256_SHA256
    }
}

/// The request of the certificate in the payload of a signed request to `/finalize/1`.
fn request_of(seen: &Seen) -> Option<Vec<u8>> {
    let body: Value = serde_json::from_slice(&seen.body).ok()?;
    let payload = URL_SAFE_NO_PAD.decode(body["payload"].as_str()?).ok()?;
    let payload: Value = serde_json::from_slice(&payload).ok()?;
    URL_SAFE_NO_PAD.decode(payload["csr"].as_str()?).ok()
}

/// The chain for the request: a leaf for its key, signed by a new authority; or, for
/// `foreign_leaf`, a leaf of a key of its own.
fn chain(script: &Script) -> String {
    let params = rcgen::CertificateParams::new(vec![NAME.to_owned()]).unwrap();
    let request = script.request.lock().unwrap().clone().unwrap_or_default();
    let parsed = x509_parser::certification_request::X509CertificationRequest::from_der(&request);
    match parsed {
        Ok((_, parsed)) if !script.foreign_leaf => {
            let key = parsed
                .certification_request_info
                .subject_pki
                .subject_public_key
                .data;
            let authority_key = rcgen::KeyPair::generate().unwrap();
            let mut authority = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
            authority.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
            let issuer = rcgen::Issuer::new(authority, authority_key);
            params
                .signed_by(&RequestKey(key.to_vec()), &issuer)
                .unwrap()
                .pem()
        }
        _ => params
            .self_signed(&rcgen::KeyPair::generate().unwrap())
            .unwrap()
            .pem(),
    }
}

fn json(status: &str, headers: &[(&str, &str)], body: &str) -> Vec<u8> {
    let mut all = vec![("Content-Type", "application/json")];
    all.extend_from_slice(headers);
    reply(status, &all, body.as_bytes())
}

/// The body of the one order, at its state now.
fn order_body(script: &Script, port: u16) -> String {
    let at = |path: &str| format!("https://localhost:{port}{path}");
    let status = if script.finalised.load(Ordering::SeqCst) {
        "valid"
    } else {
        "ready"
    };
    let authorization = if script.foreign_authorization {
        "https://evil.test/authz/1".to_owned()
    } else {
        at("/authz/1")
    };
    format!(
        r#"{{"status":"{status}","authorizations":["{authorization}"],"finalize":"{}","certificate":"{}"}}"#,
        at("/finalize/1"),
        at("/cert/1")
    )
}

/// The directory and the authorization of the scripted authority.
fn fixed_body(path: &str, port: u16) -> String {
    let at = |path: &str| format!("https://localhost:{port}{path}");
    if path == "/directory" {
        format!(
            r#"{{"newNonce":"{}","newAccount":"{}","newOrder":"{}"}}"#,
            at("/nonce"),
            at("/new-account"),
            at("/new-order")
        )
    } else {
        format!(
            r#"{{"status":"pending","challenges":[{{"type":"dns-01","url":"{}","token":"{TOKEN}"}}]}}"#,
            at("/chall/1")
        )
    }
}

/// The answer of the scripted authority to one request.
fn answer(script: &Script, seen: &Seen, port: u16) -> Vec<u8> {
    let at = |path: &str| format!("https://localhost:{port}{path}");
    let nonce = format!("nonce-{}", script.nonces.fetch_add(1, Ordering::SeqCst));
    let with_nonce = [("Replay-Nonce", nonce.as_str())];
    let order = order_body(script, port);
    match seen.path.as_str() {
        // As at a real authority, the directory gives no nonce: the first one comes from newNonce.
        "/directory" => json("200 OK", &[], &fixed_body(&seen.path, port)),
        "/authz/1" => json("200 OK", &with_nonce, &fixed_body(&seen.path, port)),
        "/nonce" => reply("200 OK", &with_nonce, b""),
        "/new-account" if script.bad_nonce_once.swap(false, Ordering::SeqCst) => json(
            "400 Bad Request",
            &with_nonce,
            r#"{"type":"urn:ietf:params:acme:error:badNonce"}"#,
        ),
        "/new-account" if script.refuse_accounts => {
            json("500 Internal Server Error", &with_nonce, "{}")
        }
        "/new-account" => json(
            "201 Created",
            &[with_nonce[0], ("Location", &at("/acct/1"))],
            "{}",
        ),
        "/new-order" => json(
            "201 Created",
            &[with_nonce[0], ("Location", &at("/order/1"))],
            &order,
        ),
        "/chall/1" | "/order/1" => json("200 OK", &with_nonce, &order),
        "/finalize/1" => {
            *script.request.lock().unwrap() = request_of(seen);
            script.finalised.store(true, Ordering::SeqCst);
            json("200 OK", &with_nonce, &order)
        }
        "/cert/1" => {
            let chain = chain(script);
            script.served.lock().unwrap().clone_from(&chain);
            reply(
                "200 OK",
                &[
                    with_nonce[0],
                    ("Content-Type", "application/pem-certificate-chain"),
                ],
                chain.as_bytes(),
            )
        }
        _ => reply("404 Not Found", &with_nonce, b""),
    }
}

pub(super) async fn authority_server(script: Script) -> (Server, Arc<Script>) {
    let script = Arc::new(script);
    let kept = Arc::clone(&script);
    let server = serve(move |seen, port| answer(&kept, seen, port)).await;
    (server, script)
}

pub(super) fn authority(server: &Server, pool: &PgPool, at: DateTime<Utc>) -> HttpAuthority {
    let clock = Arc::new(FixedClock(at));
    HttpAuthority::with_egress(
        server.url("/directory"),
        (pool.clone(), test_vault()),
        clock,
        server.egress(),
    )
}

pub(super) fn protected(seen: &Seen) -> Value {
    let body: Value = serde_json::from_slice(&seen.body).unwrap();
    let part = URL_SAFE_NO_PAD
        .decode(body["protected"].as_str().unwrap())
        .unwrap();
    serde_json::from_slice(&part).unwrap()
}

pub(super) fn paths(server: &Server) -> Vec<String> {
    server.seen().into_iter().map(|seen| seen.path).collect()
}
