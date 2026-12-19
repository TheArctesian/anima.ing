//! HOST-039, R-760: the Compose file of an application from a project repository,
//! applied by the commit that was read, with its follow mode and who may change it.

mod applied;
mod delivery;

use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::super::{Forge, forge, sha};
use super::file;
use crate::hub::start;

const PVE_01: &str = "0190a000-0000-7000-8002-000000000001";
const COMPOSE: &str =
    "services:\n  web:\n    image: example/web:1\n    environment:\n      VALUE: ${VALUE}\n";
const ENVIRONMENT: &str = "VALUE=synthetic-source-credential\n";
const QUEUE: &str = "mutation($input: ApplicationSourceInput!) { \
    queueApplicationApplyFromRepository(input: $input) { id applicationId deviceId state } }";
const SOURCE: &str = "query($id: ID!) { applicationSource(applicationId: $id) { applicationId \
    repository path branch commit follow pending held checkedAt problem } }";
const FOLLOW: &str = "mutation($id: ID!, $follow: ApplicationFollow!) { \
    setApplicationFollow(applicationId: $id, follow: $follow) { follow branch pending held } }";
const PENDING: &str = "mutation($id: ID!) { applyPendingSource(applicationId: $id) { id state } }";

fn commits(head: &str) -> Value {
    let person = json!({ "name": "octo", "date": "2030-05-01T10:00:00Z" });
    json!([{ "sha": head, "html_url": "https://github.com/octo/widgets/commit/x",
        "commit": { "message": "Deploy", "author": person, "committer": person },
        "author": null, "parents": [] }])
}

fn stage(forge: &Forge, head: &str, text: &str) {
    forge.ok("/commits", &commits(head));
    forge.ok(
        "/contents/deploy/compose.yaml",
        &file("deploy/compose.yaml", text.as_bytes()),
    );
}

async fn queue(forge: &Forge, git_ref: &str, follow: &str) -> Value {
    let input = json!({ "input": { "deviceId": PVE_01, "repository": forge.repository,
        "path": "deploy/compose.yaml", "ref": git_ref, "follow": follow,
        "environmentFile": ENVIRONMENT } });
    forge.kit.post(QUEUE, input).await
}

fn application(queued: &Value) -> String {
    queued["data"]["queueApplicationApplyFromRepository"]["applicationId"]
        .as_str()
        .unwrap_or_else(|| panic!("not queued: {queued}"))
        .to_owned()
}

async fn source(forge: &Forge, token: Option<&str>, id: &str) -> Value {
    let token = token.unwrap_or(&forge.kit.token);
    forge
        .kit
        .hub
        .post(Some(token), SOURCE, json!({ "id": id }))
        .await
}

fn file_reads(forge: &Forge) -> Vec<String> {
    forge.heard("/contents/deploy/compose.yaml")
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn host_039_a_branch_is_applied_by_the_commit_at_its_head_and_the_source_is_kept(
    pool: PgPool,
) {
    let forge = forge(&pool).await;
    stage(&forge, &sha(7), COMPOSE);
    let queued = queue(&forge, "main", "REVIEW").await;
    assert_eq!(
        queued["data"]["queueApplicationApplyFromRepository"]["state"], "queued",
        "{queued}"
    );
    assert_eq!(
        file_reads(&forge),
        [format!(
            "/repos/octo/widgets/contents/deploy/compose.yaml?ref={}",
            sha(7)
        )]
    );
    let id = application(&queued);
    let found = source(&forge, None, &id).await;
    assert_eq!(
        found["data"]["applicationSource"],
        json!({ "applicationId": id, "repository": forge.repository, "path": "deploy/compose.yaml",
            "branch": "main", "commit": sha(7), "follow": "REVIEW", "pending": null,
            "held": null, "checkedAt": null, "problem": null })
    );
    let stored: Vec<u8> = sqlx::query_scalar(
        "SELECT environment FROM projects.application_sources WHERE application_id = $1::uuid",
    )
    .bind(&id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let credential = b"synthetic-source-credential";
    assert!(
        !stored
            .windows(credential.len())
            .any(|part| part == credential)
    );
    assert!(!found.to_string().contains("synthetic-source-credential"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn host_039_a_commit_stays_pinned_and_following_needs_a_branch(pool: PgPool) {
    let forge = forge(&pool).await;
    stage(&forge, &sha(9), COMPOSE);
    let refused = queue(&forge, &sha(8), "AUTO").await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "VALIDATION",
        "{refused}"
    );
    let queued = queue(&forge, &sha(8).to_uppercase(), "PINNED").await;
    let id = application(&queued);
    assert!(
        forge.heard("/commits").is_empty(),
        "a commit needs no head read"
    );
    let found = source(&forge, None, &id).await;
    assert_eq!(found["data"]["applicationSource"]["commit"], sha(8));
    assert_eq!(found["data"]["applicationSource"]["branch"], Value::Null);
    let follow = forge
        .kit
        .post(FOLLOW, json!({ "id": id, "follow": "AUTO" }))
        .await;
    assert_eq!(
        follow["errors"][0]["extensions"]["code"], "CONFLICT",
        "{follow}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn host_039_a_pending_commit_is_applied_by_that_commit_only_when_one_waits(pool: PgPool) {
    let forge = forge(&pool).await;
    stage(&forge, &sha(7), COMPOSE);
    let id = application(&queue(&forge, "main", "REVIEW").await);
    let none = forge.kit.post(PENDING, json!({ "id": id })).await;
    assert_eq!(
        none["errors"][0]["extensions"]["code"], "CONFLICT",
        "{none}"
    );
    sqlx::query(
        "UPDATE projects.application_sources SET pending_sha = $2 WHERE application_id = $1::uuid",
    )
    .bind(&id)
    .bind(sha(11))
    .execute(&pool)
    .await
    .unwrap();
    stage(&forge, &sha(11), &COMPOSE.replace("web:1", "web:2"));
    let applied = forge.kit.post(PENDING, json!({ "id": id })).await;
    assert_eq!(
        applied["data"]["applyPendingSource"]["state"], "queued",
        "{applied}"
    );
    let last = file_reads(&forge).pop().unwrap();
    assert!(last.ends_with(&format!("ref={}", sha(11))), "{last}");
    let found = source(&forge, None, &id).await;
    assert_eq!(found["data"]["applicationSource"]["commit"], sha(11));
    assert_eq!(found["data"]["applicationSource"]["pending"], Value::Null);
    let pinned = forge
        .kit
        .post(FOLLOW, json!({ "id": id, "follow": "PINNED" }))
        .await;
    assert_eq!(
        pinned["data"]["setApplicationFollow"],
        json!({ "follow": "PINNED", "branch": null, "pending": null, "held": null })
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn host_039_a_key_reads_a_source_but_never_changes_one(pool: PgPool) {
    let forge = forge(&pool).await;
    stage(&forge, &sha(7), COMPOSE);
    let id = application(&queue(&forge, "main", "REVIEW").await);
    let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
    let input = json!({ "input": { "name": "source-reader", "scope": "WRITE",
        "madeFor": "AGENT", "expiresAt": start() + TimeDelta::days(30) } });
    let created = forge.kit.post(query, input).await;
    let key = created["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    let read = source(&forge, Some(&key), &id).await;
    assert_eq!(
        read["data"]["applicationSource"]["commit"],
        sha(7),
        "{read}"
    );
    for (mutation, variables) in [
        (FOLLOW, json!({ "id": id, "follow": "AUTO" })),
        (PENDING, json!({ "id": id })),
    ] {
        let refused = forge.kit.hub.post(Some(&key), mutation, variables).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
            "{refused}"
        );
    }
    let input = json!({ "input": { "deviceId": PVE_01, "repository": forge.repository,
        "path": "deploy/compose.yaml", "ref": "main" } });
    let refused = forge.kit.hub.post(Some(&key), QUEUE, input).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{refused}"
    );
    let follow: String = sqlx::query_scalar(
        "SELECT follow FROM projects.application_sources WHERE application_id = $1::uuid",
    )
    .bind(&id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(follow, "review");
}
