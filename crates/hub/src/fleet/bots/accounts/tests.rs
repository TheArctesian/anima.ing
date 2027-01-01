//! The label of an account, and the move of the sign-ins that a hub of before the accounts kept
//! (THR-341, THR-343, task TH255).

use chrono::DateTime;
use sqlx::PgPool;

use super::{Account, Kind, State, label, list, move_earlier};
use crate::{
    fleet::{
        bots::{Error, model::Program, runner::start_sign_in, sign_ins::remove_from_device},
        credentials::{Secret, Vault, test_vault},
    },
    ids::DeviceId,
};

const OLD: &[u8] = b"{\"tokens\":\"zq-before-the-accounts\"}";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

/// Writes a sign-in as a hub of before the accounts sealed it, from `device` or of the hub.
async fn earlier(pool: &PgPool, vault: &Vault, (program, device): (Program, Option<DeviceId>)) {
    let from = device.map_or_else(|| "hub".to_owned(), |device| device.to_string());
    let context = format!("bots.hub_sign_ins:{}:{from}", program.as_str());
    let sealed = vault
        .seal(&Secret::new(OLD.to_vec()), context.as_bytes())
        .unwrap();
    sqlx::query(
        "INSERT INTO bots.hub_sign_ins (program, device_id, copied_at, key_id, nonce, ciphertext) \
         VALUES ($1, $2, now(), $3, $4, $5)",
    )
    .bind(program.as_str())
    .bind(device)
    .bind(sealed.key_id())
    .bind(sealed.nonce())
    .bind(sealed.ciphertext())
    .execute(pool)
    .await
    .unwrap();
}

async fn left(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM bots.hub_sign_ins")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn accounts(pool: &PgPool) -> Vec<Account> {
    let used = list(pool, None).await.unwrap();
    used.into_iter().map(|used| used.account).collect()
}

#[test]
fn thr_341_a_label_has_1_to_40_characters_that_a_person_sees() {
    assert_eq!(label("  Work ").unwrap(), "Work");
    assert_eq!(label("👩\u{200d}💻").unwrap(), "👩\u{200d}💻");
    assert_eq!(label(&"é".repeat(40)).unwrap().chars().count(), 40);
    for bad in [
        "",
        " \t ",
        "a\u{7}b",
        "a\u{200b}b",
        "a\u{202e}b",
        &"é".repeat(41),
    ] {
        assert!(matches!(label(bad), Err(Error::Invalid(_))), "{bad:?}");
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn thr_343_each_earlier_sign_in_becomes_the_default_account_of_its_program(pool: PgPool) {
    let vault = test_vault();
    let device: DeviceId = DEVICE.parse().unwrap();
    earlier(&pool, &vault, (Program::ClaudeCode, Some(device))).await;
    earlier(&pool, &vault, (Program::Codex, None)).await;

    assert_eq!(move_earlier(&pool, &vault).await.unwrap(), 2);

    let moved = accounts(&pool).await;
    let shown: Vec<_> = moved
        .iter()
        .map(|account| (account.program, account.kind, account.device))
        .collect();
    assert_eq!(
        shown,
        [
            (Program::ClaudeCode, Kind::ComputerCopy, Some(device)),
            (Program::Codex, Kind::HubSignIn, None)
        ]
    );
    for account in &moved {
        assert_eq!(account.label, "Account 1");
        assert!(account.is_default);
        assert_eq!(account.state, State::NotUsed);
        let opened = start_sign_in(&pool, &vault, (account.program, None))
            .await
            .unwrap();
        assert_eq!(opened.bytes.expose(), OLD, "a bot goes on with no new step");
    }
    assert_eq!(left(&pool).await, 0);
    assert_eq!(move_earlier(&pool, &vault).await.unwrap(), 0);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn thr_343_a_row_written_after_a_way_back_becomes_a_second_account(pool: PgPool) {
    let vault = test_vault();
    earlier(&pool, &vault, (Program::Codex, None)).await;
    move_earlier(&pool, &vault).await.unwrap();
    earlier(&pool, &vault, (Program::Codex, None)).await;

    assert_eq!(move_earlier(&pool, &vault).await.unwrap(), 1);

    let shown: Vec<_> = accounts(&pool)
        .await
        .into_iter()
        .map(|account| (account.label, account.is_default))
        .collect();
    assert_eq!(
        shown,
        [
            ("Account 1".to_owned(), true),
            ("Account 2".to_owned(), false)
        ]
    );
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn thr_343_a_row_that_does_not_open_stays_and_stops_no_other(pool: PgPool) {
    let vault = test_vault();
    earlier(&pool, &vault, (Program::ClaudeCode, None)).await;
    earlier(&pool, &vault, (Program::Codex, None)).await;
    sqlx::query(
        "UPDATE bots.hub_sign_ins SET nonce = decode(repeat('00', 24), 'hex') \
         WHERE program = 'claude_code'",
    )
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(move_earlier(&pool, &vault).await.unwrap(), 1);

    assert_eq!(left(&pool).await, 1);
    let moved = accounts(&pool).await;
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].program, Program::Codex);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn thr_264_a_sign_out_also_deletes_an_earlier_copy_that_did_not_open(pool: PgPool) {
    let vault = test_vault();
    let device: DeviceId = DEVICE.parse().unwrap();
    earlier(&pool, &vault, (Program::Codex, Some(device))).await;
    let mut conn = pool.acquire().await.unwrap();
    let gone = remove_from_device(&mut conn, (device, None), DateTime::UNIX_EPOCH).await;
    assert_eq!(gone.unwrap(), []);
    assert_eq!(left(&pool).await, 0);
}
