//! A sign-in of the hub itself through K1 on a real socket, with a runner that the test plays
//! (K12 Section 8.4, IT-3): who may start and answer one, the page that the client gets, what is
//! kept at the end, and that no code or byte of the login file reaches a log or an audit entry.

mod stage;

use std::time::Duration;

use anima_hub::fleet::{
    bots::{model::Program, runner::start_sign_in},
    events::process_log,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::UnixStream;

use self::stage::{REPLY, Stage, refusal, step};
use super::{DEVICE, code};
use crate::{hub::test_vault, logs::Capture};

const CODEX: &str = "https://auth.openai.com/codex/device";
const CLAUDE: &str = "https://claude.com/cai/oauth/authorize?code=true&client_id=9d1c250a-e61b-44d9-88ed-5944d1962f5e&response_type=code&redirect_uri=https%3A%2F%2Fplatform.claude.com%2Foauth%2Fcode%2Fcallback&code_challenge=abc&code_challenge_method=S256&state=xyz";

fn done(session: &str, file: &str) -> Value {
    json!({ "type": "loginDone", "login": session, "signIn": STANDARD.encode(file) })
}

async fn held(pool: &PgPool) -> Vec<(String, Option<uuid::Uuid>)> {
    sqlx::query_as(
        "SELECT account.program, account.device_id FROM bots.agent_accounts AS account \
         JOIN bots.agent_account_values AS value ON value.account_id = account.id \
         ORDER BY account.program",
    )
    .fetch_all(pool)
    .await
    .expect("read")
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn it_3_a_codex_sign_in_replaces_the_copy_and_stays_when_the_computer_goes(pool: PgPool) {
    let mut stage = Stage::new(&pool).await;
    let (mut socket, session) = stage.opened("codex").await;
    stage
        .says(json!({ "type": "loginStep", "login": session, "state": "installing" }))
        .await;
    assert_eq!(step(&mut socket).await["state"], "INSTALLING");
    stage
        .says(
            json!({ "type": "loginStep", "login": session, "state": "challenge",
            "url": CODEX, "code": "AB12-CD34E" }),
        )
        .await;
    let shown = step(&mut socket).await;
    assert_eq!(
        (&shown["state"], &shown["url"], &shown["code"]),
        (&json!("CHALLENGE"), &json!(CODEX), &json!("AB12-CD34E"))
    );
    let from_node = vec![("codex".to_owned(), DEVICE.parse().ok())];
    assert_eq!(held(&pool).await, from_node, "the copy stays until then");
    stage.says(done(&session, "{\"own\":1}")).await;
    assert_eq!(step(&mut socket).await["state"], "SUCCEEDED");

    assert_eq!(held(&pool).await, [("codex".to_owned(), None)]);
    let kept = start_sign_in(&pool, &test_vault(), (Program::Codex, None))
        .await
        .expect("it opens as a sign-in of the hub");
    assert_eq!(kept.bytes.expose(), b"{\"own\":1}");
    let entry: (Value, String) = sqlx::query_as(
        "SELECT change, actor_kind FROM events.audit_log \
         WHERE change->>'action' = 'agent.account.sign_in'",
    )
    .fetch_one(&pool)
    .await
    .expect("one entry");
    assert_eq!(
        entry.0,
        json!({ "action": "agent.account.sign_in", "program": "codex", "kind": "hub_sign_in",
            "accountId": kept.account.to_string(), "deviceId": null, "revision": kept.copy })
    );
    assert_eq!(entry.1, "user", "the person, not the hub");

    let deleted = stage
        .bots
        .post(
            "mutation($id: ID!) { deleteDevice(id: $id) }",
            json!({ "id": DEVICE }),
        )
        .await;
    assert_eq!(deleted["data"]["deleteDevice"], DEVICE, "{deleted}");
    let listed = stage
        .bots
        .post("{ hubAgentSignIns { program deviceId } }", json!({}))
        .await;
    assert_eq!(
        listed["data"]["hubAgentSignIns"],
        json!([{ "program": "codex", "deviceId": null }]),
        "{listed}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn it_3_claude_code_takes_the_code_of_the_session_that_opened_it(pool: PgPool) {
    let logs = Capture::default();
    let writer = logs.clone();
    let subscriber =
        process_log::subscriber("trace", move || writer.clone()).expect("a subscriber");
    let _default = tracing::subscriber::set_default(subscriber);
    let mut stage = Stage::new(&pool).await;
    let (mut socket, session) = stage.opened("claude_code").await;
    stage
        .says(
            json!({ "type": "loginStep", "login": session, "state": "challenge",
            "url": CLAUDE }),
        )
        .await;
    let shown = step(&mut socket).await;
    assert_eq!(
        (&shown["url"], &shown["code"]),
        (&json!(CLAUDE), &Value::Null)
    );

    let own = stage.bots.token.clone();
    let other = stage.bots.hub.token().await;
    let refused = stage.reply(&other, &session, "zq-code").await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    let bad = stage.reply(&own, &session, "two\nlines").await;
    assert_eq!(code(&bad), "VALIDATION", "{bad}");
    let given = stage.reply(&own, &session, "zq-code#state").await;
    assert_eq!(given["data"]["replyHubAgentSignIn"], true, "{given}");
    let heard = stage.hears().await;
    assert_eq!(
        heard,
        json!({ "type": "loginReply", "login": session, "code": "zq-code#state" })
    );
    stage
        .says(json!({ "type": "loginStep", "login": session, "state": "checking" }))
        .await;
    assert_eq!(step(&mut socket).await["state"], "CHECKING");
    stage.says(done(&session, "{\"file\":\"zq-file\"}")).await;
    assert_eq!(step(&mut socket).await["state"], "SUCCEEDED");

    let late = stage.reply(&own, &session, "zq-code").await;
    assert_eq!(late["data"]["replyHubAgentSignIn"], false, "{late}");
    let audit: Vec<String> = sqlx::query_scalar(
        "SELECT change::text FROM events.audit_log UNION ALL SELECT message FROM events.event_log",
    )
    .fetch_all(&pool)
    .await
    .expect("read");
    for text in audit.iter().chain([&logs.text()]) {
        assert!(
            !text.contains("zq-") && !text.contains("claude.com"),
            "{text}"
        );
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn it_3_a_failed_sign_in_and_a_false_page_leave_the_copy(pool: PgPool) {
    let mut stage = Stage::new(&pool).await;
    let before = held(&pool).await;
    let false_page = |session: &str| {
        json!({ "type": "loginStep", "login": session, "state": "challenge",
            "url": "https://auth.openai.com.evil.example/codex/device", "code": "AB12-CD34E" })
    };
    let ended = |session: &str| json!({ "type": "loginStep", "login": session, "state": "failed" });
    let no_object = |session: &str| done(session, "not json");
    let answers: [&dyn Fn(&str) -> Value; 3] = [&false_page, &ended, &no_object];
    for answer in answers {
        let (mut socket, session) = stage.opened("codex").await;
        stage.says(answer(&session)).await;
        let last = step(&mut socket).await;
        assert_eq!(last["state"], "FAILED");
        assert_eq!(
            last["url"],
            Value::Null,
            "a false page never reaches the client"
        );
        let cancel = stage.hears().await;
        assert_eq!(
            cancel,
            json!({ "type": "loginCancel", "login": session }),
            "the runner ends what is left"
        );
    }
    assert_eq!(held(&pool).await, before);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_341_a_sign_in_with_a_label_adds_an_account_and_one_with_its_id_renews_it(
    pool: PgPool,
) {
    let mut stage = Stage::new(&pool).await;
    let own = stage.bots.token.clone();
    let work = json!({ "program": "codex", "label": " Work " });
    let (mut socket, session) = stage.opened_with(work.clone()).await;
    stage.says(done(&session, "{\"work\":1}")).await;
    assert_eq!(step(&mut socket).await["state"], "SUCCEEDED");
    drop(socket);
    assert_eq!(
        stage.hears().await["type"],
        "loginCancel",
        "its client went"
    );
    let list = "{ hubAgentAccounts(program: \"codex\") { id label kind isDefault } }";
    let listed = stage.bots.post(list, json!({})).await;
    let accounts = &listed["data"]["hubAgentAccounts"];
    assert_eq!(accounts[0]["label"], "Account 1", "{listed}");
    assert_eq!(accounts[0]["isDefault"], true, "the first one stays it");
    assert_eq!(
        (&accounts[1]["label"], &accounts[1]["kind"]),
        (&json!("Work"), &json!("HUB_SIGN_IN")),
        "{listed}"
    );

    let taken = stage.subscribe_with(&own, work).await;
    assert_eq!(refusal(taken).await, "VALIDATION", "the label is taken");
    let id = accounts[1]["id"].clone();
    let both = json!({ "program": "codex", "account": id, "label": "Other" });
    let both = stage.subscribe_with(&own, both).await;
    assert_eq!(refusal(both).await, "VALIDATION");
    let other_program = json!({ "program": "claude_code", "account": id });
    let other_program = stage.subscribe_with(&own, other_program).await;
    assert_eq!(refusal(other_program).await, "VALIDATION");

    let again = json!({ "program": "codex", "account": id });
    let (mut socket, session) = stage.opened_with(again).await;
    stage.says(done(&session, "{\"work\":2}")).await;
    assert_eq!(step(&mut socket).await["state"], "SUCCEEDED");
    let named = id.as_str().and_then(|id| id.parse().ok());
    let kept = start_sign_in(&pool, &test_vault(), (Program::Codex, named))
        .await
        .expect("it opens for its account");
    assert_eq!(kept.bytes.expose(), b"{\"work\":2}");
    assert_eq!(held(&pool).await.len(), 2, "no third account");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn it_3_one_sign_in_of_a_program_and_it_ends_with_its_client(pool: PgPool) {
    let mut stage = Stage::new(&pool).await;
    let (socket, session) = stage.opened("codex").await;
    let own = stage.bots.token.clone();
    let second = stage.subscribe(&own, "codex").await;
    assert_eq!(refusal(second).await, "CONFLICT");
    drop(socket);
    let cancel = stage.hears().await;
    assert_eq!(cancel, json!({ "type": "loginCancel", "login": session }));

    let (mut socket, _) = stage.opened("codex").await;
    drop(std::mem::replace(
        &mut stage.runner,
        UnixStream::pair().expect("a pair").0,
    ));
    assert_eq!(
        step(&mut socket).await["state"],
        "FAILED",
        "the channel to the runner ended"
    );
    for _ in 0..100 {
        if stage.bots.post("{ hubRunner { state } }", json!({})).await["data"]["hubRunner"]["state"]
            == "DOWN"
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let down = stage.subscribe(&own, "codex").await;
    assert_eq!(refusal(down).await, "UNAVAILABLE");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn it_3_only_the_person_in_the_app_or_a_browser_may_sign_the_hub_in(pool: PgPool) {
    let mut stage = Stage::new(&pool).await;
    let (_socket, session) = stage.opened("codex").await;
    let key = stage.bots.key("WRITE").await;
    let command_line = stage.bots.command_line().await;
    for token in [&key, &command_line] {
        let refused = stage.subscribe(token, "claude_code").await;
        assert_eq!(refusal(refused).await, "FORBIDDEN");
        let refused = stage.reply(token, &session, "code").await;
        assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    }
    let agent = stage
        .bots
        .as_agent(REPLY, json!({ "session": session, "code": "code" }))
        .await;
    assert_eq!(code(&agent), "FORBIDDEN", "{agent}");
}
