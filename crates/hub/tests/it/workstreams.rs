//! Workstreams through K1 (task WK3; WKS-001 to WKS-010, WKS-022 to WKS-024, WKS-030 to WKS-032 of
//! docs/proposals/workstreams.md): who may change one, its record, the state of a piece from facts
//! and the text that never leaves it.

mod access;
mod decisions;
mod facts;
mod github;
mod lead;
mod links;
mod pieces;
mod record;
mod secrecy;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use anima_hub::{
    api_errors::{ErrorCode, coded},
    fleet::events::Bus,
    ids::RepositoryId,
    schema::Dependencies,
    work::workstreams::{
        facts::Forge,
        model::{Merged, Seen},
    },
};
use async_graphql::Context;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Notify;
use uuid::Uuid;

use crate::{
    bots::{Bots, PROJECT, REPOSITORY, code},
    hub::{Hub, dependencies},
    projects::forge::Moving,
};

const FIELDS: &str = "id revision name state level brief { purpose notPartOfIt finishedWhen \
    openQuestions } projectIds leadBotId merges { repositoryId branch method ownProcedure broken } \
    atOnce review mergesOwnChecks readsEveryone summary summaryAt pieces { id title state wait notes waitsFor \
    threadIds pullRequestNumber issueNumber mergedSha repositoryId createdByLead serves dropProposed } \
    decisions { id revision question options answer reason byLead pieceIds decidedAt }";

const PIECE: &str = "id title description finishLine state wait notes serves waitsFor repositoryId \
    threadIds pullRequestNumber issueNumber mergedSha createdByLead";

const DELETE: &str =
    "mutation($id: ID!, $confirm: String!) { deleteWorkstream(id: $id, confirm: $confirm) }";

/// The pull requests and issues of the test, in place of GitHub.
#[derive(Default)]
struct FakeGithub {
    pulls: Mutex<HashMap<i32, Seen>>,
    issues: Mutex<Vec<i32>>,
    down: Mutex<bool>,
    /// How many more reads of a pull request get an answer; `None` is no limit.
    budget: Mutex<Option<usize>>,
    /// The number of each pull request that was read.
    read: Mutex<Vec<i32>>,
    held: Mutex<Option<Arc<Held>>>,
}

/// A read of one pull request that has its answer and waits, so a test can change the record in
/// the middle of it.
struct Held {
    number: i32,
    reached: Notify,
    go: Notify,
}

impl FakeGithub {
    fn pull(&self, number: i32, seen: Seen) {
        self.pulls.lock().unwrap().insert(number, seen);
    }

    /// The next read of `number` waits after GitHub answered it.
    fn hold(&self, number: i32) -> Arc<Held> {
        let held = Arc::new(Held {
            number,
            reached: Notify::new(),
            go: Notify::new(),
        });
        *self.held.lock().unwrap() = Some(held.clone());
        held
    }

    fn holds(&self, number: i32) -> Option<Arc<Held>> {
        let mut held = self.held.lock().unwrap();
        held.take_if(|held| held.number == number)
    }

    /// Takes one read from the budget.
    fn spend(&self) -> async_graphql::Result<()> {
        match &mut *self.budget.lock().unwrap() {
            Some(0) => Err(coded("Asked too often.", ErrorCode::Unavailable)),
            Some(left) => {
                *left -= 1;
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn down(&self, down: bool) {
        *self.down.lock().unwrap() = down;
    }

    fn answers(&self) -> async_graphql::Result<()> {
        if *self.down.lock().unwrap() {
            Err(coded("GitHub does not answer.", ErrorCode::Unavailable))
        } else {
            Ok(())
        }
    }
}

#[async_trait::async_trait]
impl Forge for FakeGithub {
    async fn pull_request(
        &self,
        _: &Context<'_>,
        _: RepositoryId,
        number: i32,
    ) -> async_graphql::Result<Option<Seen>> {
        self.answers()?;
        self.spend()?;
        self.read.lock().unwrap().push(number);
        let seen = self.pulls.lock().unwrap().get(&number).cloned();
        if let Some(held) = self.holds(number) {
            held.reached.notify_one();
            held.go.notified().await;
        }
        Ok(seen)
    }

    async fn has_issue(
        &self,
        _: &Context<'_>,
        _: RepositoryId,
        number: i32,
    ) -> async_graphql::Result<bool> {
        self.answers()?;
        Ok(self.issues.lock().unwrap().contains(&number))
    }
}

/// A signed-in hub with the two projects of the bots, whose GitHub is [`FakeGithub`].
struct Streams {
    bots: Bots,
    github: Arc<FakeGithub>,
    pool: PgPool,
    clock: Moving,
}

/// A merge into `base`, which is not the default branch.
fn merged(base: &str) -> Seen {
    Seen::Merged(Merged {
        base: base.to_owned(),
        into_default: false,
        commit: Some("a".repeat(40)),
    })
}

/// A merge into the default branch `main`.
fn merged_into_default() -> Seen {
    Seen::Merged(Merged {
        base: "main".to_owned(),
        into_default: true,
        commit: Some("a".repeat(40)),
    })
}

/// A valid workstream at the level WORK.
fn input(name: &str) -> Value {
    json!({
        "name": name, "level": "WORK", "projectIds": [PROJECT],
        "brief": { "purpose": "Move the invoices." },
    })
}

/// A valid workstream at the level `FULL_AUTO`.
fn full_auto(name: &str) -> Value {
    json!({
        "name": name, "projectIds": [PROJECT], "brief": { "purpose": "Move the invoices." },
        "merges": [{ "repositoryId": REPOSITORY, "branch": "dev", "method": "SQUASH" }],
        "confirmed": true,
    })
}

impl Streams {
    async fn new(pool: &PgPool) -> Self {
        let github = Arc::new(FakeGithub::default());
        let clock = Moving::default();
        let parts = Dependencies {
            workstream_forge: github.clone(),
            ..dependencies(pool, Arc::new(clock.clone()), Bus::new(64))
        };
        Self {
            bots: Bots::serving(pool, Hub::serving(pool, parts)).await,
            github,
            pool: pool.clone(),
            clock,
        }
    }

    async fn post(&self, query: &str, variables: Value) -> Value {
        self.bots.post(query, variables).await
    }

    async fn make(&self, input: Value) -> Value {
        let query = format!(
            "mutation($input: WorkstreamInput!) {{ makeWorkstream(input: $input) {{ {FIELDS} }} }}"
        );
        self.post(&query, json!({ "input": input })).await
    }

    /// The made workstream.
    async fn made(&self, input: Value) -> Value {
        let made = self.make(input).await;
        assert!(made["errors"].is_null(), "{made}");
        made["data"]["makeWorkstream"].clone()
    }

    async fn change(&self, id: &Value, revision: i32, input: Value) -> Value {
        let query = format!(
            "mutation($id: ID!, $revision: Int!, $input: WorkstreamInput!) {{ \
             changeWorkstream(id: $id, revision: $revision, input: $input) {{ {FIELDS} }} }}"
        );
        let variables = json!({ "id": id, "revision": revision, "input": input });
        self.post(&query, variables).await
    }

    async fn get(&self, id: &Value) -> Value {
        let query = format!("query($id: ID!) {{ workstream(id: $id) {{ {FIELDS} }} }}");
        let read = self.post(&query, json!({ "id": id })).await;
        assert!(read["errors"].is_null(), "{read}");
        read["data"]["workstream"].clone()
    }

    async fn add(&self, workstream: &Value, request: Uuid, input: Value) -> Value {
        let query = format!(
            "mutation($of: ID!, $request: ID!, $input: WorkstreamPieceInput!) {{ \
             addWorkstreamPiece(workstream: $of, request: $request, input: $input) {{ {PIECE} }} }}"
        );
        let variables = json!({ "of": workstream, "request": request, "input": input });
        self.post(&query, variables).await
    }

    /// The ID of a new piece in the repository of the first project.
    async fn piece(&self, workstream: &Value, title: &str) -> Value {
        let input = json!({ "title": title, "repositoryId": REPOSITORY });
        let added = self.add(workstream, Uuid::now_v7(), input).await;
        assert!(added["errors"].is_null(), "{added}");
        added["data"]["addWorkstreamPiece"]["id"].clone()
    }

    async fn decide(&self, piece: &Value, decision: &str) -> Value {
        let query = format!(
            "mutation($id: ID!, $decision: WorkstreamPieceDecision!) {{ \
             decideWorkstreamPiece(id: $id, decision: $decision) {{ {PIECE} }} }}"
        );
        self.post(&query, json!({ "id": piece, "decision": decision }))
            .await
    }

    async fn link(&self, piece: &Value, link: Value) -> Value {
        let query = format!(
            "mutation($id: ID!, $link: WorkstreamLinkInput!) {{ \
             linkWorkstreamPiece(id: $id, link: $link) {{ {PIECE} }} }}"
        );
        self.post(&query, json!({ "id": piece, "link": link }))
            .await
    }

    /// The summary of a thread in `state`, as a device published it.
    async fn thread(&self, state: &str) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO agent_threads.summaries (id, device_id, placement, runner_id, program, \
             state, title, started_at, activity_at, revision, first_published_at) \
             VALUES ($1, NULL, 'hub', $1, 'codex', $2, 'A thread', now(), now(), 1, now())",
        )
        .bind(id)
        .bind(state)
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    async fn thread_is(&self, thread: Uuid, state: &str) {
        sqlx::query("UPDATE agent_threads.summaries SET state = $2 WHERE id = $1")
            .bind(thread)
            .bind(state)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// An open question of the lead about `piece`. It is written as a run of the lead writes it.
    async fn question(&self, workstream: &Value, piece: &Value) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO workstreams.decisions (id, workstream_id, revision, question, options, \
             asked_at) VALUES ($1, $2::uuid, 1, 'Which numbers?', '{Keep them,New ones}', now())",
        )
        .bind(id)
        .bind(workstream.as_str())
        .execute(&self.pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO workstreams.decision_pieces VALUES ($1, $2::uuid)")
            .bind(id)
            .bind(piece.as_str())
            .execute(&self.pool)
            .await
            .unwrap();
        id
    }

    async fn answer(&self, question: Uuid, revision: i32, answer: &str) -> Value {
        let query = "mutation($id: ID!, $revision: Int!, $answer: String!, $reason: String) { \
            decideWorkstreamQuestion(id: $id, revision: $revision, answer: $answer, \
            reason: $reason) { id revision answer reason byLead decidedAt pieceIds } }";
        let variables = json!({ "id": question, "revision": revision, "answer": answer,
            "reason": "The tax office asks for them." });
        self.post(query, variables).await
    }

    /// The names of the audit actions on workstreams, the oldest first.
    async fn actions(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT change->>'action' FROM events.audit_log \
             WHERE target_type = 'workstream' ORDER BY at, id",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap()
    }
}

/// The names of the fields of a VALIDATION error.
fn refused_fields(response: &Value) -> Vec<&str> {
    assert_eq!(code(response), "VALIDATION", "{response}");
    let fields = response["errors"][0]["extensions"]["fields"].as_array();
    fields
        .unwrap_or_else(|| panic!("no fields: {response}"))
        .iter()
        .filter_map(|field| field["field"].as_str())
        .collect()
}
