use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use subtle::ConstantTimeEq as _;
use uuid::Uuid;

use crate::fleet::events::AuditAction;

use super::{
    Actor, Error, LaunchReceipt, MutationPace, Owner, Pair, Start, Target, audit,
    pace::{Caller, Lane},
    store,
};

pub(super) const KEY: i16 = 1;

pub(in crate::fleet) async fn start(
    db: &PgPool,
    owner: Owner,
    request: Start,
    actor: (Actor, &MutationPace),
) -> Result<LaunchReceipt, Error> {
    if !request.valid() {
        return Err(Error::malformed());
    }
    let mut tx = db.begin().await?;
    store::lock_id(&mut tx, owner.account, &request.launch.to_string()).await?;
    let receipt = admit_start(&mut tx, owner, &request, actor).await?;
    tx.commit().await?;
    Ok(receipt)
}

async fn admit_start(
    conn: &mut PgConnection,
    owner: Owner,
    request: &Start,
    (actor, pace): (Actor, &MutationPace),
) -> Result<LaunchReceipt, Error> {
    if let Some(receipt) = retry(conn, owner, request).await? {
        return Ok(receipt);
    }
    let caller = if request.unattended {
        Caller::Unattended
    } else {
        Caller::Person
    };
    pace.admit(owner.account, (caller, Lane::Prompt))?;
    store::lock_device(conn, owner.device).await?;
    let at = store::now(conn).await?;
    store::expire_waiting(conn, owner.device, at).await?;
    store::capacity(conn, owner.device, true).await?;
    if store::blocked(conn, owner.device, at).await?
        || !eligible(conn, owner, &request.pair, at).await?
        || (request.unattended && !store::takes_work(conn, owner.device, at).await?)
    {
        return Err(Error::Refused("target_unavailable"));
    }
    let receipt = insert_start(conn, owner, request, at).await?;
    audit::write(
        conn,
        (owner, at),
        actor.clone(),
        (AuditAction::Start, launched(request, &receipt)),
    )
    .await?;
    audit::write(
        conn,
        (owner, at),
        actor,
        (
            AuditAction::Create,
            json!({
                "launch": receipt.launch, "command": receipt.first_command,
                "action": "prompt", "outcome": "waiting",
            }),
        ),
    )
    .await?;
    Ok(receipt)
}

/// The audit change of a launch: never the prompt or a title (K10 Section 6.5 D), with the
/// members of Section 6.16.1 when the start has them.
fn launched(request: &Start, receipt: &LaunchReceipt) -> serde_json::Value {
    let mut change = json!({ "launch": receipt.launch, "action": "launch", "outcome": "queued" });
    if let Some(resume) = &request.resume {
        change["continues"] = json!(resume.reference);
    }
    if request.unattended {
        change["unattended"] = json!(true);
    }
    change
}

async fn retry(
    conn: &mut PgConnection,
    owner: Owner,
    request: &Start,
) -> Result<Option<LaunchReceipt>, Error> {
    let prior = match store::launch(conn, owner.account, request.launch).await {
        Ok(prior) => prior,
        Err(Error::Refused("LAUNCH_UNKNOWN")) => return Ok(None),
        Err(error) => return Err(error),
    };
    if prior.device_id.is_none() {
        return Err(Error::Refused("LAUNCH_CONFLICT"));
    }
    let digest =
        store::fingerprint(conn, prior.key_version, "launch", &(owner.device, request)).await?;
    if !bool::from(prior.fingerprint.as_slice().ct_eq(digest.as_slice())) {
        return Err(Error::Refused("LAUNCH_CONFLICT"));
    }
    retained_receipt(conn, owner, request.launch)
        .await
        .map(Some)
}

async fn insert_start(
    conn: &mut PgConnection,
    owner: Owner,
    request: &Start,
    at: DateTime<Utc>,
) -> Result<LaunchReceipt, Error> {
    let fingerprint = store::fingerprint(conn, KEY, "launch", &(owner.device, request)).await?;
    let (first, work) = (Uuid::now_v7(), Uuid::now_v7());
    sqlx::query(
        "INSERT INTO agent_threads.launches (account_id, launch_id, work_id, device_id,
            first_command, fingerprint, key_version, project, folder, program, access, admitted_at, deadline,
            session, unattended, local_model)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16)",
    )
    .bind(owner.account)
    .bind(request.launch)
    .bind(work)
    .bind(owner.device)
    .bind(first)
    .bind(fingerprint)
    .bind(KEY)
    .bind(request.pair.project.to_string())
    .bind(&request.pair.folder)
    .bind(request.pair.program.word())
    .bind(&request.access)
    .bind(at)
    .bind(at + store::TEN_MINUTES)
    .bind(request.resume.as_ref().map(|resume| &resume.session))
    .bind(request.unattended)
    .bind(&request.local_model)
    .execute(&mut *conn)
    .await?;
    let bytes: i32 = sqlx::query_scalar(
        "SELECT pg_column_size(ROW(account_id, launch_id, work_id, device_id, first_command,
                                   fingerprint, key_version, deadline))
         FROM agent_threads.launches WHERE account_id = $1 AND launch_id = $2",
    )
    .bind(owner.account)
    .bind(request.launch)
    .fetch_one(&mut *conn)
    .await?;
    store::reserve_record(conn, KEY, bytes).await?;
    super::commands::insert_first(
        conn,
        (owner, request.launch, first),
        (&request.prompt, request.files),
        at,
    )
    .await?;
    store::launch(conn, owner.account, request.launch)
        .await
        .map(|row| row.receipt(at))
}

pub(in crate::fleet) async fn launch_receipt(
    db: &PgPool,
    account: Uuid,
    id: Uuid,
) -> Result<LaunchReceipt, Error> {
    let mut tx = db.begin().await?;
    let receipt = match store::launch_device(&mut tx, account, id).await? {
        Some(device) => retained_receipt(&mut tx, Owner { account, device }, id).await?,
        None => super::hub::receipt(&mut tx, account, id).await?,
    };
    tx.commit().await?;
    Ok(receipt)
}

async fn retained_receipt(
    conn: &mut PgConnection,
    owner: Owner,
    id: Uuid,
) -> Result<LaunchReceipt, Error> {
    let eligible = store::lock_receipt_device(conn, owner.device).await?;
    let at = store::now(conn).await?;
    let mut receipt = super::attempt::reconcile(conn, owner, id, at).await?;
    if !eligible {
        receipt.thread = None;
        receipt.binding = "unavailable";
        receipt.cause.get_or_insert("device_unavailable");
    }
    Ok(receipt)
}

pub(in crate::fleet) async fn targets(db: &PgPool, account: Uuid) -> Result<Vec<Target>, Error> {
    let rows: Vec<(Uuid, Value, DateTime<Utc>)> = sqlx::query_as(
        "SELECT offers.device_id, offers.pairs, offers.expires_at
         FROM agent_threads.start_offers offers
         JOIN devices.devices device ON device.id = offers.device_id AND device.metrics_source = 'daemon'
         JOIN metrics.daemons enrolled ON enrolled.device_id = device.id
         LEFT JOIN jobs.machines work ON work.device_id = device.id
         CROSS JOIN (SELECT clock_timestamp() AS at) clock
         WHERE offers.account_id = $1 AND offers.expires_at > clock.at AND enrolled.expires_at > clock.at
           AND NOT COALESCE(work.off_by_operator OR work.off_until > clock.at, false)
         ORDER BY offers.device_id",
    )
    .bind(account)
    .fetch_all(db)
    .await?;
    let mut targets = Vec::new();
    for (device, pairs, expires_at) in rows {
        targets.extend(
            serde_json::from_value::<Vec<Pair>>(pairs)?
                .into_iter()
                .map(|pair| Target {
                    device,
                    pair,
                    expires_at,
                }),
        );
    }
    Ok(targets)
}

/// Whether `device` offered `pair` for a start through the hub, also in an offer that expired:
/// the folder of a bot of Code must be one that its node offered for that program and that
/// project (THR-264, task TH189). It reads the last offer of the device only.
pub(in crate::fleet) async fn offered(
    db: &PgPool,
    device: Uuid,
    pair: &Pair,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT FROM agent_threads.start_offers WHERE device_id = $1 AND pairs @> $2
        )",
    )
    .bind(device)
    .bind(json!([pair]))
    .fetch_one(db)
    .await
}

/// Whether the last claim of `device` said that "Threads may start here" (TH33) is on, with
/// `pair` in its list (K10 Section 6.5): the switch of a node that a bot of Code needs (THR-264,
/// OD-THR133). It reads the last offer, also one that expired, as the device last said it. `None`
/// when the device never offered a start.
pub(in crate::fleet) async fn threads_here(
    db: &PgPool,
    device: Uuid,
    pair: &Pair,
) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT enabled AND pairs @> $2 FROM agent_threads.start_offers WHERE device_id = $1",
    )
    .bind(device)
    .bind(json!([pair]))
    .fetch_optional(db)
    .await
}

pub(super) async fn eligible(
    conn: &mut PgConnection,
    owner: Owner,
    pair: &Pair,
    at: DateTime<Utc>,
) -> Result<bool, Error> {
    let parent = offered_parent(&pair.folder).map(|folder| Pair {
        folder: folder.to_owned(),
        ..pair.clone()
    });
    let offered: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT FROM agent_threads.start_offers
            WHERE device_id = $1 AND account_id = $2 AND expires_at > $3 AND (pairs @> $4 OR pairs @> $5)
        )",
    )
    .bind(owner.device)
    .bind(owner.account)
    .bind(at)
    .bind(json!([pair]))
    .bind(parent.map(|p| json!([p])))
    .fetch_one(&mut *conn)
    .await?;
    Ok(offered && store::credential_is_live(conn, owner.device, at).await?)
}

// The parent must be an exact, live offer for the same project and program.
// A manual target also requires an explicit local folder grant at execution.
fn offered_parent(path: &str) -> Option<&str> {
    use agent_threads::project::phone::{component, parent, workspace_name};
    let (folder, child) = path.rsplit_once('/')?;
    if folder.split('/').any(workspace_name) {
        return parent(path);
    }
    (folder.starts_with('/')
        && component(child)
        && folder[1..]
            .split('/')
            .all(|part| !matches!(part, "" | "." | "..")))
    .then_some(folder)
}

#[test]
fn custom_parent_is_exact_and_does_not_bypass_workspace_limits() {
    assert_eq!(
        offered_parent("/Users/test/My Projects/Clock"),
        Some("/Users/test/My Projects")
    );
    for path in [
        "/Clock",
        "/other/../Clock",
        "/other/.git",
        "/other//child",
        "/Anima-Workspaces/1/2/3/4/5/6/7/8/9",
    ] {
        assert!(offered_parent(path).is_none());
    }
}
