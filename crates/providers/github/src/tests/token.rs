use chrono::{TimeZone as _, Utc};
use source_exchange::{Acquisition, Minting};

use super::*;

fn app_key() -> source_exchange::AppKey {
    let Acquisition::TokenPull(Minting::AppKey(key)) = DECLARATION.acquisition else {
        panic!("GitHub is a token pull with an App key");
    };
    key
}

#[test]
fn src_002_the_installation_token_is_minted_with_a_post_to_the_installation() {
    assert_eq!(
        (app_key().mint_path)("4321"),
        "/app/installations/4321/access_tokens"
    );
}

#[test]
fn src_002_the_mint_reply_gives_the_token_and_its_expiry() {
    let minted = (app_key().parse_minted)(&fixture("installation_token.json"))
        .ok()
        .unwrap();

    assert_eq!(minted.token, "ghs_exampleexampleexampleexampleexample");
    assert_eq!(
        minted.expires_at,
        Utc.with_ymd_and_hms(2026, 11, 13, 16, 42, 0).unwrap()
    );
}

#[test]
fn src_002_an_unreadable_mint_reply_never_quotes_the_reply() {
    let body = br#"{"token":"ghs_secret_value","expires_at":"not a date"}"#;

    let Err(problem) = (app_key().parse_minted)(body) else {
        panic!("the reply is not valid");
    };

    assert_eq!(problem.code, "token_unreadable");
    assert!(!problem.message.contains("ghs_secret_value"));
    assert!(!problem.subject.contains("ghs_secret_value"));
}

fn scope_reply(contents: &str, metadata: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "token": "ghs_writetokenwritetoken",
        "expires_at": "2026-12-08T13:00:00Z",
        "repository_selection": "selected",
        "repositories": [{"id": 42}],
        "permissions": {"contents": contents, "metadata": metadata},
    }))
    .unwrap()
}

#[test]
fn th193_od_thr158_a_run_asks_contents_write_and_metadata_read_for_one_repository() {
    let repository = std::num::NonZeroU64::new(42).unwrap();
    let asked = serde_json::to_value(CheckoutScope::writing(repository).request()).unwrap();
    assert_eq!(
        asked,
        serde_json::json!({
            "repository_ids": [42],
            "permissions": {"contents": "write", "metadata": "read"},
        })
    );
    let read = serde_json::to_value(CheckoutScope::new(repository).request()).unwrap();
    assert_eq!(read["permissions"], serde_json::json!({"contents": "read"}));
}

#[test]
fn th193_od_thr158_a_write_token_passes_only_with_the_scope_that_it_asked() {
    let repository = std::num::NonZeroU64::new(42).unwrap();
    let writing = CheckoutScope::writing(repository);
    let body = scope_reply("write", "read");
    assert!(writing.read(&body).unwrap().expires_at.is_some());
    let reading = scope_reply("read", "read");
    assert!(writing.read(&reading).unwrap().expires_at.is_none());
    let wider = scope_reply("write", "write");
    assert!(writing.read(&wider).unwrap().expires_at.is_none());
    assert!(
        CheckoutScope::new(repository)
            .read(&body)
            .unwrap()
            .expires_at
            .is_none(),
        "a read checkout refuses a token that can write"
    );
}
