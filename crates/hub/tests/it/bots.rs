//! Bots of Code through K1 (task TH189; THR-261 to THR-285, Section 6.15.1 of
//! agent-threads.md): who may change a bot, the rules of its record, and the text that never
//! leaves it.

mod access;
mod accounts;
mod events;
mod forgetting;
mod github;
mod hub_sign_in;
mod import;
mod in_app;
mod record;
mod refreshes;
mod run_history;
mod runner;
mod runs;
mod schedule;
mod secrecy;
mod sign_ins;

use axum::{
    body::Body,
    http::{Request, header},
};
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use anima_hub::fleet::bots::{
    accounts::{Target, destination},
    model::Program,
    runner::SignIn,
    sign_ins::keep,
};

use crate::hub::{Hub, set_operator, start, test_vault};

pub const PROJECT: &str = "0190b000-0000-7000-8000-000000000001";
pub const OTHER_PROJECT: &str = "0190b000-0000-7000-8000-000000000002";
pub const REPOSITORY: &str = "0190b000-0000-7000-8000-000000000011";
pub const OTHER_REPOSITORY: &str = "0190b000-0000-7000-8000-000000000012";
/// `pve-01` of the fixture `devices`.
pub const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

pub const FIELDS: &str = "id name handle program revision state reason workers workerCaution \
    instructions events place { deviceId folder } schedule { time days everyHours timeZone } \
    askers { account login } terms { revision program confirmedAt place { deviceId } } \
    hubLoadWarning activeRun skippedWhilePaused";

pub fn make_query() -> String {
    format!("mutation($input: BotInput!) {{ makeBot(input: $input) {{ {FIELDS} }} }}")
}

pub fn change_query() -> String {
    format!(
        "mutation($id: ID!, $revision: Int!, $input: BotInput!) {{ \
         changeBot(id: $id, revision: $revision, input: $input) {{ {FIELDS} }} }}"
    )
}

pub fn confirm_query() -> String {
    format!(
        "mutation($id: ID!, $revision: Int!) {{ \
         confirmBotTerms(id: $id, revision: $revision) {{ {FIELDS} }} }}"
    )
}

pub fn askers_query() -> String {
    format!(
        "mutation($id: ID!, $revision: Int!, $accounts: [ID!]!) {{ \
         setBotAskers(id: $id, revision: $revision, accounts: $accounts) {{ {FIELDS} }} }}"
    )
}

pub const DELETE: &str =
    "mutation($id: ID!, $confirm: String!) { deleteBot(id: $id, confirm: $confirm) }";

/// A valid definition of a bot on the hub with a weekly schedule.
pub fn input(name: &str, instructions: &str) -> Value {
    json!({
        "name": name,
        "program": "codex",
        "projectId": PROJECT,
        "repositoryId": REPOSITORY,
        "instructions": instructions,
        "schedule": { "time": "03:30", "days": ["MONDAY", "FRIDAY"], "timeZone": "Europe/Berlin" },
        "events": ["MENTION"],
        "workers": 2,
    })
}

/// Seals `bytes` as the sign-in of the default account of `program`, copied from `device`, with the
/// test key, as the hub keeps it after `copyAgentSignInToHub` (TH204).
pub async fn plant(pool: &PgPool, program: Program, device: &str, bytes: &[u8]) {
    let sign_in = SignIn::new(bytes.to_vec()).unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let device = Some(device.parse().unwrap());
    let to = destination(&mut conn, program, Target::Default)
        .await
        .unwrap();
    keep(&mut conn, (&test_vault(), &sign_in), (&to, device), start())
        .await
        .unwrap();
}

/// A signed-in hub with two projects, each with one repository, and a copy of the sign-in of
/// Codex from `pve-01`, so that a bot of Codex on the hub can run (THR-264).
pub struct Bots {
    pub hub: Hub,
    pub token: String,
}

impl Bots {
    pub async fn new(pool: &PgPool) -> Self {
        Self::serving(pool, Hub::new(pool, start())).await
    }

    /// As [`Bots::new`], on `hub`.
    pub async fn serving(pool: &PgPool, hub: Hub) -> Self {
        set_operator(pool).await;
        for (project, slug) in [(PROJECT, "bots"), (OTHER_PROJECT, "other")] {
            sqlx::query(
                "INSERT INTO projects.projects (id, slug, name, created_at) \
                 VALUES ($1::uuid, $2, $2, now())",
            )
            .bind(project)
            .bind(slug)
            .execute(pool)
            .await
            .unwrap();
        }
        for (repository, project, number) in [
            (REPOSITORY, PROJECT, "1"),
            (OTHER_REPOSITORY, OTHER_PROJECT, "2"),
        ] {
            sqlx::query(
                "INSERT INTO projects.repositories (id, project_id, forge, external_id, full_name, \
                 html_url, private, archived, fork, original, first_seen_at, updated_at) \
                 VALUES ($1::uuid, $2::uuid, 'github', $3, 'acme/repo-' || $3, \
                 'https://github.com/acme/repo', false, false, false, '{}', now(), now())",
            )
            .bind(repository)
            .bind(project)
            .bind(number)
            .execute(pool)
            .await
            .unwrap();
        }
        plant(pool, Program::Codex, DEVICE, b"{\"tokens\":\"harness\"}").await;
        let token = hub.token().await;
        Self { hub, token }
    }

    pub async fn post(&self, query: &str, variables: Value) -> Value {
        self.hub.post(Some(&self.token), query, variables).await
    }

    /// An API key of `scope` (READ or WRITE).
    pub async fn key(&self, scope: &str) -> String {
        let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
        let input = json!({ "input": { "name": format!("bots-{scope}"), "scope": scope,
            "madeFor": "USER", "expiresAt": start() + TimeDelta::days(30) } });
        let made = self.post(query, input).await;
        made["data"]["createApiKey"]["secret"]
            .as_str()
            .unwrap_or_else(|| panic!("no key: {made}"))
            .to_owned()
    }

    /// A token of the command line that the app's login token asks for (R-383).
    pub async fn command_line(&self) -> String {
        let query = "mutation($c: String!) { issueCommandLineToken(computer: $c) { token } }";
        let issued = self.post(query, json!({ "c": "studio" })).await;
        issued["data"]["issueCommandLineToken"]["token"]
            .as_str()
            .unwrap_or_else(|| panic!("no token: {issued}"))
            .to_owned()
    }

    /// The request with the header that declares an AI agent (LOG-016).
    pub async fn as_agent(&self, query: &str, variables: Value) -> Value {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let request = Request::post("/graphql")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token))
            .header("anima-actor", "agent")
            .body(Body::from(body))
            .unwrap();
        let (status, text) = self.hub.send(request).await;
        assert!(status.is_success(), "{status} {text}");
        serde_json::from_str(&text).unwrap()
    }

    /// Makes a bot with the login token and returns it.
    pub async fn make(&self, name: &str, instructions: &str) -> Value {
        let made = self
            .post(&make_query(), json!({ "input": input(name, instructions) }))
            .await;
        made["data"]["makeBot"].clone()
    }
}

/// The code of the one error of a response.
pub fn code(response: &Value) -> &str {
    response["errors"][0]["extensions"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no error code: {response}"))
}

/// Adds an account of Codex with `label`, as `hubAgentSignIn` does (TH255), and gives its ID.
pub async fn add_account(pool: &PgPool, label: &str, bytes: &[u8]) -> String {
    let sign_in = SignIn::new(bytes.to_vec()).unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let to = destination(&mut conn, Program::Codex, Target::New(label))
        .await
        .unwrap();
    keep(&mut conn, (&test_vault(), &sign_in), (&to, None), start())
        .await
        .unwrap();
    to.id.to_string()
}
