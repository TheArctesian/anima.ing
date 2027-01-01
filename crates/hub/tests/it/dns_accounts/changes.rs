use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloudflare::{Fault, TOKEN, record},
    yard::{Yard, paperless, text},
};
use crate::link::control::{code, written};

/// The ID of the record that Anima made for Paperless.
async fn made(yard: &Yard, account: &str) -> String {
    let change = yard.prepared(account, paperless()).await;
    let done = yard.approved(&change).await;
    assert_eq!(done["state"], "DONE", "{done}");
    text(
        &yard
            .cloudflare
            .record_named("paperless.example.com")
            .unwrap()["id"],
    )
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_nothing_is_written_before_the_approval_and_then_one_time(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    assert_eq!(change["state"], "WAITING");
    assert_eq!(change["after"]["value"], "203.0.113.20");
    assert_eq!(yard.cloudflare.state().writes.len(), 0);

    let mut other = change.clone();
    other["digest"] = json!("0".repeat(64));
    let refused = yard.approve(&other).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    assert_eq!(yard.cloudflare.state().writes.len(), 0);

    let (one, two) = tokio::join!(yard.approve(&change), yard.approve(&change));
    let refused = [&one, &two]
        .iter()
        .filter(|one| !one["errors"].is_null())
        .count();
    assert_eq!(refused, 1, "{one} {two}");
    let writes = yard.cloudflare.state().writes.clone();
    assert_eq!(writes.len(), 1);
    let sent = &writes[0].2;
    assert_eq!(sent["type"], "A");
    assert_eq!(sent["name"], "paperless.example.com");
    assert_eq!(sent["content"], "203.0.113.20");
    assert_eq!(sent["proxied"], false);
    assert_eq!(yard.change(&change).await["state"], "DONE");
    let audit = written(&pool).await;
    assert!(
        audit.contains("Approved a DNS change: create A paperless.example.com"),
        "{audit}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_name_that_changed_after_the_proposal_stops_the_write(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    let theirs = record(9, ("TXT", "paperless.example.com", "somebody else"));
    yard.cloudflare.state().records.push(theirs);
    let done = yard.approved(&change).await;
    assert_eq!(done["state"], "FAILED", "{done}");
    assert_eq!(yard.cloudflare.state().writes.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_an_approval_that_comes_too_late_writes_nothing(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    yard.later(30);
    assert_eq!(yard.change(&change).await["state"], "EXPIRED");
    let late = yard.approve(&change).await;
    assert_eq!(code(&late), "CONFLICT", "{late}");
    assert_eq!(yard.cloudflare.state().writes.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_the_list_holds_the_changes_that_a_person_can_still_approve(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let key = yard.key(&["DNS"]).await;
    let old = yard.prepared(&account, paperless()).await;
    yard.later(29);
    let mut wiki = paperless();
    wiki["name"] = json!("wiki.example.com");
    let asked = yard.prepare(&key, &account, wiki).await;
    let mine = yard.prepared(&account, paperless()).await;
    let program = text(&asked["data"]["prepareDnsChange"]["id"]);
    let mut wanted = vec![
        (text(&old["id"]), true),
        (program, false),
        (text(&mine["id"]), true),
    ];
    assert_eq!(yard.waiting(&yard.token).await, wanted);
    assert_eq!(yard.waiting(&key).await, wanted);

    let requests = yard.cloudflare.requests();
    yard.later(1);
    wanted.remove(0);
    assert_eq!(yard.waiting(&yard.token).await, wanted);
    assert_eq!(yard.cloudflare.requests(), requests, "asks no provider");
    yard.approved(&mine).await;
    wanted.pop();
    assert_eq!(yard.waiting(&yard.token).await, wanted);

    let blind = yard.key(&[]).await;
    let read = "{ dnsChanges { id } }";
    let refused = yard.hub.post(Some(&blind), read, json!({})).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_only_a_record_that_anima_made_is_replaced_or_removed(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let theirs = text(&yard.cloudflare.record_named("photos.example.com").unwrap()["id"]);
    for change in [
        json!({ "action": "REPLACE", "record": theirs, "value": "203.0.113.20" }),
        json!({ "action": "REMOVE", "record": theirs }),
        json!({ "action": "CREATE", "kind": "A", "name": "photos.example.com",
                "value": "203.0.113.20" }),
    ] {
        let refused = yard.prepare(&yard.token, &account, change).await;
        assert_eq!(code(&refused), "CONFLICT", "{refused}");
    }

    let ours = made(&yard, &account).await;
    let new = json!({ "action": "REPLACE", "record": ours, "value": "203.0.113.21" });
    let change = yard.prepared(&account, new).await;
    assert_eq!(change["before"]["value"], "203.0.113.20");
    assert_eq!(yard.approved(&change).await["state"], "DONE");
    let now = yard
        .cloudflare
        .record_named("paperless.example.com")
        .unwrap();
    assert_eq!(now["content"], "203.0.113.21");

    let gone = json!({ "action": "REMOVE", "record": ours });
    let change = yard.prepared(&account, gone).await;
    assert_eq!(yard.approved(&change).await["state"], "DONE");
    assert!(
        yard.cloudflare
            .record_named("paperless.example.com")
            .is_none()
    );
    assert_eq!(yard.cloudflare.state().records.len(), 2);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_lost_answer_is_looked_up_and_never_sent_again(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    for (fault, state, records) in [
        (Fault::LosesWrite, "FAILED", 2),
        (Fault::LosesAnswer, "DONE", 3),
    ] {
        let change = yard.prepared(&account, paperless()).await;
        yard.cloudflare.state().fault = Some(fault);
        assert_eq!(yard.approved(&change).await["state"], "UNKNOWN");
        yard.cloudflare.state().fault = None;
        yard.cloudflare.state().silent = false;
        let early = yard.change(&change).await;
        assert_eq!(early["state"], "UNKNOWN", "a write can still be on its way");
        yard.later(3);
        assert_eq!(yard.change(&change).await["state"], state);
        assert_eq!(yard.cloudflare.state().records.len(), records);
    }
    assert_eq!(yard.cloudflare.state().writes.len(), 1);
    let read = yard.records(&account).await;
    let ours: Vec<&Value> = read
        .iter()
        .filter(|one| one["madeByAnima"] == true)
        .collect();
    assert_eq!(ours.len(), 1, "{read:?}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_token_that_only_reads_changes_nothing_and_stays_connected(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    yard.cloudflare.state().fault = Some(Fault::ReadsOnly);
    let done = yard.approved(&change).await;
    assert_eq!(done["state"], "FAILED", "{done}");
    assert!(text(&done["fault"]).contains("permission"), "{done}");
    let listed = yard.ask("{ dnsAccounts { fault } }", json!({})).await;
    assert_eq!(listed["data"]["dnsAccounts"][0]["fault"], Value::Null);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_lost_answer_of_a_replace_and_of_a_removal_is_looked_up_too(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let ours = made(&yard, &account).await;
    for asked in [
        json!({ "action": "REPLACE", "record": ours, "value": "203.0.113.21" }),
        json!({ "action": "REMOVE", "record": ours }),
    ] {
        let change = yard.prepared(&account, asked).await;
        yard.cloudflare.state().fault = Some(Fault::LosesAnswer);
        assert_eq!(yard.approved(&change).await["state"], "UNKNOWN");
        yard.cloudflare.state().fault = None;
        yard.cloudflare.state().silent = false;
        yard.later(3);
        assert_eq!(yard.change(&change).await["state"], "DONE");
    }
    assert_eq!(yard.cloudflare.state().writes.len(), 3);
    assert_eq!(yard.cloudflare.state().records.len(), 2);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_copied_note_gives_anima_no_record_of_a_person(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    yard.cloudflare.state().fault = Some(Fault::LosesWrite);
    assert_eq!(yard.approved(&change).await["state"], "UNKNOWN");
    yard.cloudflare.state().fault = None;
    yard.cloudflare.state().silent = false;
    let id = text(&change["id"]);
    yard.cloudflare.state().records[1]["comment"] = json!(format!("Anima.ing {id}"));
    yard.later(3);
    assert_eq!(yard.change(&change).await["state"], "FAILED");
    let read = yard.records(&account).await;
    assert!(
        read.iter().all(|one| one["madeByAnima"] == false),
        "{read:?}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn log_007_a_refusal_that_repeats_the_token_shows_no_part_of_it(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    yard.cloudflare.state().fault = Some(Fault::RepeatsToken);
    let done = yard.approved(&change).await;
    assert_eq!(done["state"], "FAILED", "{done}");
    assert!(text(&done["fault"]).contains("xxx"), "{done}");
    let kept = done.to_string() + &written(&pool).await;
    assert!(!kept.contains(&TOKEN[..8]), "{kept}");
}
