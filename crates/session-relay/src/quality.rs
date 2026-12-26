//! The numbers that the relay hears of a session (RA-067). They hold no session content (RA-008).

use serde::{Deserialize, Serialize};

/// The client's own measures of its last second (K4 Section 4, `0.,7.quality,...;`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientReport {
    /// From the tunnel's `ping`; `None` when no answer came in that second.
    pub hub_round_trip_ms: Option<u32>,
    pub frames: u32,
    pub dropped_frames: u32,
    pub bytes: u32,
}

/// One `lag` of Anima's gateway (K4 Section 4): the round trip and the processing lag in ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayLag {
    pub round_trip_ms: u32,
    pub processing_ms: u32,
}
