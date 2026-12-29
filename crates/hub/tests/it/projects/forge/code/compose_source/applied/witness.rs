//! H171: reproduce the stale H87 SHA after a restore, with the real claim, report and read.
//! The verdicts test a model of the proposed check (`candidate`), not production code. The
//! model assumes a correct, current machine receipt, no other writer during a copy or restore,
//! one Hub, and a Hub clock that does not go back. Section 11 of
//! docs/research/hosting/h171-applied-continuity.md lists each assumption. Delete this module
//! when the tests of the real check land. The read stays disabled outside test builds.

mod candidate;

use candidate::{Receipt, Verdict, Withheld, back_up, restore_ledger, restore_records, verdict};

use super::continuity::retire_restored_evidence;
use super::{
    COMPOSE, ENVIRONMENT, Fixture, PVE_01, PgPool, QUEUE, StatusCode, TimeDelta, Value,
    application, json, queue, sha, stage,
};

const BACK: &str = "mutation($app: ID!) { queueApplicationBack(applicationId: $app) { id } }";

async fn installed(pool: &PgPool) -> (Fixture, String, Receipt) {
    let fixture = Fixture::new(pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let app = application(&queue(&fixture.forge, "main", "PINNED").await);
    let item = fixture.start("application_apply").await;
    fixture.done(&item).await;
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    (fixture, app, Receipt::finished(&item))
}

async fn queue_back(fixture: &Fixture, app: &str) {
    let queued = fixture.forge.kit.post(BACK, json!({"app": app})).await;
    assert!(
        queued["data"]["queueApplicationBack"]["id"].is_string(),
        "{queued}"
    );
}

/// A Back that the machine claims one second after the Apply, and runs to `finishing`.
async fn later_back(fixture: &Fixture, app: &str) -> Value {
    queue_back(fixture, app).await;
    fixture.daemons.clock.advance(TimeDelta::seconds(1));
    fixture.start("application_back").await
}

async fn check(pool: &PgPool, fixture: &Fixture, app: &str, machine: Option<Receipt>) -> Verdict {
    let read = fixture.read(app, PVE_01, None).await;
    verdict(pool, (app, PVE_01), (&read, machine)).await
}

fn withheld(reason: Withheld) -> Verdict {
    Verdict::Withheld(reason)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h171_a_restore_revives_the_old_sha_and_only_the_receipt_sees_past_the_ledger(
    pool: PgPool,
) {
    let (fixture, app, applied) = installed(&pool).await;
    back_up(&pool).await;
    let rollback = later_back(&fixture, &app).await;
    fixture.done(&rollback).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());

    restore_records(&pool).await;
    // Reproduction (R-907): the H89 claim and the H87 record agree again after the Back.
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    // The job ledger withholds it alone, even with a machine receipt that agrees.
    let ledger_only = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(ledger_only, withheld(Withheld::LaterWork));

    restore_ledger(&pool).await;
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    // Negative control: with the ledger restored too, no Hub record shows the Back.
    let hub_only = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(hub_only, Verdict::Verified(sha(7)));
    // The machine keeps its receipt outside the restore, and it names the Back.
    let receipt = check(&pool, &fixture, &app, Some(Receipt::finished(&rollback))).await;
    assert_eq!(receipt, withheld(Withheld::MachineDiffers));

    // The H87 record has no foreign key to the ledger. A settled job that the ledger does not
    // hold withholds the commit.
    sqlx::query(
        "DELETE FROM jobs.jobs WHERE id = (SELECT job_id FROM jobs.application_repository_source
         WHERE application_id = $1::uuid)",
    )
    .bind(&app)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    let unknown = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(unknown, withheld(Withheld::LaterWork));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h171_a_writer_without_either_stamp_shows_a_stale_sha_that_the_ledger_withholds(
    pool: PgPool,
) {
    let (fixture, app, applied) = installed(&pool).await;
    back_up(&pool).await;
    queue_back(&fixture, &app).await;
    // The tie case: the Back is claimed at the same instant as the Apply.
    let rollback = fixture.claim("application_back", false).await;
    // A writer that has neither stamp claims the Back and writes neither record.
    restore_records(&pool).await;
    // Reproduction: the old SHA stays visible while the machine runs the Back.
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    let claimed = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(claimed, withheld(Withheld::WorkPending));
    fixture
        .advance_to_finishing("application_back", &rollback)
        .await;
    let running = check(&pool, &fixture, &app, Some(Receipt::running(&rollback))).await;
    assert_eq!(running, withheld(Withheld::WorkPending));

    fixture.done(&rollback).await;
    // Reproduction: the old SHA stays visible after the machine finished the Back.
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    // An equal claim time counts as later work.
    let finished = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(finished, withheld(Withheld::LaterWork));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h171_a_late_done_for_a_restored_attempt_settles_a_sha_that_the_receipt_withholds(
    pool: PgPool,
) {
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let app = application(&queue(&fixture.forge, "main", "PINNED").await);
    let item = fixture.start("application_apply").await;
    // The backup holds the attempt while it finishes, with its lease.
    back_up(&pool).await;
    let report = fixture.done(&item).await;
    let rollback = later_back(&fixture, &app).await;
    fixture.done(&rollback).await;

    restore_ledger(&pool).await;
    restore_records(&pool).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    // The machine sends its Done again after a lost reply, with a new signature.
    let late = fixture.post("report", report).await;
    assert_eq!(late.0, StatusCode::OK, "{late:?}");
    // Reproduction: the restored attempt settles, but the machine runs the Back's images.
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));
    let hub_only = check(&pool, &fixture, &app, Some(Receipt::finished(&item))).await;
    assert_eq!(hub_only, Verdict::Verified(sha(7)));
    let receipt = check(&pool, &fixture, &app, Some(Receipt::finished(&rollback))).await;
    assert_eq!(receipt, withheld(Withheld::MachineDiffers));
}

async fn requeue(fixture: &Fixture, app: &str, commit: &str) {
    let input = json!({"input": {"applicationId": app, "deviceId": PVE_01,
        "repository": fixture.forge.repository, "path": "deploy/compose.yaml", "ref": commit,
        "follow": "PINNED", "environmentFile": ENVIRONMENT}});
    let queued = fixture.forge.kit.post(QUEUE, input).await;
    assert_eq!(application(&queued), app);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h171_after_recovery_only_a_new_settlement_with_its_own_receipt_qualifies(pool: PgPool) {
    let (fixture, app, applied) = installed(&pool).await;
    let unconfirmed = check(&pool, &fixture, &app, None).await;
    assert_eq!(unconfirmed, withheld(Withheld::MachineUnconfirmed));
    let confirmed = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(confirmed, Verdict::Verified(sha(7)));

    assert!(retire_restored_evidence(&pool).await.unwrap());
    // A receipt can only withhold. It never brings back a retired record.
    let retired = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(retired, withheld(Withheld::NoRepositoryApply));

    stage(&fixture.forge, &sha(8), COMPOSE);
    requeue(&fixture, &app, &sha(8)).await;
    fixture.daemons.clock.advance(TimeDelta::seconds(1));
    let item = fixture.start("application_apply").await;
    fixture.done(&item).await;
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(8));
    // Until the next claim of the machine, its last receipt says that the Apply runs.
    let running = check(&pool, &fixture, &app, Some(Receipt::running(&item))).await;
    assert_eq!(running, withheld(Withheld::WorkPending));
    let older = check(&pool, &fixture, &app, Some(applied)).await;
    assert_eq!(older, withheld(Withheld::MachineDiffers));
    let current = check(&pool, &fixture, &app, Some(Receipt::finished(&item))).await;
    assert_eq!(current, Verdict::Verified(sha(8)));

    // Work that only waits in the queue has not changed the machine.
    stage(&fixture.forge, &sha(9), COMPOSE);
    requeue(&fixture, &app, &sha(9)).await;
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(8));
    let queued = check(&pool, &fixture, &app, Some(Receipt::finished(&item))).await;
    assert_eq!(queued, Verdict::Verified(sha(8)));
}
