//! The new code for each approval outside a browser, and the end of guessing one.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::yard::{Yard, paperless, text};
use crate::link::control::{code, data, written};

/// Two proposals that wait.
async fn two(yard: &Yard) -> (Value, Value) {
    let account = yard.account().await;
    let first = yard.prepared(&account, paperless()).await;
    let mut other = paperless();
    other["name"] = json!("notes.example.com");
    (first, yard.prepared(&account, other).await)
}

fn asks(answer: &Value) {
    assert_eq!(code(answer), "VALIDATION", "{answer}");
    let field = &answer["errors"][0]["extensions"]["fields"][0]["field"];
    assert_eq!(field, "totpCode", "{answer}");
}

/// A code that is not the code of now nor of the steps beside it.
fn wrong(yard: &Yard) -> String {
    let right: u32 = yard.totp_code().parse().unwrap();
    let near = |code: u32| yard.near_codes().contains(&format!("{code:06}"));
    let other = (1..).map(|add| (right + add) % 1_000_000);
    format!("{:06}", other.into_iter().find(|one| !near(*one)).unwrap())
}

/// A new sign-in of the command, made with the sign-in of the app.
async fn command(yard: &Yard) -> String {
    let query = "mutation { issueCommandLineToken(computer: \"studio\") { token } }";
    let made = data(&yard.hub, &yard.token, query, json!({})).await;
    text(&made["issueCommandLineToken"]["token"])
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_sign_in_that_a_program_can_use_needs_a_new_code_for_each_change(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, second) = two(&yard).await;
    let signed_in_with = yard.totp_code();
    asks(&yard.approve_by_command(&first, Some(&signed_in_with)).await);
    asks(&yard.approve_by_command(&first, None).await);
    yard.later(1);
    let now = yard.totp_code();
    let done = yard.approve_by_command(&first, Some(&now)).await;
    let state = &done["data"]["approveDnsChange"]["state"];
    assert_eq!(state, "DONE", "{done}");
    asks(&yard.approve_by_command(&second, None).await);
    asks(&yard.approve_by_command(&second, Some(&now)).await);
    assert_eq!(yard.cloudflare.state().writes.len(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_one_code_approves_one_of_two_changes_at_the_same_time(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, second) = two(&yard).await;
    yard.later(1);
    let now = yard.totp_code();
    let (one, two) = tokio::join!(
        yard.approve_by_command(&first, Some(&now)),
        yard.approve_by_command(&second, Some(&now))
    );
    let done = [&one, &two]
        .iter()
        .filter(|one| one["errors"].is_null())
        .count();
    assert_eq!(done, 1, "{one} {two}");
    assert_eq!(yard.cloudflare.state().writes.len(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_five_wrong_codes_of_any_sign_ins_take_no_code_for_an_hour(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, second) = two(&yard).await;
    yard.later(1);
    let guess = wrong(&yard);
    let one = command(&yard).await;
    for _ in 0..4 {
        asks(&yard.approve_with(&one, &first, Some(&guess)).await);
    }
    let next = command(&yard).await;
    asks(&yard.approve_with(&next, &first, Some(&guess)).await);
    let right = yard.totp_code();
    for sign_in in [&next, &yard.token] {
        let closed = yard.approve_with(sign_in, &first, Some(&right)).await;
        assert_eq!(code(&closed), "CONFLICT", "{closed}");
    }
    assert_eq!(yard.cloudflare.state().writes.len(), 0);
    assert!(
        written(&pool)
            .await
            .contains("cannot approve with a code for an hour")
    );
    assert_eq!(yard.approved(&first).await["state"], "DONE", "a browser");

    yard.later(61);
    let account = &data(&yard.hub, &yard.token, "{ dnsAccounts { id } }", json!({})).await;
    let mut again = paperless();
    again["name"] = second["after"]["name"].clone();
    let again = yard
        .prepared(&text(&account["dnsAccounts"][0]["id"]), again)
        .await;
    let done = yard
        .approve_by_command(&again, Some(&yard.totp_code()))
        .await;
    assert_eq!(done["data"]["approveDnsChange"]["state"], "DONE", "{done}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_guesses_in_one_request_end_with_the_fifth(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, _) = two(&yard).await;
    yard.later(1);
    let (guess, right) = (wrong(&yard), yard.totp_code());
    let alias = |(number, code): (usize, &String)| {
        let (id, digest) = (&first["id"], &first["digest"]);
        format!(
            "a{number}: approveDnsChange(input: {{ id: {id}, digest: {digest}, totpCode: \"{code}\" }}) {{ id }} "
        )
    };
    let codes = [&guess, &guess, &guess, &guess, &guess, &right];
    let all: String = codes.into_iter().enumerate().map(alias).collect();
    let answer = yard.ask(&format!("mutation {{ {all} }}"), json!({})).await;
    assert!(answer["errors"].is_array(), "{answer}");
    assert_eq!(yard.cloudflare.state().writes.len(), 0, "{answer}");
    let me = yard.ask("{ me { username } }", json!({})).await;
    assert_eq!(code(&me), "UNAUTHENTICATED", "{me}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_right_code_of_an_ended_sign_in_approves_nothing(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, _) = two(&yard).await;
    yard.later(1);
    let query = "mutation($i: ApproveDnsChangeInput!) { \
        logout approveDnsChange(input: $i) { id } }";
    let input = json!({
        "id": first["id"], "digest": first["digest"], "totpCode": yard.totp_code(),
    });
    let answer = yard.ask(query, json!({ "i": input })).await;
    assert_eq!(code(&answer), "UNAUTHENTICATED", "{answer}");
    assert_eq!(yard.cloudflare.state().writes.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_change_that_cannot_be_written_spends_no_code(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, _) = two(&yard).await;
    yard.later(1);
    let now = yard.totp_code();
    let mut other = first.clone();
    other["digest"] = json!("0".repeat(64));
    let refused = yard.approve_by_command(&other, Some(&now)).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    let done = yard.approve_by_command(&first, Some(&now)).await;
    assert_eq!(done["data"]["approveDnsChange"]["state"], "DONE", "{done}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_the_code_of_an_approval_reveals_no_sealed_record(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, _) = two(&yard).await;
    let owner = "passport:0190a000-0000-7000-8000-00000000bbbb";
    let store = "mutation($i: SealedRecordInput!) { storeSealedRecord(input: $i) { id } }";
    let key = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=";
    let input =
        json!({ "owner": owner, "extension": "documents", "sealed": "c2VhbGVk", "keyId": key });
    data(&yard.hub, &yard.token, store, json!({ "i": input })).await;
    yard.later(6);
    let done = yard
        .approve_by_command(&first, Some(&yard.totp_code()))
        .await;
    assert!(done["errors"].is_null(), "{done}");
    let reveal = "mutation($o: String!) { recordReveal(owner: $o) }";
    let refused = yard.ask(reveal, json!({ "o": owner })).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_only_a_browser_session_approves_without_a_second_factor(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let (first, _) = two(&yard).await;
    sqlx::query("update access.operators set totp_secret_enc = null, totp_last_step = null")
        .execute(&pool)
        .await
        .unwrap();
    let refused = yard.approve_by_command(&first, None).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    assert_eq!(yard.approved(&first).await["state"], "DONE");
}
