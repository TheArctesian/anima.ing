//! `importAgentSession` and `removeAgentSessionImport` (K1, Section 6.16.1, OD-THR148 A): a mark on
//! one reference, with its audit entry in the same transaction. Write: each token but an API key
//! of scope READ, which the schema backstop refuses for each mutation.

use async_graphql::{Context, ID, Object, Result};
use serde_json::json;
use uuid::Uuid;

use super::AgentSessionReference;
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal},
    fleet::{
        access::Authenticated,
        agent_threads::sessions::{model::Reference, store},
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
};

#[derive(Default)]
pub struct Mutation;

#[Object(name = "AgentSessionImportMutation")]
impl Mutation {
    /// Puts a session of a node into the inbox of Code (THR-286). The hub keeps the reference
    /// only, never content (THR-287). Importing an imported session returns it unchanged.
    #[graphql(guard = "Authenticated")]
    async fn import_agent_session(
        &self,
        ctx: &Context<'_>,
        reference: ID,
    ) -> Result<AgentSessionReference> {
        let id = reference_id(&reference)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let (row, marked) = store::import(&mut tx, id, trail.now)
            .await
            .map_err(internal)?
            .ok_or_else(unknown)?;
        if marked {
            let entry = entry(&row, (AuditAction::Create, "agent.session.import"));
            trail.write(&mut tx, entry).await.map_err(internal)?;
        }
        commit(tx).await?;
        Ok(row.into())
    }

    /// Takes a session out of the inbox of Code; the session on the node does not change. When
    /// the node no longer lists it, the hub removes the reference. False when it was not
    /// imported.
    #[graphql(guard = "Authenticated")]
    async fn remove_agent_session_import(&self, ctx: &Context<'_>, reference: ID) -> Result<bool> {
        let id = reference_id(&reference)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let (row, was_imported) = store::forget(&mut tx, id)
            .await
            .map_err(internal)?
            .ok_or_else(unknown)?;
        if was_imported {
            let entry = entry(&row, (AuditAction::Delete, "agent.session.forget"));
            trail.write(&mut tx, entry).await.map_err(internal)?;
        }
        commit(tx).await?;
        Ok(was_imported)
    }
}

/// A malformed ID names no reference, as an unknown one (Section 6.16.1, `NOT_FOUND`).
fn reference_id(reference: &ID) -> Result<Uuid> {
    reference.parse().map_err(|_| unknown())
}

fn unknown() -> async_graphql::Error {
    coded("No session reference has this ID.", ErrorCode::NotFound)
}

/// The entry of Section 6.16.1: the reference ID, the device and the program; never the title
/// or any content of the session (THR-287, LOG-007).
fn entry(row: &Reference, (action, name): (AuditAction, &str)) -> TrailEntry {
    let message = if action == AuditAction::Create {
        "A session of an agent program was imported into Code."
    } else {
        "A session of an agent program was taken out of Code."
    };
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: message.to_owned(),
        action,
        target: AuditTarget::Device(row.device_id),
        change: json!({
            "action": name,
            "reference": row.id,
            "deviceId": row.device_id.to_string(),
            "program": row.program,
        }),
    }
}
