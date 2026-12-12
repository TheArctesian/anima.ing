//! An H77 continuation carries a bounded position and authorizes no row.

use async_graphql::Result;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    api_errors::{FieldError as InvalidField, internal, invalid},
    fleet::credentials::{Sealed, Secret, Vault},
    ids::JobId,
};

const CURSOR_LIFETIME: TimeDelta = TimeDelta::minutes(10);
const MAX_CURSOR_BYTES: usize = 512;

#[derive(Clone, Copy, Deserialize, Serialize)]
pub(super) struct Position {
    pub(super) queued_at: DateTime<Utc>,
    pub(super) job: JobId,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Cursor {
    pub(super) first_read: DateTime<Utc>,
    pub(super) after: Position,
}

pub(super) fn encode(vault: &Vault, context: &[u8], cursor: &Cursor) -> Result<String> {
    let bytes = serde_json::to_vec(cursor).map_err(internal)?;
    let sealed = vault.seal(&Secret::new(bytes), context).map_err(internal)?;
    Ok(URL_SAFE_NO_PAD.encode(sealed.to_bytes()))
}

pub(super) fn decode(
    vault: &Vault,
    context: &[u8],
    text: &str,
    now: DateTime<Utc>,
) -> Result<Cursor> {
    open(vault, context, text)
        .filter(|cursor| {
            cursor.first_read <= now
                && now - cursor.first_read < CURSOR_LIFETIME
                && cursor.after.queued_at <= cursor.first_read
        })
        .ok_or_else(|| invalid(&[InvalidField::new("after", "Restart this recovery list.")]))
}

fn open(vault: &Vault, context: &[u8], text: &str) -> Option<Cursor> {
    if text.len() > MAX_CURSOR_BYTES {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(text).ok()?;
    let value = vault
        .open(&Sealed::from_bytes(&bytes).ok()?, context)
        .ok()?;
    serde_json::from_slice(value.expose()).ok()
}
