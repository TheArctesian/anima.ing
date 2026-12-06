//! A node offers one operator-selected phone and rechecks it on the same authenticated socket.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::wire::DevicePlatform;

pub const PATH: &str = "/work/v1/test-phone-selection";
pub const PROTOCOL: &str = "anima-phone-selection.v1";
pub const OFFER_SECONDS: u64 = 90;
pub const MAX_MESSAGE: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Offered {
    pub selection: Uuid,
    pub phone: Uuid,
    pub platform: DevicePlatform,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum HubReply {
    Ready { expires_at: DateTime<Utc> },
    Check { selection: Uuid, nonce: Uuid },
    Done { enrolled: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rechecked {
    pub nonce: Uuid,
    pub eligible: bool,
}
