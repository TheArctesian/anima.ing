//! The rules of the record of a bot (THR-263, THR-264, THR-273, THR-279; OD-THR142 C,
//! OD-THR143): revisions, the confirmation, deletion by name, and the checks of the definition.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    Bots, DELETE, DEVICE, OTHER_REPOSITORY, PROJECT, change_query, code, confirm_query, input,
    make_query,
};

fn fields(response: &Value) -> Vec<&str> {
    let listed = response["errors"][0]["extensions"]["fields"]
        .as_array()
        .unwrap_or_else(|| panic!("no fields: {response}"));
    listed
        .iter()
        .map(|field| field["field"].as_str().unwrap())
        .collect()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_each_change_clears_the_confirmation_and_a_stale_revision_is_refused(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("keeper", "Keep it tidy.").await["id"].clone();
    let confirmed = bots
        .post(&confirm_query(), json!({ "id": id, "revision": 1 }))
        .await;
    assert_eq!(
        confirmed["data"]["confirmBotTerms"]["state"], "ACTIVE",
        "{confirmed}"
    );

    let stale = bots
        .post(&confirm_query(), json!({ "id": id, "revision": 1 }))
        .await;
    assert_eq!(code(&stale), "CONFLICT", "{stale}");

    let changed = bots
        .post(
            &change_query(),
            json!({ "id": id, "revision": 2, "input": input("keeper", "Keep it tidier.") }),
        )
        .await;
    let bot = &changed["data"]["changeBot"];
    assert_eq!(bot["terms"], Value::Null, "{changed}");
    assert_eq!(bot["state"], "WAITING");
    assert_eq!(bot["reason"], "TERMS_NOT_CONFIRMED");
    assert_eq!(bot["revision"], 3);

    let late = bots
        .post(
            &change_query(),
            json!({ "id": id, "revision": 2, "input": input("keeper", "Older form.") }),
        )
        .await;
    assert_eq!(code(&late), "CONFLICT", "{late}");
    let cleared: Value = sqlx::query_scalar(
        "SELECT change->'clearedTermsOf' FROM events.audit_log WHERE change->>'action' = 'bot.change'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cleared, json!(1));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_delete_needs_the_exact_name_and_no_active_run(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("doomed", "Go.").await["id"].clone();

    for wrong in ["Doomed", "doomed ", "", "other"] {
        let refused = bots
            .post(DELETE, json!({ "id": id, "confirm": wrong }))
            .await;
        assert_eq!(code(&refused), "VALIDATION", "{wrong:?}: {refused}");
        assert_eq!(fields(&refused), ["confirm"]);
    }
    sqlx::query("UPDATE bots.bots SET active_run = gen_random_uuid() WHERE id = $1::uuid")
        .bind(id.as_str().unwrap())
        .execute(&pool)
        .await
        .unwrap();
    let running = bots
        .post(DELETE, json!({ "id": id, "confirm": "doomed" }))
        .await;
    assert_eq!(code(&running), "CONFLICT", "{running}");
    let stop = bots
        .post(
            "mutation($id: ID!) { stopBot(id: $id) { id activeRun } }",
            json!({ "id": id }),
        )
        .await;
    assert_eq!(
        stop["data"]["stopBot"]["activeRun"],
        Value::Null,
        "with no channel to a runner the run is lost, so the stop clears it (TH193): {stop}"
    );
    let deleted = bots
        .post(DELETE, json!({ "id": id, "confirm": "doomed" }))
        .await;
    assert_eq!(deleted["data"]["deleteBot"], id, "{deleted}");
    let gone = bots
        .post(
            "query($id: ID!) { bot(id: $id) { id } }",
            json!({ "id": id }),
        )
        .await;
    assert_eq!(gone["data"]["bot"], Value::Null);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_the_instructions_hold_1_to_20000_characters(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let longest = "é".repeat(20_000);
    let made = bots
        .post(&make_query(), json!({ "input": input("long", &longest) }))
        .await;
    let stored = made["data"]["makeBot"]["instructions"]
        .as_str()
        .unwrap_or_else(|| panic!("{made}"));
    assert_eq!(stored.chars().count(), 20_000);
    let lines = bots.make("lines", "line\r\n\tnext").await;
    assert_eq!(lines["instructions"], "line\r\n\tnext");

    let too_long = "a".repeat(20_001);
    for (name, text) in [
        ("empty", ""),
        ("blank", " \n "),
        ("over", too_long.as_str()),
        ("bell", "ring\u{7}"),
    ] {
        let refused = bots
            .post(&make_query(), json!({ "input": input(name, text) }))
            .await;
        assert_eq!(code(&refused), "VALIDATION", "{name}");
        assert_eq!(fields(&refused), ["instructions"], "{name}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn th189_what_a_definition_names_must_exist_and_fit(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let with = |change: &dyn Fn(&mut Value)| {
        let mut value = input("named", "Do.");
        change(&mut value);
        json!({ "input": value })
    };
    let cases: [(&str, Value, &str); 5] = [
        (
            "unknown project",
            with(&|v| v["projectId"] = json!("0190b000-0000-7000-8000-0000000000ff")),
            "NOT_FOUND",
        ),
        (
            "foreign repository",
            with(&|v| v["repositoryId"] = json!(OTHER_REPOSITORY)),
            "VALIDATION",
        ),
        (
            "unknown device",
            with(&|v| v["place"] = json!({ "deviceId": PROJECT, "folder": "/srv/a" })),
            "NOT_FOUND",
        ),
        (
            "folder never offered",
            with(&|v| v["place"] = json!({ "deviceId": DEVICE, "folder": "/srv/a" })),
            "VALIDATION",
        ),
        (
            "no schedule and no event",
            with(&|v| {
                v["schedule"] = Value::Null;
                v["events"] = json!([]);
            }),
            "VALIDATION",
        ),
    ];
    for (case, variables, expected) in cases {
        let refused = bots.post(&make_query(), variables).await;
        assert_eq!(code(&refused), expected, "{case}: {refused}");
    }

    sqlx::query(
        "INSERT INTO agent_threads.start_offers (device_id, account_id, pairs, enabled, expires_at) \
         VALUES ($1::uuid, gen_random_uuid(), $2, true, now() - interval '1 day')",
    )
    .bind(DEVICE)
    .bind(json!([{ "project": PROJECT, "folder": "/srv/a", "program": "codex" }]))
    .execute(&pool)
    .await
    .unwrap();
    let on_node = with(&|v| v["place"] = json!({ "deviceId": DEVICE, "folder": "/srv/a" }));
    let made = bots.post(&make_query(), on_node).await;
    assert_eq!(
        made["data"]["makeBot"]["place"]["folder"], "/srv/a",
        "an expired offer counts: {made}"
    );

    let twin = bots.post(&make_query(), with(&|_| {})).await;
    assert_eq!(code(&twin), "CONFLICT", "the name is taken: {twin}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_a_pause_keeps_the_bot_and_a_resume_counts_the_skipped_triggers(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("sleeper", "Wait.").await["id"].clone();
    let pause = "mutation($id: ID!) { pauseBot(id: $id) { state reason skippedWhilePaused } }";
    let resume = "mutation($id: ID!) { resumeBot(id: $id) { state skippedWhilePaused } }";

    let paused = bots.post(pause, json!({ "id": id })).await;
    assert_eq!(paused["data"]["pauseBot"]["state"], "PAUSED", "{paused}");
    sqlx::query("UPDATE bots.bots SET skipped_while_paused = 4")
        .execute(&pool)
        .await
        .unwrap();
    let resumed = bots.post(resume, json!({ "id": id })).await;
    assert_eq!(
        resumed["data"]["resumeBot"]["skippedWhilePaused"], 0,
        "{resumed}"
    );
    let skipped: Value = sqlx::query_scalar(
        "SELECT change->'skippedWhilePaused' FROM events.audit_log WHERE change->>'action' = 'bot.resume'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(skipped, json!(4));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_triggers_come_newest_first_one_page_at_a_time(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("paged", "Page.").await["id"].clone();
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
         SELECT gen_random_uuid(), $1::uuid, 'schedule', 'at-' || n, \
                timestamptz '2030-05-05 00:00Z' + n * interval '1 hour', \
                CASE WHEN n % 2 = 0 THEN 'skipped' ELSE 'refused' END, \
                CASE WHEN n % 2 = 0 THEN 'paused' ELSE 'pending_full' END \
         FROM generate_series(1, 5) AS n",
    )
    .bind(id.as_str().unwrap())
    .execute(&pool)
    .await
    .unwrap();
    let query = "query($bot: ID!, $after: String, $outcome: BotTriggerOutcome) { \
        botTriggers(bot: $bot, first: 2, after: $after, outcome: $outcome) { \
        nodes { reference outcome reason } pageInfo { hasNextPage endCursor } } }";

    let mut seen = Vec::new();
    let mut after = Value::Null;
    loop {
        let page = bots.post(query, json!({ "bot": id, "after": after })).await;
        let page = &page["data"]["botTriggers"];
        seen.extend(
            page["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n["reference"].clone()),
        );
        if page["pageInfo"]["hasNextPage"] != true {
            break;
        }
        after = page["pageInfo"]["endCursor"].clone();
    }
    assert_eq!(
        seen,
        ["at-5", "at-4", "at-3", "at-2", "at-1"].map(|r| json!(r))
    );

    let skipped = bots
        .post(query, json!({ "bot": id, "outcome": "SKIPPED" }))
        .await;
    assert_eq!(
        skipped["data"]["botTriggers"]["nodes"][0]["reason"], "PAUSED",
        "{skipped}"
    );
    let unknown = bots.post(query, json!({ "bot": PROJECT })).await;
    assert_eq!(code(&unknown), "NOT_FOUND", "{unknown}");
}
