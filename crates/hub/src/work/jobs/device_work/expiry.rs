use chrono::{DateTime, Utc};
use daemon_core::wire::WorkType;
use sqlx::PgConnection;

use super::{attempt, enqueue, lease_scope, leases, lock, parameters, worker};
use crate::{
    fleet::{
        device_leases::{PrepareOutcome, ReclaimOutcome},
        events::Operator,
    },
    ids::OperatorId,
    work::jobs::{Error, Job, State, lifecycle, store, trail},
};

pub(in crate::work::jobs) async fn end_lost(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<usize, Error> {
    let mut ended = 0;
    for (account, id) in store::device_work::expired(conn, now).await? {
        lock(conn, account).await?;
        let Some(job) = store::job_locked(conn, id).await? else {
            continue;
        };
        if !store::device_work::timed_out(&job, now) {
            continue;
        }
        expire(conn, account, &job, now).await?;
        ended += 1;
    }
    Ok(ended)
}

async fn expire(
    conn: &mut PgConnection,
    account: OperatorId,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let scope = lease_scope(parameters(job)?.scope());
    let reclaim = job.asked.work_type == WorkType::DeviceReclaim;
    if let Some(node) = job.holder {
        let claim = attempt(worker(account, node), job)?;
        // The lease may already be releasing. In that case the old prepare loses its authority.
        let _ = leases::store::edit_in(conn, account, |book| {
            if reclaim {
                book.reclaim_finished(scope, claim, ReclaimOutcome::Failed, now)
            } else {
                book.prepare_finished(scope, claim, PrepareOutcome::Failed, now)
            }
        })
        .await?;
        let next = lifecycle::orphan(job, now);
        store::save(conn, &next).await?;
        let client = trail::HUB_ADDRESS;
        trail::attempt_ended(
            conn,
            &next,
            (node, "device_attempt_unconfirmed"),
            (client, now),
        )
        .await?;
        if !reclaim {
            enqueue::enqueue_if_releasing(conn, (account, scope), ((Operator::hub(), client), now))
                .await?;
        }
    } else {
        let _ = leases::store::edit_in(conn, account, |book| {
            book.queue_timed_out(account, scope, reclaim, now)
        })
        .await?;
        store::save(
            conn,
            &Job {
                state: State::Failed,
                changed_at: now,
                ended_at: Some(now),
                reason: Some("no eligible device worker within ten minutes".to_owned()),
                ..job.clone()
            },
        )
        .await?;
    }
    Ok(())
}
