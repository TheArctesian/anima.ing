//! K1 `Session`; it never exposes the operator id.

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};

use super::quality::{self, SessionQuality};
use crate::{
    fleet::sessions::{EndReason, Protocol, Session},
    scalars::IpAddr,
};

#[Object]
impl Session {
    async fn id(&self) -> ID {
        ID(self.id.to_string())
    }

    async fn device_id(&self) -> Option<ID> {
        self.device.map(|device| ID(device.to_string()))
    }

    /// The device's name when the session started; kept after the device is deleted.
    async fn device_name(&self) -> &str {
        &self.device_name
    }

    async fn protocol(&self) -> Protocol {
        self.protocol
    }

    async fn operator_name(&self) -> &str {
        &self.operator_name
    }

    async fn started_at(&self) -> DateTime<Utc> {
        self.started_at
    }

    async fn ended_at(&self) -> Option<DateTime<Utc>> {
        self.end.map(|end| end.at)
    }

    async fn end_reason(&self) -> Option<EndReason> {
        self.end.map(|end| end.reason)
    }

    /// The address of the computer that started the session (RA-034).
    async fn client_addr(&self) -> IpAddr {
        IpAddr(self.client)
    }

    /// Live: the newest numbers and the path now. Ended: the mean of each number (RA-067,
    /// CMD-043). Null before the first number, and for a session with no number.
    async fn quality(&self, ctx: &Context<'_>) -> Result<Option<SessionQuality>> {
        quality::of(ctx, self).await
    }
}
