//! The accounts of agent programs through K1 (THR-341 to THR-350, task TH255): who reads and who
//! changes them, what a removal and a sign-out leave, and the account of a bot.

mod keys;

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    Bots, DEVICE, add_account, change_query, code, confirm_query, input, make_query,
    schedule::pauses,
};

const LIST: &str = "{ hubAgentAccounts { id program label kind deviceId isDefault state failure \
    testing bots } }";
const RENAME: &str = "mutation($id: ID!, $label: String!) { \
    renameHubAgentAccount(id: $id, label: $label) { label } }";
const DEFAULT: &str =
    "mutation($id: ID!) { setDefaultHubAgentAccount(id: $id) { label isDefault bots } }";
const REMOVE: &str = "mutation($id: ID!) { removeHubAgentAccount(id: $id) }";
const REVISION: &str = "query($id: ID!) { bot(id: $id) { revision } }";
const STATE: &str = "query($id: ID!) { bot(id: $id) { state reason account } }";

async fn listed(bots: &Bots) -> Vec<Value> {
    let read = bots.post(LIST, json!({})).await;
    read["data"]["hubAgentAccounts"]
        .as_array()
        .unwrap_or_else(|| panic!("{read}"))
        .clone()
}

async fn actions(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT change->>'action' FROM events.audit_log \
         WHERE change->>'action' LIKE 'agent.%' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Makes a confirmed bot on the hub that names `account`, and gives its ID.
async fn active(bots: &Bots, name: &str, account: Option<&str>) -> Value {
    let mut definition = input(name, "Read the logs.");
    definition["account"] = json!(account);
    let made = bots
        .post(&make_query(), json!({ "input": definition }))
        .await;
    let id = made["data"]["makeBot"]["id"].clone();
    let confirmed = bots
        .post(&confirm_query(), json!({ "id": id, "revision": 1 }))
        .await;
    assert_eq!(
        confirmed["data"]["confirmBotTerms"]["state"], "ACTIVE",
        "{made} {confirmed}"
    );
    id
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_341_any_token_reads_the_accounts_and_only_a_person_sees_the_computer(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    active(&bots, "nightly", None).await;
    let own = listed(&bots).await;
    assert_eq!(own.len(), 1);
    let mut expected = json!({ "id": own[0]["id"], "program": "codex", "label": "Account 1",
        "kind": "COMPUTER_COPY", "deviceId": DEVICE, "isDefault": true, "state": "NOT_USED",
        "failure": null, "testing": false, "bots": ["nightly"] });
    assert_eq!(own[0], expected);

    expected["deviceId"] = Value::Null;
    let key = bots.key("READ").await;
    let by_key = bots.hub.post(Some(&key), LIST, json!({})).await;
    let by_agent = bots.as_agent(LIST, json!({})).await;
    for read in [by_key, by_agent] {
        assert_eq!(
            read["data"]["hubAgentAccounts"],
            json!([expected]),
            "{read}"
        );
    }
    let unknown = "{ hubAgentAccounts(program: \"none\") { id } }";
    let unknown = bots.post(unknown, json!({})).await;
    assert_eq!(code(&unknown), "VALIDATION", "{unknown}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_341_only_a_person_changes_an_account_and_removes_it_only_in_the_app(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let work = add_account(&pool, "Work", b"{}").await;
    let command_line = bots.command_line().await;
    let key = bots.key("WRITE").await;
    let id = json!({ "id": work });
    let label = json!({ "id": work, "label": "Team" });
    for (query, variables) in [(RENAME, &label), (DEFAULT, &id), (REMOVE, &id)] {
        let by_key = bots.hub.post(Some(&key), query, variables.clone()).await;
        assert_eq!(code(&by_key), "FORBIDDEN", "{by_key}");
        let by_agent = bots.as_agent(query, variables.clone()).await;
        assert_eq!(code(&by_agent), "FORBIDDEN", "{by_agent}");
    }
    let removed = bots.hub.post(Some(&command_line), REMOVE, id).await;
    assert_eq!(code(&removed), "FORBIDDEN", "R-771: {removed}");
    let renamed = bots.hub.post(Some(&command_line), RENAME, label).await;
    assert_eq!(
        renamed["data"]["renameHubAgentAccount"]["label"], "Team",
        "{renamed}"
    );
    assert_eq!(listed(&bots).await.len(), 2);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_341_a_label_is_free_and_fits_and_a_change_of_nothing_writes_no_entry(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let work = add_account(&pool, "Work", b"{}").await;
    for bad in ["", "  ", "Account 1", "two\nlines", &"x".repeat(41)] {
        let refused = bots.post(RENAME, json!({ "id": work, "label": bad })).await;
        assert_eq!(code(&refused), "VALIDATION", "{bad:?}: {refused}");
    }
    let same = bots
        .post(RENAME, json!({ "id": work, "label": " Work " }))
        .await;
    assert_eq!(same["data"]["renameHubAgentAccount"]["label"], "Work");
    assert_eq!(actions(&pool).await, Vec::<String>::new());
    let gone = json!({ "id": "0190a000-0000-7000-8000-00000000acc9" });
    let unknown = bots.post(DEFAULT, gone.clone()).await;
    assert_eq!(code(&unknown), "NOT_FOUND", "{unknown}");
    let removed = bots.post(REMOVE, gone).await;
    assert_eq!(removed["data"]["removeHubAgentAccount"], false, "{removed}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_342_the_hub_moves_no_bot_to_a_different_account(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let work = add_account(&pool, "Work", b"{}").await;
    let by_default = active(&bots, "by-default", None).await;
    let named = active(&bots, "named", Some(&work)).await;
    let first = listed(&bots).await[0]["id"].clone();

    let removed = bots.post(REMOVE, json!({ "id": first })).await;
    assert_eq!(removed["data"]["removeHubAgentAccount"], true, "{removed}");
    let broken = json!({ "state": "BROKEN", "reason": "HUB_SIGN_IN_MISSING", "account": null });
    let bot = bots.post(STATE, json!({ "id": by_default })).await;
    assert_eq!(bot["data"]["bot"], broken, "no account became the default");
    let other = bots.post(STATE, json!({ "id": named })).await;
    assert_eq!(other["data"]["bot"]["state"], "ACTIVE", "{other}");

    let chosen = bots.post(DEFAULT, json!({ "id": work })).await;
    assert_eq!(
        chosen["data"]["setDefaultHubAgentAccount"],
        json!({ "label": "Work", "isDefault": true, "bots": ["by-default", "named"] }),
        "{chosen}"
    );
    let bot = bots.post(STATE, json!({ "id": by_default })).await;
    assert_eq!(bot["data"]["bot"]["state"], "ACTIVE", "{bot}");

    let removed = bots.post(REMOVE, json!({ "id": work })).await;
    assert_eq!(removed["data"]["removeHubAgentAccount"], true, "{removed}");
    add_account(&pool, "New", b"{}").await;
    let bot = bots.post(STATE, json!({ "id": named })).await;
    assert_eq!(
        bot["data"]["bot"],
        json!({ "state": "BROKEN", "reason": "HUB_SIGN_IN_MISSING", "account": work }),
        "the bot keeps the account that it names"
    );
    let silent = json!({ "id": named, "revision": 1, "input": input("named", "Read less.") });
    let changed = bots.post(&change_query(), silent).await;
    assert!(changed["errors"].is_null(), "{changed}");
    let bot = bots.post(STATE, json!({ "id": named })).await;
    assert_eq!(bot["data"]["bot"]["state"], "BROKEN", "{bot}");
    assert_eq!(bot["data"]["bot"]["account"], work, "{bot}");
    assert_eq!(
        actions(&pool).await,
        [
            "agent.account.remove",
            "agent.account.default",
            "agent.account.remove"
        ]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn thr_350_a_bot_takes_an_account_of_its_program_and_a_change_asks_again(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let work = add_account(&pool, "Work", b"{}").await;
    let id = active(&bots, "asked", None).await;
    let mut changed = input("asked", "Read the logs.");
    changed["account"] = json!(work);
    let asked = json!({ "id": id, "revision": 1, "input": changed });
    let answer = bots.post(&change_query(), asked).await;
    assert_eq!(
        answer["data"]["changeBot"]["terms"],
        Value::Null,
        "{answer}"
    );

    let mut other_program = changed.clone();
    other_program["program"] = json!("claude_code");
    let mut on_computer = changed.clone();
    on_computer["place"] = json!({ "deviceId": DEVICE, "folder": "/srv/app" });
    let mut no_id = changed;
    no_id["account"] = json!("Work");
    for definition in [other_program, on_computer, no_id] {
        let asked = json!({ "id": id, "revision": 2, "input": definition });
        let refused = bots.post(&change_query(), asked).await;
        assert_eq!(code(&refused), "VALIDATION", "{refused}");
        let fields = &refused["errors"][0]["extensions"]["fields"];
        assert_eq!(fields[0]["field"], "account", "{refused}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn thr_348_an_account_stays_when_its_computer_goes_and_needs_a_new_sign_in(pool: PgPool) {
    pauses::channel(&pool).await;
    let bots = Bots::new(&pool).await;
    active(&bots, "nightly", None).await;
    let deleted = bots
        .post(
            "mutation($id: ID!) { deleteDevice(id: $id) }",
            json!({ "id": DEVICE }),
        )
        .await;
    assert_eq!(deleted["data"]["deleteDevice"], DEVICE, "{deleted}");
    let left = listed(&bots).await;
    assert_eq!(
        (&left[0]["label"], &left[0]["state"], &left[0]["failure"]),
        (
            &json!("Account 1"),
            &json!("NEEDS_SIGN_IN"),
            &json!("COMPUTER_SIGNED_OUT")
        )
    );
    let told = pauses::notices(&pool, "agent_account").await;
    assert_eq!(told.len(), 1, "THR-346: {told:?}");
    let body = told[0]["body"].as_str().unwrap();
    assert!(
        body.contains("Account 1 signed out") && body.contains("nightly"),
        "{body}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_264_after_a_restore_an_account_says_that_its_value_is_missing(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    sqlx::query("DELETE FROM bots.agent_account_values")
        .execute(&pool)
        .await
        .unwrap();
    let left = listed(&bots).await;
    assert_eq!(
        (&left[0]["state"], &left[0]["failure"]),
        (&json!("NEEDS_SIGN_IN"), &json!("VALUE_MISSING"))
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_342_a_change_that_does_not_say_the_account_keeps_it(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let work = add_account(&pool, "Work", b"{}").await;
    let id = active(&bots, "kept", Some(&work)).await;
    let silent = input("kept", "Read the logs each day.");
    let mut by_default = silent.clone();
    by_default["account"] = Value::Null;
    let mut named = silent.clone();
    named["account"] = json!(work);
    let mut other_program = silent.clone();
    other_program["program"] = json!("claude_code");
    for (n, (definition, account)) in [
        (silent, json!(work)),
        (by_default, Value::Null),
        (named, json!(work)),
        (other_program, Value::Null),
    ]
    .into_iter()
    .enumerate()
    {
        let before = bots.post(REVISION, json!({ "id": id })).await;
        let revision = &before["data"]["bot"]["revision"];
        let asked = json!({ "id": id, "revision": revision, "input": definition });
        let answer = bots.post(&change_query(), asked).await;
        assert!(answer["errors"].is_null(), "change {n}: {answer}");
        assert_eq!(*revision, json!(n + 1), "change {n}");
        let bot = bots.post(STATE, json!({ "id": id })).await;
        assert_eq!(bot["data"]["bot"]["account"], account, "change {n}: {bot}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_281_only_a_person_reads_the_computer_of_a_copy_in_the_audit_log(pool: PgPool) {
    const AUDIT: &str = "{ audit { edges { node { targetType targetId change } } } }";
    let bots = Bots::new(&pool).await;
    let first = listed(&bots).await[0]["id"].clone();
    let renamed = bots
        .post(RENAME, json!({ "id": first, "label": "Home" }))
        .await;
    assert!(renamed["errors"].is_null(), "{renamed}");
    let by_person = bots.post(AUDIT, json!({})).await;
    assert!(by_person.to_string().contains(DEVICE), "{by_person}");
    let key = bots.key("READ").await;
    let by_key = bots.hub.post(Some(&key), AUDIT, json!({})).await;
    let by_agent = bots.as_agent(AUDIT, json!({})).await;
    for read in [by_key, by_agent] {
        let text = read.to_string();
        assert!(text.contains("agent.account.rename"), "{read}");
        assert!(!text.contains(DEVICE), "{read}");
    }
}
