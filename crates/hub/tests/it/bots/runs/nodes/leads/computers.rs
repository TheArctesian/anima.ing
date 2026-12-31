//! The ports of a test of leads: a hub where no bot leads, and computers that are too old for the tools.

use anima_hub::{
    fleet::bots::{
        model::Program,
        runs::{LeadCause, Leads, LeadsFailed, Led},
        schedule::{Node, NodeUnreadable, Nodes, Start, Window},
    },
    ids::{BotId, DeviceId},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::bots::runs::READY;

/// No bot leads a workstream.
pub(in crate::bots::runs) struct NoLeads;

#[async_trait::async_trait]
impl Leads for NoLeads {
    async fn led(&self, _: BotId, _: LeadCause) -> Result<Led, LeadsFailed> {
        Ok(Led::None)
    }

    async fn bind(&self, _: Uuid, _: BotId, _: LeadCause) -> Result<Led, LeadsFailed> {
        Ok(Led::None)
    }

    async fn started(&self, _: &mut PgConnection, _: Uuid) -> Result<(), LeadsFailed> {
        Ok(())
    }

    async fn unbind(&self, _: Uuid) {}

    async fn lost(&self, _: Uuid) -> Result<(), LeadsFailed> {
        Ok(())
    }
}

/// Computers that are ready and whose Anima.ing does not know the tools of a lead.
pub(super) struct Outdated;

#[async_trait::async_trait]
impl Nodes for Outdated {
    async fn node(&self, _: DeviceId, _: Start<'_>) -> Result<Node, NodeUnreadable> {
        Ok(READY)
    }

    async fn windows(&self, _: DeviceId, _: Program) -> Result<Vec<Window>, NodeUnreadable> {
        Ok(Vec::new())
    }

    async fn gives_lead_tools(&self, _: DeviceId) -> Result<bool, NodeUnreadable> {
        Ok(false)
    }
}
