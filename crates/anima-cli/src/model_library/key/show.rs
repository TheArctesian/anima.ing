use serde_json::json;

use super::documents::{ModelKeyState, RevealModelKey, model_key_state, reveal_model_key};
use crate::failure::Failure;
use crate::invocation::Invocation;

/// The value alone on standard output, so that it can be piped; the version, the time it was
/// made and the end of the old key on standard error. With `--json`, all of them in one object.
///
/// # Errors
/// [`Failure`] for a refusal or a missing token.
pub async fn run(invocation: &Invocation) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let revealed = hub
        .run::<RevealModelKey>(reveal_model_key::Variables)
        .await?
        .reveal_model_key;
    let state = hub
        .run::<ModelKeyState>(model_key_state::Variables)
        .await?
        .model_key
        .filter(|state| state.version == revealed.version);
    let (created, previous) = state.map_or((None, None), |state| {
        (Some(state.created_at), state.previous_ends_at)
    });
    if invocation.output.json() {
        let all = json!({
            "version": revealed.version,
            "value": revealed.value,
            "createdAt": created,
            "previousEndsAt": previous,
        });
        return invocation.output.raw(&all);
    }
    invocation.output.note(&notes(
        revealed.version,
        created.as_deref(),
        previous.as_deref(),
    ));
    invocation.output.line(&revealed.value)
}

fn notes(version: i64, created: Option<&str>, previous: Option<&str>) -> String {
    let made = created.map_or_else(String::new, |created| format!(", made {created}"));
    let overlap = previous.map_or_else(String::new, |previous| {
        format!(" The previous key works until {previous}.")
    });
    format!("Model key, version {version}{made}.{overlap}")
}
