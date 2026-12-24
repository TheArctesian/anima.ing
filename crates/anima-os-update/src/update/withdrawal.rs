//! A staged release that its feed withdrew is removed and never activated (AOS-027).
#[cfg(test)]
mod tests;

use crate::{Error, Result, boot, feed::Listing, state};
use serde_json::{Value, json};

/// The version of the staged release when the feed withdrew it.
pub fn withdrawn<'a>(listing: &Listing, staged: &'a Value) -> Option<&'a str> {
    staged["version"]
        .as_str()
        .filter(|version| staged["phase"] == "staged" && listing.withdrawn(version))
}

/// Remove the staged boot entry and keep the reason in the status. The caller holds the updater
/// lock and the right to change the boot configuration. `highest` stays: the device never takes
/// a release older than the withdrawn one, and a newer release always follows a withdrawal.
pub async fn withdraw(staged: Value) -> Result<Value> {
    boot::unstage().await?;
    let kept = withdrawn_state(staged);
    state::save(&kept)?;
    Ok(kept)
}

/// The state that a withdrawal keeps: the staged release, marked as withdrawn.
fn withdrawn_state(mut staged: Value) -> Value {
    staged["phase"] = json!("withdrawn");
    staged
}

/// Read the feed again before an activation. A withdrawn staged release is removed and refused.
/// A feed that cannot be read does not stop a person's activation; the unattended attempt has
/// read the feed already and defers when it cannot (OS5-A2).
pub async fn require_offered(staged: &Value) -> Result<()> {
    let listing = match crate::feed::listing().await {
        Ok(listing) => listing,
        Err(error) => {
            eprintln!(
                "anima-os-update: the update feed was not read again before the restart: {error}"
            );
            return Ok(());
        }
    };
    if withdrawn(&listing, staged).is_some() {
        withdraw(staged.clone()).await?;
        return Err(Error::Refused(
            "The staged release was withdrawn. It was removed; a newer release will follow.",
        ));
    }
    Ok(())
}
