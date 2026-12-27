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
    sqlx::query_as("SELECT program, device_id FROM bots.hub_sign_ins ORDER BY program")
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
    let kept = start_sign_in(&pool, &test_vault(), Program::Codex)
        .await
        .expect("it opens as a sign-in of the hub");
    assert_eq!(kept.bytes.expose(), b"{\"own\":1}");
    let entry: (Value, String) = sqlx::query_as(
        "SELECT change, actor_kind FROM events.audit_log \
         WHERE change->>'action' = 'agent.sign_in.create'",
    )
    .fetch_one(&pool)
    .await
    .expect("one entry");
    assert_eq!(
        entry.0,
        json!({ "action": "agent.sign_in.create", "program": "codex", "revision": kept.copy })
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
