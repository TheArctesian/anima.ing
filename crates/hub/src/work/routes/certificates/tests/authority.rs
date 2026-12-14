//! The real authority against a scripted ACME server on this computer (RFC 8555): the order of
//! the requests, one fresh nonce for each, the account registered once and kept sealed, the limit
//! of one registration each hour, an address of the authority on a different host refused, the
//! request of the certificate with the name only in its alternative names, and a leaf of a key
//! that is not the key of the request refused.

use std::sync::{Arc, atomic::AtomicBool};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::TimeDelta;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use sqlx::PgPool;
use x509_parser::{extensions::ParsedExtension, prelude::FromDer as _};

use super::{
    fakes::{FakeZone, acme},
    scripted::{NAME, Script, TOKEN, authority, authority_server, paths, protected},
    server::{Seen, Server},
};
use crate::work::routes::{
    certificates::{
        IssueError, Issuer,
        dns01::{RecordId, txt_value},
        removals::{PendingRemovals, StoredRemovals},
    },
    tests::support::{FakeDns, name, now},
};

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn host_038_the_flow_issues_through_the_real_authority_with_one_fresh_nonce_each(
    pool: PgPool,
) {
    let script = Script {
        bad_nonce_once: AtomicBool::new(true),
        ..Script::default()
    };
    let (server, script) = authority_server(script).await;
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let issuer = acme(authority(&server, &pool, now()), &zone);
    let issued = issuer.issue(&name(NAME)).await.unwrap();
    assert_eq!(issued.chain_pem, *script.served.lock().unwrap());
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
    let (server, _) = authority_server(script).await;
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
    let (server, _) = authority_server(script).await;
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let result = acme(authority(&server, &pool, now()), &zone)
        .issue(&name(NAME))
        .await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    assert!(!paths(&server).contains(&"/authz/1".to_owned()));
    assert_eq!(zone.written(), Vec::<(String, String)>::new());
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn host_038_the_request_of_the_certificate_names_the_name_only_in_its_alternative_names(
    pool: PgPool,
) {
    let (server, script) = authority_server(Script::default()).await;
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    acme(authority(&server, &pool, now()), &zone)
        .issue(&name(NAME))
        .await
        .unwrap();
    let request = script.request.lock().unwrap().clone().unwrap();
    let (_, request) =
        x509_parser::certification_request::X509CertificationRequest::from_der(&request).unwrap();
    assert_eq!(
        request.certification_request_info.subject.iter().count(),
        0,
        "no common name that is not in the order"
    );
    let names: Vec<String> = request
        .requested_extensions()
        .unwrap()
        .filter_map(|extension| match extension {
            ParsedExtension::SubjectAlternativeName(names) => Some(names),
            _ => None,
        })
        .flat_map(|names| names.general_names.iter().map(ToString::to_string))
        .collect();
    assert_eq!(names, [format!("DNSName({NAME})")]);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn host_038_a_leaf_of_a_different_key_is_refused_and_the_record_removed(pool: PgPool) {
    let script = Script {
        foreign_leaf: true,
        ..Script::default()
    };
    let (server, _) = authority_server(script).await;
    let zone = FakeZone::new(&Arc::new(FakeDns::default()));
    let result = acme(authority(&server, &pool, now()), &zone)
        .issue(&name(NAME))
        .await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    assert!(paths(&server).contains(&"/cert/1".to_owned()));
    assert_eq!(zone.removed().len(), 1);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn host_038_the_records_that_wait_for_removal_are_kept_in_the_database(pool: PgPool) {
    let stored = |zone: &str| StoredRemovals {
        db: pool.clone(),
        zone: zone.to_owned(),
    };
    let (first, second) = (
        RecordId::parse("00000000000000000000000000000001").unwrap(),
        RecordId::parse("00000000000000000000000000000002").unwrap(),
    );
    let removals = stored("example.com");
    removals.keep(&first).await.unwrap();
    removals.keep(&second).await.unwrap();
    removals.keep(&first).await.unwrap();
    stored("other.example.net").keep(&first).await.unwrap();

    // A new run of the hub reads the same rows.
    let after_restart = stored("example.com");
    let waiting = after_restart.waiting().await.unwrap();
    assert_eq!(waiting.len(), 2);
    assert!(waiting.contains(&first) && waiting.contains(&second));
    after_restart.forget(&first).await.unwrap();
    assert_eq!(after_restart.waiting().await.unwrap(), [second]);
    assert_eq!(
        stored("other.example.net").waiting().await.unwrap().len(),
        1,
        "each zone keeps its own"
    );
}
