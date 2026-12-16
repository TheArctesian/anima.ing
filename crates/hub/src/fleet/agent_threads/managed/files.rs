//! Attachment parts travel in the existing device queue. Bind the encrypted part to
//! the exact peer and request, and keep only its retry fingerprint after delivery.
use super::{Error, Result};
use crate::ids::DeviceId;
use agent_threads::managed::Command;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn unavailable() -> Error {
    Error::Refused("This attachment could not be transferred.")
}

pub(crate) trait PartCipher: Send + Sync {
    fn seal_native(&self, context: &str, bytes: Vec<u8>) -> Option<Vec<u8>>;
    fn read_native(
        &self,
        context: &str,
        bytes: &[u8],
    ) -> Option<agent_threads::control::attach::remote::Part>;
    fn seal_part(&self, device: DeviceId, request: Uuid, bytes: Vec<u8>) -> Option<Vec<u8>>;
    fn read_part(&self, device: DeviceId, request: Uuid, bytes: &[u8]) -> Option<Command>;
}

pub(super) fn payload(
    device: DeviceId,
    command: &Command,
    vault: Option<&dyn PartCipher>,
) -> Result<Value> {
    if !command.is_upload() {
        return Ok(serde_json::to_value(command)?);
    }
    let bytes = serde_json::to_vec(command)?;
    let fingerprint = STANDARD.encode(Sha256::digest(&bytes));
    let sealed = vault
        .ok_or_else(unavailable)?
        .seal_part(device, command.request, bytes)
        .ok_or_else(unavailable)?;
    let result = json!({"part": STANDARD.encode(sealed), "fingerprint": fingerprint});
    if serde_json::to_vec(&result)?.len() > 65_500 {
        return Err(unavailable());
    }
    Ok(result)
}

pub(super) fn same(held: &Value, proposed: &Value) -> bool {
    if let Some(hash) = proposed.get("fingerprint") {
        held.get("fingerprint") == Some(hash)
    } else {
        held == proposed
    }
}

pub(super) fn open(
    vault: &dyn PartCipher,
    device: DeviceId,
    id: Uuid,
    value: Value,
) -> Result<Command> {
    let Some(part) = value.get("part").and_then(Value::as_str) else {
        let cmd: Command = serde_json::from_value(value)?;
        if cmd.is_upload() {
            return Err(unavailable());
        }
        return Ok(cmd);
    };
    let encoded = STANDARD.decode(part).map_err(|_| unavailable())?;
    let command = vault
        .read_part(device, id, &encoded)
        .ok_or_else(unavailable)?;
    if !command.is_upload() || command.request != id || !command.fits() {
        return Err(unavailable());
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_threads::control::{Action, Outcome};

    #[test]
    fn upload_is_sealed_and_retries_are_bound_to_one_device_and_body() {
        let vault = crate::schema::managed_files::test_cipher();
        let device = DeviceId::from(Uuid::now_v7());
        let mut cmd = Command {
            request: Uuid::now_v7(),
            workspace: Uuid::now_v7(),
            generation: 1,
            principal: Uuid::now_v7(),
            action: Action::Attach {
                thread: Uuid::now_v7(),
                draft: true,
                name: "fixture.png".into(),
                mime: "image/png".into(),
                size: 6,
                bytes: "QUJDREVG".into(),
            },
        };
        assert!(cmd.fits());
        assert!(!cmd.accepts(&Outcome::Ok));
        assert!(cmd.accepts(&Outcome::Attached {
            id: Uuid::now_v7(),
            received: 6
        }));
        let held = payload(device, &cmd, Some(&vault)).unwrap();
        assert!(!held.to_string().contains("fixture.png"));
        assert!(!held.to_string().contains("QUJDREVG"));
        assert!(same(&held, &payload(device, &cmd, Some(&vault)).unwrap()));
        assert!(open(&vault, device, cmd.request, held.clone()).is_ok());
        assert!(
            open(
                &vault,
                DeviceId::from(Uuid::now_v7()),
                cmd.request,
                held.clone()
            )
            .is_err()
        );
        assert!(open(&vault, device, Uuid::now_v7(), held.clone()).is_err());
        cmd.generation += 1;
        assert!(!same(&held, &payload(device, &cmd, Some(&vault)).unwrap()));
    }
}

#[cfg(all(test, unix))]
mod queue {
    use super::*;
    use crate::fleet::agent_threads::managed::{poll, provider_login::tests::Workspace, store};
    use agent_threads::{
        control::{Action, Outcome},
        managed::{Offer, Poll, Report, servers::ServerPoll},
    };
    use sqlx::PgPool;

    fn request(row: &Workspace, reports: Vec<Report>) -> ServerPoll {
        ServerPoll {
            poll: Poll {
                device: row.device.into(),
                workspaces: vec![Offer {
                    workspace: row.id,
                    generation: 1,
                    ready: true,
                }],
                reports,
            },
            servers: vec![],
        }
    }

    #[sqlx::test(
        migrator = "crate::MIGRATIONS",
        fixtures(path = "../../../../tests/fixtures", scripts("devices"))
    )]
    async fn encrypted_file_queue_rejects_other_people_and_forgets_completed_data(pool: PgPool) {
        let row = Workspace::seed(&pool).await;
        let vault = crate::schema::managed_files::test_cipher();
        let mut tx = pool.begin().await.unwrap();
        let mut cmd = upload(&row);
        let time = (row.now, Some(&vault as &dyn PartCipher));
        assert!(
            store::enqueue(&mut tx, row.device, &cmd, time)
                .await
                .is_err()
        );
        cmd.principal = row.principal;
        assert!(
            store::enqueue(&mut tx, row.device, &cmd, time)
                .await
                .unwrap()
        );
        let next = poll(
            &mut tx,
            row.device,
            request(&row, vec![]),
            (row.now, &vault),
        )
        .await
        .unwrap();
        assert_eq!(next.command.unwrap().request, cmd.request);
        let report = Report {
            request: cmd.request,
            workspace: row.id,
            generation: 1,
            principal: row.principal,
            result: Some(Outcome::Attached {
                id: Uuid::now_v7(),
                received: 3,
            }),
        };
        let next = poll(
            &mut tx,
            row.device,
            request(&row, vec![report]),
            (row.now, &vault),
        )
        .await
        .unwrap();
        assert_eq!(next.acknowledged, vec![cmd.request]);
        assert!(
            !store::enqueue(&mut tx, row.device, &cmd, time)
                .await
                .unwrap()
        );
        let held: Value =
            sqlx::query_scalar("SELECT payload FROM agent_threads.commands WHERE request=$1")
                .bind(cmd.request)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert!(held.get("part").is_none() && held.get("fingerprint").is_some());
    }

    fn upload(row: &Workspace) -> Command {
        Command {
            request: Uuid::now_v7(),
            workspace: row.id,
            generation: 1,
            principal: Uuid::now_v7(),
            action: Action::Attach {
                thread: Uuid::now_v7(),
                draft: true,
                name: "sample.txt".into(),
                mime: "text/plain".into(),
                size: 3,
                bytes: "QUJD".into(),
            },
        }
    }

    #[sqlx::test(
        migrator = "crate::MIGRATIONS",
        fixtures(path = "../../../../tests/fixtures", scripts("devices"))
    )]
    async fn session_resume_is_bound_to_account_and_generation(pool: PgPool) {
        let row = Workspace::seed(&pool).await;
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO agent_threads.commands
          (request,device_id,workspace,generation,principal,payload,state,created_at,expires_at)
          VALUES ($1,$2,$3,1,$4,$5,'queued',$6,$6 + interval '1 minute')",
        )
        .bind(id)
        .bind(row.device)
        .bind(row.id)
        .bind(row.principal)
        .bind(json!({"action":{"call":"start","program":"codex"}}))
        .bind(row.now)
        .execute(&pool)
        .await
        .unwrap();
        let read = async |who| {
            store::workspaces(&pool, row.device, row.now, who)
                .await
                .unwrap()[0]["session"]
                .clone()
        };
        assert_eq!(read(Some(row.principal)).await["pending"], true);
        assert_eq!(read(None).await, Value::Null);
        assert_eq!(read(Some(Uuid::now_v7())).await, Value::Null);
        sqlx::query(
            "UPDATE agent_threads.commands SET state='completed',result=$2 WHERE request=$1",
        )
        .bind(id)
        .bind(json!({"outcome":"started","thread":id}))
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(
            read(Some(row.principal)).await,
            json!({"request":id,"pending":false,"program":"codex"})
        );
        sqlx::query("UPDATE agent_threads.workspaces SET generation=2 WHERE workspace=$1")
            .bind(row.id)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(read(Some(row.principal)).await, Value::Null);
    }
}
