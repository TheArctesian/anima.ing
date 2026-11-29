use serde::Serialize;

use super::documents::{RevokeModelKey, RotateModelKey, revoke_model_key, rotate_model_key};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;

/// What a change prints: the new version and when the previous key stops.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Changed {
    version: i64,
    created_at: String,
    previous_ends_at: Option<String>,
}

/// A new key; the old key works until `previousEndsAt`.
///
/// # Errors
/// [`Failure`] for a refusal or a missing token.
pub async fn rotate(invocation: &Invocation) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let made = hub
        .run::<RotateModelKey>(rotate_model_key::Variables)
        .await?
        .rotate_model_key;
    let changed = Changed {
        version: made.version,
        created_at: made.created_at,
        previous_ends_at: made.previous_ends_at,
    };
    print(
        invocation,
        &changed,
        "Run `anima model key show` for the new key.",
    )
}

/// A new key; the old key stops at once.
///
/// # Errors
/// [`Failure`] for a refusal or a missing token.
pub async fn revoke(invocation: &Invocation) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let made = hub
        .run::<RevokeModelKey>(revoke_model_key::Variables)
        .await?
        .revoke_model_key;
    let changed = Changed {
        version: made.version,
        created_at: made.created_at,
        previous_ends_at: made.previous_ends_at,
    };
    invocation
        .output
        .note("The old model key stops working at once: a caller that still sends it is refused.");
    print(
        invocation,
        &changed,
        "Run `anima model key show` for the new key.",
    )
}

fn print(invocation: &Invocation, changed: &Changed, next: &str) -> Result<(), Failure> {
    invocation.output.data(changed, |changed| {
        let mut table = Table::record();
        table.pair("Version", changed.version.to_string());
        table.pair("Made", changed.created_at.as_str());
        table.pair(
            "Previous key works until",
            changed.previous_ends_at.as_deref().unwrap_or("-"),
        );
        table
    })?;
    invocation.output.note(next);
    Ok(())
}
