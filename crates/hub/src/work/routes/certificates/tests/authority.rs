//! The real authority against a scripted ACME server on this computer (RFC 8555): the order of
//! the requests, one fresh nonce for each, the account registered once and kept sealed, the limit
//! of one registration each hour, and an address of the authority on a different host refused.

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use sqlx::PgPool;

use super::{
    fakes::{FakeZone, acme},
    server::{Seen, Server, reply, serve},
};
use crate::{
    clock::FixedClock,
    fleet::credentials::test_vault,
    work::routes::{
        certificates::{IssueError, Issuer, authority::HttpAuthority, dns01::txt_value},
        tests::support::{FakeDns, name, now},
    },
};

const TOKEN: &str = "evaGxfADs6pSRb2LAv9IZf17Dt3juxGJ-PCt92wr-oA";
const NAME: &str = "photos.example.com";

/// What the scripted authority does differently in one test.
#[derive(Default)]
struct Script {
    bad_nonce_once: AtomicBool,
    refuse_accounts: bool,
    foreign_authorization: bool,
    finalised: AtomicBool,
    nonces: AtomicUsize,
}

fn chain() -> String {
    let key = rcgen::KeyPair::generate().unwrap();
    let params = rcgen::CertificateParams::new(vec![NAME.to_owned()]).unwrap();
    params.self_signed(&key).unwrap().pem()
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
fn answer(script: &Script, seen: &Seen, port: u16, chain: &str) -> Vec<u8> {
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
            script.finalised.store(true, Ordering::SeqCst);
            json("200 OK", &with_nonce, &order)
        }
        "/cert/1" => reply(
            "200 OK",
            &[
                with_nonce[0],
                ("Content-Type", "application/pem-certificate-chain"),
            ],
            chain.as_bytes(),
        ),
        _ => reply("404 Not Found", &with_nonce, b""),
    }
}

async fn authority_server(script: Script) -> (Server, Arc<Script>, String) {
    let (script, chain) = (Arc::new(script), chain());
    let (kept, pem) = (Arc::clone(&script), chain.clone());
    let server = serve(move |seen, port| answer(&kept, seen, port, &pem)).await;
    (server, script, chain)
}

fn authority(server: &Server, pool: &PgPool, at: DateTime<Utc>) -> HttpAuthority {
    let clock = Arc::new(FixedClock(at));
    HttpAuthority::with_egress(
        server.url("/directory"),
        (pool.clone(), test_vault()),
        clock,
        server.egress(),
    )
}

fn protected(seen: &Seen) -> Value {
    let body: Value = serde_json::from_slice(&seen.body).unwrap();
    let part = URL_SAFE_NO_PAD
        .decode(body["protected"].as_str().unwrap())
        .unwrap();
    serde_json::from_slice(&part).unwrap()
}

fn paths(server: &Server) -> Vec<String> {
    server.seen().into_iter().map(|seen| seen.path).collect()
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn host_038_the_flow_issues_through_the_real_authority_with_one_fresh_nonce_each(
    pool: PgPool,
) {
    let script = Script {
        bad_nonce_once: AtomicBool::new(true),
        ..Script::default()
    };
    let (server, _, chain) = authority_server(script).await;
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let issuer = acme(authority(&server, &pool, now()), &zone);
    let issued = issuer.issue(&name(NAME)).await.unwrap();
    assert_eq!(issued.chain_pem, chain);
    assert!(issued.not_after > now());
    assert_eq!(
        paths(&server),
        [
            "/directory",
            "/nonce",
            "/new-account",
            "/new-account",
            "/new-order",
            "/authz/1",
            "/chall/1",
            "/order/1",
            "/finalize/1",
            "/order/1",
            "/order/1",
            "/cert/1",
        ]
    );

    let posts: Vec<Seen> = server
        .seen()
        .into_iter()
        .filter(|seen| seen.method == "POST")
        .collect();
    let nonces: Vec<Value> = posts
        .iter()
        .map(|seen| protected(seen)["nonce"].clone())
        .collect();
    let unique: std::collections::HashSet<String> =
        nonces.iter().map(ToString::to_string).collect();
    assert_eq!(unique.len(), nonces.len(), "each nonce is used once");
    let jwk = &protected(&posts[1])["jwk"];
    let kid = &protected(&posts[2])["kid"];
    assert_eq!(
        kid,
        &Value::from(format!("https://localhost:{}/acct/1", server.port))
    );
    let thumbprint = URL_SAFE_NO_PAD.encode(Sha256::digest(jwk.to_string().as_bytes()));
    let value = txt_value(&format!("{TOKEN}.{thumbprint}"));
    assert_eq!(zone.written(), [(format!("_acme-challenge.{NAME}"), value)]);
    assert_eq!(zone.removed().len(), 1);

    let (url,): (Option<String>,) = sqlx::query_as("SELECT account_url FROM routes.acme_account")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        url,
        Some(format!("https://localhost:{}/acct/1", server.port))
    );

    let again = acme(authority(&server, &pool, now()), &zone);
    again.issue(&name(NAME)).await.unwrap();
    let registrations = paths(&server)
        .iter()
        .filter(|path| *path == "/new-account")
        .count();
    assert_eq!(registrations, 2, "a new run of the hub keeps its account");
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn host_038_the_hub_registers_its_account_at_most_once_each_hour(pool: PgPool) {
    let script = Script {
        refuse_accounts: true,
        ..Script::default()
    };
    let (server, _, _) = authority_server(script).await;
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let first = acme(authority(&server, &pool, now()), &zone)
        .issue(&name(NAME))
        .await;
    assert!(matches!(first, Err(IssueError::Unavailable)));
    let soon = acme(
        authority(&server, &pool, now() + TimeDelta::minutes(59)),
        &zone,
    );
    assert!(matches!(
        soon.issue(&name(NAME)).await,
        Err(IssueError::AccountWaits)
    ));
    let count = |server: &Server| {
        paths(server)
            .iter()
            .filter(|path| *path == "/new-account")
            .count()
    };
    assert_eq!(count(&server), 1);
    let later = acme(
        authority(&server, &pool, now() + TimeDelta::hours(1)),
        &zone,
    );
    assert!(matches!(
        later.issue(&name(NAME)).await,
        Err(IssueError::Unavailable)
    ));
    assert_eq!(count(&server), 2);
    assert_eq!(
        zone.written(),
        Vec::<(String, String)>::new(),
        "no record without an account"
    );
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn host_038_an_address_of_the_authority_on_a_different_host_is_refused(pool: PgPool) {
    let script = Script {
        foreign_authorization: true,
        ..Script::default()
    };
    let (server, _, _) = authority_server(script).await;
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let result = acme(authority(&server, &pool, now()), &zone)
        .issue(&name(NAME))
        .await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    assert!(!paths(&server).contains(&"/authz/1".to_owned()));
    assert_eq!(zone.written(), Vec::<(String, String)>::new());
}
