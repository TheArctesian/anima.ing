use chrono::{TimeDelta, TimeZone as _, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::super::input::{
    self, Admission, Attempt as InputAttempt, Check, CurrentObservation, Observation, ResultState,
    admit_in, complete_in,
};
use super::super::{
    Attempt, Caller, Claim, EndReason, Error, Holder, HolderKind, Kind, LeaseScope, Platform,
    PrepareOutcome, Request, Spec, Worker,
};
use super::{edit_in, lock_in};
use crate::clock::{Clock, FixedClock};
use crate::fleet::access::Scope;
use crate::ids::OperatorId;

fn at(minute: i64) -> chrono::DateTime<Utc> {
    Utc.timestamp_opt(1_800_000_000 + minute * 60, 0)
        .single()
        .expect("fixture time")
}

async fn operator(pool: &PgPool) -> Caller {
    let account = Uuid::now_v7().into();
    sqlx::query("INSERT INTO access.operators (id,username,password_hash,created_at) VALUES ($1,'device-test','fixture',now())")
        .bind(account).execute(pool).await.expect("isolated operator row");
    Caller::authenticated(
        Holder {
            account,
            token: Uuid::now_v7().into(),
            kind: HolderKind::Login,
            name: None,
        },
        Scope::Write,
        false,
    )
    .expect("operator")
}

fn requested() -> Request {
    Request {
        request_id: Uuid::now_v7(),
        platform: Platform::Ios,
        kind: Kind::Simulator,
        spec: Spec::IosSimulator {
            runtime: "synthetic-runtime".into(),
            device_type: "synthetic-type".into(),
        },
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn competing_database_transactions_return_one_lease_and_keep_the_first_receipt(pool: PgPool) {
    let holder = operator(&pool).await;
    let account = holder.holder().account;
    assert!(
        lock_in(
            &mut pool.acquire().await.expect("bare pooled connection"),
            account
        )
        .await
        .is_err()
    );
    let first = requested();
    let second = requested();
    let request = |input: Request| {
        let pool = pool.clone();
        let holder = holder.clone();
        async move {
            let mut tx = pool.begin().await.expect("lease transaction");
            let answer = edit_in(&mut tx, account, |book| {
                book.request(&holder, input, Uuid::now_v7(), at(0))
            })
            .await
            .expect("stored outcome");
            tx.commit().await.expect("commit request");
            answer
        }
    };
    let (left, right) = tokio::join!(request(first.clone()), request(second.clone()));
    let (accepted, input) = match (left, right) {
        (Ok(lease), Err(Error::Conflict)) => (lease, first),
        (Err(Error::Conflict), Ok(lease)) => (lease, second),
        other => panic!("expected one accepted lease: {other:?}"),
    };
    let mut tx = pool.begin().await.expect("release transaction");
    edit_in(&mut tx, account, |book| {
        book.release(&holder, accepted.scope, at(1))
    })
    .await
    .expect("write release")
    .expect("release");
    tx.commit().await.expect("commit release");
    assert_eq!(request(input).await, Ok(accepted));
}

async fn ready_lease(pool: &PgPool, caller: &Caller) -> LeaseScope {
    let account = caller.holder().account;
    let mut tx = pool.begin().await.expect("lease preparation transaction");
    let claim = Claim {
        worker: Worker {
            account,
            node: Uuid::now_v7().into(),
        },
        attempt: Attempt {
            job: Uuid::now_v7().into(),
            attempt: 1,
        },
    };
    let scope = edit_in(&mut tx, account, |book| {
        let scope = book
            .request(caller, requested(), Uuid::now_v7(), at(0))?
            .scope;
        book.bind_prepare(scope, claim, at(0))?;
        book.prepare_finished(scope, claim, PrepareOutcome::Ready, at(0))?;
        Ok(scope)
    })
    .await
    .expect("lease row")
    .expect("ready lease");
    tx.commit().await.expect("commit ready lease");
    scope
}

#[sqlx::test(migrations = "./migrations")]
async fn input_receipts_survive_transactions_and_a_lazy_lapse_fences_further_input(pool: PgPool) {
    let holder = operator(&pool).await;
    let scope = ready_lease(&pool, &holder).await;
    let now = at(1) + TimeDelta::nanoseconds(123);
    let observation = Observation {
        scope,
        id: Uuid::now_v7(),
        display: Uuid::now_v7(),
        observed_at: now,
        frame_at: now,
    };
    let request = input::Request {
        id: Uuid::now_v7(),
        observation: observation.id,
        fingerprint: [7; 32],
    };
    let check = Check {
        caller: &holder,
        scope,
        request,
        current: Some(CurrentObservation {
            current_display: observation.display,
            observation,
        }),
    };
    let clock = FixedClock(now);
    let attempt = first_attempt(&pool, check, &clock).await;
    complete_and_replay(&pool, check, &attempt, &clock).await;
    let mut tx = pool.begin().await.expect("lapse transaction");
    assert_eq!(
        admit_in(&mut tx, check, &FixedClock(at(15)))
            .await
            .expect("lapse recorded"),
        Err(Error::Conflict)
    );
    tx.commit()
        .await
        .expect("lazy lapse commits despite refusal");
    assert_lapsed(&pool, &holder, scope).await;
}

async fn first_attempt(pool: &PgPool, check: Check<'_>, clock: &dyn Clock) -> InputAttempt {
    let mut tx = pool.begin().await.expect("operation transaction");
    let Admission::Dispatch(attempt) = admit_in(&mut tx, check, clock)
        .await
        .expect("input receipt")
        .expect("admitted")
    else {
        panic!("first operation has to dispatch")
    };
    tx.commit().await.expect("receipt commits before delivery");
    attempt
}

async fn complete_and_replay(
    pool: &PgPool,
    check: Check<'_>,
    attempt: &InputAttempt,
    clock: &dyn Clock,
) {
    let mut tx = pool.begin().await.expect("result transaction");
    assert_eq!(
        admit_in(&mut tx, check, clock)
            .await
            .expect("stored outcome"),
        Ok(Admission::Existing(ResultState::Pending))
    );
    let changed = Check {
        request: input::Request {
            fingerprint: [9; 32],
            ..check.request
        },
        ..check
    };
    assert_eq!(
        admit_in(&mut tx, changed, clock)
            .await
            .expect("stored digest"),
        Err(Error::Conflict)
    );
    assert_eq!(
        complete_in(&mut tx, attempt, ResultState::PossiblySent, clock)
            .await
            .expect("result written"),
        Ok(ResultState::PossiblySent)
    );
    let other_observation = Check {
        request: input::Request {
            observation: Uuid::now_v7(),
            ..check.request
        },
        ..check
    };
    assert_eq!(
        admit_in(&mut tx, other_observation, clock)
            .await
            .expect("stored observation"),
        Err(Error::Conflict)
    );
    tx.commit().await.expect("commit delivery result");

    let mut tx = pool.begin().await.expect("replay transaction");
    let replay = Check {
        current: None,
        ..check
    };
    assert_eq!(
        admit_in(&mut tx, replay, clock)
            .await
            .expect("stored delivery result"),
        Ok(Admission::Existing(ResultState::PossiblySent))
    );
    tx.commit().await.expect("commit replay");
}

async fn assert_lapsed(pool: &PgPool, caller: &Caller, scope: LeaseScope) {
    let account: OperatorId = caller.holder().account;
    let mut tx = pool.begin().await.expect("read transaction");
    let end = edit_in(&mut tx, account, |book| {
        book.inspect(caller, scope.lease, at(15))
    })
    .await
    .expect("snapshot loads")
    .expect("owned lease")
    .end;
    assert_eq!(end.expect("expiry survived").reason, EndReason::Lapsed);
    tx.commit().await.expect("commit inspection");
}
