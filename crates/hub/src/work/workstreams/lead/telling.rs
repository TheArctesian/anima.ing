//! The person writes to the lead (WKS-048). The text has the authority of the person, so only the person
//! sends it: the caller checks that. No error, entry or log holds it (LOG-007).

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ids::WorkstreamId,
    work::workstreams::{
        Error, definition,
        model::{Course, Workstream},
        store,
    },
};

/// The most characters of a message to the lead, and the most messages that wait for its next run.
const MESSAGE_MAX: usize = 2000;
const MESSAGES_WAIT_MAX: i64 = 20;

/// Writes a message of the person to the lead, which its next run gets (WKS-048). `false` for a repeat of
/// `request`.
///
/// # Errors
/// `NotFound`; `Invalid` for a text that is empty, too long or holds a secret, for a workstream that is
/// finished or has no lead, and for more than 20 messages that wait.
pub async fn tell(
    conn: &mut PgConnection,
    (id, request): (WorkstreamId, Uuid),
    text: &str,
    now: DateTime<Utc>,
) -> Result<(Workstream, bool), Error> {
    let workstream = store::lock(conn, id).await?.ok_or(Error::NotFound)?;
    let refused = if text.trim().is_empty() {
        Some("Write one or more characters.")
    } else {
        definition::text_refusal(text, MESSAGE_MAX)
    };
    if let Some(refused) = refused {
        return Err(Error::invalid("text", refused));
    }
    if workstream.course == Course::Finished || workstream.definition.lead.is_none() {
        let words = "The workstream has no lead that can read it.";
        return Err(Error::invalid("workstream", words));
    }
    let added = store::add_message(&mut *conn, (request, id), text, now).await?;
    if added && store::waiting_messages(&mut *conn, id).await? > MESSAGES_WAIT_MAX {
        return Err(Error::invalid("text", "20 messages wait for the lead."));
    }
    Ok((workstream, added))
}
