//! H82 continuation is encrypted and authenticated for an exact live grant and generation.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    fleet::credentials::{Sealed, Secret, Vault},
    ids::JobId,
};

use crate::work::jobs::store::history::summary::{Grant, Subject};

const MAXIMUM: usize = 512;

pub(super) struct Bound<'a> {
    /// The same context binds both the cursor and the opaque summary identifier.
    context: Vec<u8>,
    vault: &'a Vault,
}

#[derive(Clone, Copy)]
pub(super) struct Cursor {
    pub high_water: i64,
    pub at: DateTime<Utc>,
    pub job: JobId,
    pub expires: DateTime<Utc>,
}

impl<'a> Bound<'a> {
    pub(super) fn new(vault: &'a Vault, origin: &str, subject: Subject, grant: &Grant) -> Self {
        let mut context = b"anima/application-history/scope/v1".to_vec();
        context.extend_from_slice(origin.as_bytes());
        for id in [
            Uuid::from(subject.owner),
            Uuid::from(subject.token),
            subject.application,
            Uuid::from(subject.device),
            grant.id,
            grant.generation,
        ] {
            context.extend_from_slice(id.as_bytes());
        }
        Self { context, vault }
    }

    pub(super) fn id(&self, job: JobId) -> String {
        let mut input = self.context.clone();
        input.extend_from_slice(Uuid::from(job).as_bytes());
        let digest = self.vault.application_history_summary_id(&input);
        format!("ah82_{}", URL_SAFE_NO_PAD.encode(digest.as_ref()))
    }

    pub(super) fn encode(
        &self,
        cursor: Cursor,
    ) -> Result<String, crate::fleet::credentials::Error> {
        let mut bytes = Vec::with_capacity(40);
        bytes.extend_from_slice(&cursor.high_water.to_be_bytes());
        bytes.extend_from_slice(&cursor.at.timestamp_micros().to_be_bytes());
        bytes.extend_from_slice(Uuid::from(cursor.job).as_bytes());
        bytes.extend_from_slice(&cursor.expires.timestamp_micros().to_be_bytes());
        self.vault
            .application_history_cursors()
            .seal(&Secret::new(bytes), &self.context)
            .map(|sealed| URL_SAFE_NO_PAD.encode(sealed.to_bytes()))
    }

    pub(super) fn decode(&self, value: &str, now: DateTime<Utc>, grant: &Grant) -> Option<Cursor> {
        if value.len() > MAXIMUM {
            return None;
        }
        let encoded = URL_SAFE_NO_PAD.decode(value).ok()?;
        let sealed = Sealed::from_bytes(&encoded).ok()?;
        let plaintext = self
            .vault
            .application_history_cursors()
            .open(&sealed, &self.context)
            .ok()?;
        let bytes: &[u8; 40] = plaintext.expose().try_into().ok()?;
        let high_water = i64::from_be_bytes(bytes[..8].try_into().ok()?);
        let at =
            DateTime::from_timestamp_micros(i64::from_be_bytes(bytes[8..16].try_into().ok()?))?;
        let job = JobId::from(Uuid::from_bytes(bytes[16..32].try_into().ok()?));
        let expires =
            DateTime::from_timestamp_micros(i64::from_be_bytes(bytes[32..].try_into().ok()?))?;
        (high_water >= 0
            && high_water <= grant.history_ordinal
            && expires > now
            && expires <= grant.expires_at)
            .then_some(Cursor {
                high_water,
                at,
                job,
                expires,
            })
    }
}
