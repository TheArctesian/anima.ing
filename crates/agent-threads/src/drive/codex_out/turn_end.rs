//! The end of a turn of `codex app-server`: how it ended, and if the vendor refused the sign-in
//! (THR-345).

use serde_json::Value;

use super::{
    super::{DriveEvent, TurnOutcome},
    side_chat,
};
use crate::{MAX_TEXT, held};

/// The end of `turn`, and whether it failed because the vendor refused the sign-in.
pub(super) fn read(turn: &Value) -> (DriveEvent, bool) {
    let outcome = match turn["status"].as_str() {
        Some("completed") => TurnOutcome::Completed,
        Some("interrupted") => TurnOutcome::Interrupted,
        _ => TurnOutcome::Failed,
    };
    let refused = outcome == TurnOutcome::Failed && unauthorized(&turn["error"]["codexErrorInfo"]);
    let detail = turn["error"]["message"]
        .as_str()
        .map(|text| held(text, MAX_TEXT));
    let source_turn = (outcome == TurnOutcome::Completed)
        .then(|| turn["id"].as_str().filter(|id| side_chat::turn_id(id)))
        .flatten()
        .map(str::to_owned);
    let end = DriveEvent::TurnEnded {
        outcome,
        source_turn,
        detail,
        refused: 0,
    };
    (end, refused)
}

/// Whether the vendor refused the sign-in: the word `unauthorized`, or the status 401 of a request
/// that failed (`codexErrorInfo` of the schema of `codex app-server`).
fn unauthorized(info: &Value) -> bool {
    info.as_str() == Some("unauthorized")
        || info.as_object().is_some_and(|kinds| {
            kinds
                .values()
                .any(|kind| kind["httpStatusCode"].as_u64() == Some(401))
        })
}
