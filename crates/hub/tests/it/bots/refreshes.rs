//! The refresh and the end of a copied sign-in on the hub (K12 Section 8, task TH218): the first
//! refresh of a revision wins, a hostile refresh is refused, the copy goes with the daemon token of
//! its node, and no byte of a sign-in reaches a log or an audit entry (LOG-007).

use std::{fmt::Write as _, sync::Arc};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{
        bots::{
            model::Program,
            runner::{refreshes::Keeping, start_sign_in},
            sign_ins::{self, Refreshed},
        },
        events::{Bus, process_log},
    },
    ids::AgentAccountId,
};
use anima_runner_channel::{
    message::{
        InstallOutcome, Program as ChannelProgram, Version,
        from_runner::{Installed, Refresh},
    },
    secret,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{Bots, DEVICE, plant};
use crate::{
    hub::{start, test_vault},
    logs::Capture,
};

const MARKER: &str = "zq-refreshed-marker-7731";

fn keeping(pool: &PgPool) -> Keeping {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    Keeping {
        db: pool.clone(),
        vault: test_vault(),
        bus: Bus::new(16),
        clock,
    }
}

fn refresh(copy: u64, bytes: &[u8]) -> Refresh {
    Refresh {
        run: Uuid::now_v7(),
        program: ChannelProgram::Codex,
        copy,
        sign_in: secret::SignIn::new(Zeroizing::new(bytes.to_vec())).expect("1 byte to 64 KiB"),
        last: false,
    }
}

async fn revision(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT copy FROM bots.agent_account_values")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The default account of Codex, which [`plant`] gave the sign-in.
async fn codex(pool: &PgPool) -> AgentAccountId {
    sqlx::query_scalar("SELECT id FROM bots.agent_accounts WHERE program = 'codex' AND is_default")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn entries(pool: &PgPool, action: &str) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT change - 'accountId' FROM events.audit_log WHERE change->>'action' = $1",
    )
    .bind(action)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th218_the_first_refresh_of_a_revision_wins_and_the_next_run_gets_it(pool: PgPool) {
    plant(&pool, Program::Codex, DEVICE, b"{\"old\":1}").await;
    let keeping = keeping(&pool);
    let account = codex(&pool).await;
    let first = format!("{{\"token\":\"{MARKER}\"}}");

    let kept = keeping.refresh(account, refresh(1, first.as_bytes())).await;
    assert!(matches!(kept, Refreshed::Kept { copy: 2, .. }), "{kept:?}");
    let late = keeping
        .refresh(account, refresh(1, b"{\"second\":1}"))
        .await;
    assert_eq!(late, Refreshed::Stale, "a different run refreshed first");
    assert_eq!(revision(&pool).await, 2);

    let next = start_sign_in(&pool, &test_vault(), (Program::Codex, None))
        .await
        .unwrap();
    assert_eq!(next.copy, 2);
    assert_eq!(next.bytes.expose(), first.as_bytes());
    assert_eq!(
        entries(&pool, "agent.sign_in.refresh").await,
        [
            json!({ "action": "agent.sign_in.refresh", "program": "codex", "deviceId": DEVICE,
            "revision": 2 })
        ],
        "one entry, for the refresh that the hub kept"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th218_a_hostile_refresh_is_refused_and_the_copy_stays(pool: PgPool) {
    plant(&pool, Program::Codex, DEVICE, b"{\"old\":1}").await;
    let keeping = keeping(&pool);
    let account = codex(&pool).await;
    for (copy, bytes) in [
        (1, &b"[1, 2]"[..]),
        (1, b"{\"a\":1} trailing"),
        (1, b"\xff\xfe"),
        (1, b"{\"open\":"),
        (9, b"{\"ahead\":1}"),
    ] {
        let outcome = keeping.refresh(account, refresh(copy, bytes)).await;
        assert_eq!(outcome, Refreshed::Refused, "{bytes:?} at {copy}");
    }
    assert_eq!(revision(&pool).await, 1);
    let copy = start_sign_in(&pool, &test_vault(), (Program::Codex, None))
        .await
        .unwrap();
    assert_eq!(copy.bytes.expose(), b"{\"old\":1}");

    sqlx::query("DELETE FROM bots.agent_account_values")
        .execute(&pool)
        .await
        .unwrap();
    let removed = keeping.refresh(account, refresh(1, b"{\"after\":1}")).await;
    assert_eq!(removed, Refreshed::Refused, "a removed copy");
    assert_eq!(
        entries(&pool, "agent.sign_in.refresh").await,
        Vec::<Value>::new()
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn th218_a_revoke_of_the_daemon_token_removes_the_copy_of_that_node(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let revoked = bots
        .post(
            "mutation($id: ID!) { revokeDaemonToken(deviceId: $id) { id } }",
            json!({ "id": DEVICE }),
        )
        .await;
    assert_eq!(
        revoked["data"]["revokeDaemonToken"]["id"], DEVICE,
        "{revoked}"
    );
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM bots.agent_account_values")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    assert_eq!(
        entries(&pool, "agent.sign_in.remove").await,
        [
            json!({ "action": "agent.sign_in.remove", "program": "codex", "deviceId": DEVICE,
            "cause": "device_revoked" })
        ]
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th218_no_log_or_audit_entry_holds_a_refreshed_sign_in(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    plant(&pool, Program::Codex, DEVICE, b"{\"old\":1}").await;
    let keeping = keeping(&pool);
    let account = codex(&pool).await;
    let bytes = format!("{{\"token\":\"{MARKER}\"}}");
    for copy in [1, 1, 7] {
        keeping
            .refresh(account, refresh(copy, bytes.as_bytes()))
            .await;
    }
    keeping
        .refresh(account, refresh(2, format!("[\"{MARKER}\"]").as_bytes()))
        .await;

    let mut written = capture.text();
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log UNION ALL \
         SELECT action || ' ' || change::text FROM events.audit_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for row in &stored {
        writeln!(written, "{row}").unwrap();
    }
    assert!(
        stored
            .iter()
            .any(|row| row.contains("agent.sign_in.refresh")),
        "the kept refresh wrote its entry: {stored:?}"
    );
    assert!(
        !written.contains(MARKER),
        "a log line or entry holds the sign-in"
    );
    let sealed: Vec<u8> = sqlx::query_scalar("SELECT ciphertext FROM bots.agent_account_values")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        !sealed
            .windows(MARKER.len())
            .any(|part| part == MARKER.as_bytes()),
        "the refreshed copy is sealed at rest"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th218_two_refreshes_of_one_run_are_kept_in_order_and_an_old_revision_is_stale(
    pool: PgPool,
) {
    plant(&pool, Program::Codex, DEVICE, b"{\"old\":1}").await;
    let keeping = keeping(&pool);
    let account = codex(&pool).await;
    let Refreshed::Kept { copy: second, .. } =
        keeping.refresh(account, refresh(1, b"{\"a\":1}")).await
    else {
        panic!("the first refresh of the run is kept");
    };
    let Refreshed::Kept { copy: third, .. } = keeping
        .refresh(account, refresh(second, b"{\"b\":2}"))
        .await
    else {
        panic!("its second refresh, at the revision of the first, is kept too");
    };
    assert!(third > second, "{third} after {second}");
    assert_eq!(
        keeping.refresh(account, refresh(1, b"{\"c\":3}")).await,
        Refreshed::Stale,
        "a different run that still holds the first revision"
    );
    let next = start_sign_in(&pool, &test_vault(), (Program::Codex, None))
        .await
        .unwrap();
    assert_eq!(
        (next.copy, next.bytes.expose()),
        (third, &b"{\"b\":2}"[..]),
        "the hub holds the live token of the vendor"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th218_a_new_copy_after_a_removal_never_takes_an_old_revision(pool: PgPool) {
    plant(&pool, Program::Codex, DEVICE, b"{\"old\":1}").await;
    let account = codex(&pool).await;
    let removed = sign_ins::remove_from_device(
        &mut pool.acquire().await.unwrap(),
        (DEVICE.parse().unwrap(), None),
        start(),
    )
    .await
    .unwrap()
    .remove(0);
    plant(&pool, Program::Codex, DEVICE, b"{\"new\":1}").await;
    let again = start_sign_in(&pool, &test_vault(), (Program::Codex, None))
        .await
        .unwrap();
    assert!(
        again.copy > removed.copy,
        "a forgetSignIn of revision {} matches no run of revision {}",
        removed.copy,
        again.copy
    );
    assert_eq!(
        keeping(&pool)
            .refresh(account, refresh(removed.copy, b"{\"late\":1}"))
            .await,
        Refreshed::Stale,
        "a late refresh of the removed copy changes nothing"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn bot_062_an_install_writes_agent_install_with_its_source_and_sha256(pool: PgPool) {
    let sha256 = "ab".repeat(32);
    let installed = Installed {
        request: Uuid::now_v7(),
        program: ChannelProgram::Codex,
        version: Version::new("0.71.0").unwrap(),
        outcome: InstallOutcome::Installed,
        cause: None,
        source: Some("https://vendor.example/install.sh".to_owned()),
        sha256: Some(sha256.clone()),
    };
    keeping(&pool).installed(&installed).await;
    assert_eq!(
        entries(&pool, "agent.install").await,
        [json!({
            "action": "agent.install", "program": "codex", "version": "0.71.0",
            "outcome": "installed", "cause": null,
            "source": "https://vendor.example/install.sh", "sha256": sha256
        })]
    );
}
