//! The validation GraphQL part: `Mutation.validateModelCopy` and `Query.modelCombinations` (K1; task L1-8; CMP-006,
//! RTC-007, PULL-011). The mutation writes the job, the record of the validation, the audit entry of the job and one
//! audit entry of the copy in one transaction. An API key or an agent may ask, with its actor (R-326).

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};

use super::super::validation::{self, Combination};
use super::super::{CopyState, Listed};
use super::{ModelCopyView, asker, device_names, entry, to_graphql};
use crate::{
    api_errors::{ErrorCode, FieldError, begin, coded, commit, internal, invalid, pool},
    fleet::{
        access::Authenticated,
        devices,
        events::{AuditAction, Trail},
    },
    ids::CopyId,
};

/// A variant on the hardware of one machine with the runtime that validated it (RTC-007).
pub struct ModelCombination {
    combination: Combination,
    device_name: String,
}

#[Object]
impl ModelCombination {
    /// The copy of the variant on the machine.
    async fn copy_id(&self) -> ID {
        ID(self.combination.copy.id.to_string())
    }

    /// The address of the variant, `model:tag`.
    async fn variant(&self) -> String {
        self.combination.copy.address()
    }

    async fn model(&self) -> &str {
        &self.combination.copy.model
    }

    async fn device_id(&self) -> ID {
        ID(self.combination.copy.device.to_string())
    }

    async fn device_name(&self) -> &str {
        &self.device_name
    }

    /// The runtime of the server that validated the copy: `llama_server`, `mlx_lm` or `vllm`; null when the hub
    /// did not know it.
    async fn runtime(&self) -> Option<&str> {
        self.combination
            .release
            .as_ref()
            .map(|release| release.runtime.as_str())
    }

    /// The version of that runtime; null when the machine has more than one installed release of it.
    async fn version(&self) -> Option<&str> {
        self.combination
            .release
            .as_ref()
            .and_then(|release| release.version.as_deref())
    }

    /// `metal`, `cuda`, `rocm`, `vulkan` or `cpu`; null when the hub does not know it.
    async fn backend(&self) -> Option<&str> {
        self.combination
            .release
            .as_ref()
            .and_then(|release| release.backend.as_deref())
    }

    /// `VALIDATING`, `VALIDATED`, or `DOWNLOADED` after a failure or a change of the runtime (K11 Section 11).
    async fn state(&self) -> CopyState {
        self.combination.state
    }

    async fn validated_at(&self) -> Option<DateTime<Utc>> {
        self.combination.validated_at
    }
}

#[derive(Default)]
pub struct ValidationQuery;

#[Object]
impl ValidationQuery {
    /// Each combination of a variant, a runtime and a machine that a validation was asked for, with its state
    /// (RTC-007), in the order of the machine, the model and the tag.
    #[graphql(guard = "Authenticated")]
    async fn model_combinations(&self, ctx: &Context<'_>) -> Result<Vec<ModelCombination>> {
        let db = pool(ctx)?;
        let combinations = validation::combinations(db).await.map_err(to_graphql)?;
        let names = device_names(db).await?;
        Ok(combinations
            .into_iter()
            .map(|combination| ModelCombination {
                device_name: names
                    .get(&combination.copy.device)
                    .cloned()
                    .unwrap_or_default(),
                combination,
            })
            .collect())
    }
}

#[derive(Default)]
pub struct ValidationMutation;

#[Object]
impl ValidationMutation {
    /// Validates the copy on the server of its machine that holds it ready: a `model_measure` with a fixed request
    /// of the machine (PULL-011, CMP-006). The copy is `VALIDATING` until the machine reports. A copy that is not
    /// loaded is refused: load it first.
    #[graphql(guard = "Authenticated")]
    async fn validate_model_copy(&self, ctx: &Context<'_>, id: ID) -> Result<ModelCopyView> {
        let id: CopyId = id
            .parse()
            .map_err(|_| invalid(&[FieldError::new("id", "That id is not valid.")]))?;
        let loads = super::super::loads::by_copy(pool(ctx)?)
            .await
            .map_err(to_graphql)?;
        let asker = asker(ctx)?;
        let trail = Trail::from_context(ctx)?;
        let now = trail.now;
        let mut tx = begin(ctx).await?;
        let (copy, _) = validation::validate(&mut tx, (id, &loads), asker, now)
            .await
            .map_err(to_graphql)?;
        let device = devices::get(pool(ctx)?, copy.device)
            .await
            .map_err(internal)?;
        let message = format!("Asked {} to validate {}.", device.name, copy.address());
        let audit = entry(&device, &copy, (AuditAction::Update, message));
        trail.write(&mut tx, audit).await.map_err(internal)?;
        let listed: Option<Listed> = super::super::listed(&mut tx, copy)
            .await
            .map_err(to_graphql)?;
        commit(tx).await?;
        let listed = listed.ok_or_else(|| coded("No such model copy.", ErrorCode::NotFound))?;
        Ok(ModelCopyView::new(listed, device.name))
    }
}
