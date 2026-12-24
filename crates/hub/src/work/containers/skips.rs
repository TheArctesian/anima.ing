//! The skip of one update (HOST-056, R-658): a record of the hub that holds back one newer
//! digest of the tag of an image, or one pinned version of a catalogue entry, until a different
//! one is found. Nothing changes on the device.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use super::{
    Error, ImageUpdate, UpdateState, known, store,
    updates::{
        egress::is_digest,
        registry::{Named, named},
    },
};
use crate::{fleet::devices::Device, ids::DeviceId};

/// What a skip names (K1 `UpdateSkipKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "UpdateSkipKind")]
pub enum SkipKind {
    /// The newer digest that the registry gives for the tag of an image (HOST-021).
    ImageDigest,
    /// The newer pinned version of a catalogue entry.
    EntryVersion,
}

impl SkipKind {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::ImageDigest => "image_digest",
            Self::EntryVersion => "entry_version",
        }
    }

    pub(super) fn stored(text: &str) -> Option<Self> {
        [Self::ImageDigest, Self::EntryVersion]
            .into_iter()
            .find(|kind| kind.as_str() == text)
    }
}

/// What one skip is of: a device, a kind and a subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub device: DeviceId,
    pub kind: SkipKind,
    /// An image in the form of [`image_subject`], or the identifier of a catalogue entry.
    pub subject: String,
}

/// One skipped update (K1 `UpdateSkip`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skip {
    pub device: DeviceId,
    pub kind: SkipKind,
    pub subject: String,
    /// The skipped digest, or the skipped version.
    pub skipped: String,
    /// The revision of the recipe of the entry at the skip; `Some` exactly for `EntryVersion`.
    pub revision: Option<String>,
    pub skipped_at: DateTime<Utc>,
}

/// Why the hub does not record a skip (K7 `VALIDATION`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the image is not one of a registry that the hub reads")]
    Image,
    #[error("the digest is not sha256: and 64 hexadecimal digits")]
    Digest,
    #[error("the catalogue has no such entry")]
    Entry,
    #[error("the catalogue does not pin this version now")]
    Version,
}

/// An image as the hub reads it at its registry, `registry/repository:tag`, so that `nginx`
/// and `docker.io/library/nginx:latest` are one subject; `None` for an image whose newer
/// digest the hub cannot read (HOST-021).
#[must_use]
pub fn image_subject(image: &str) -> Option<String> {
    match named(image) {
        Named::Tag(reference) => Some(reference.shown()),
        Named::Pinned | Named::OtherRegistry | Named::NoName => None,
    }
}

impl Target {
    /// The same target with its subject in the one form of the hub.
    ///
    /// # Errors
    /// [`Refusal::Image`] for an image whose newer digest the hub cannot read.
    pub fn normal(self) -> Result<Self, Refusal> {
        match self.kind {
            SkipKind::ImageDigest => Ok(Self {
                subject: image_subject(&self.subject).ok_or(Refusal::Image)?,
                ..self
            }),
            SkipKind::EntryVersion => Ok(self),
        }
    }

    /// The skip of `skipped` at `now`. `pinned` is the version and the revision of the recipe
    /// that the catalogue pins now for the entry of an `EntryVersion` target.
    ///
    /// # Errors
    /// The [`Refusal`] of a subject or a value that is not one.
    pub fn skip(
        self,
        skipped: String,
        pinned: Option<(&str, &str)>,
        now: DateTime<Utc>,
    ) -> Result<Skip, Refusal> {
        let Self {
            device,
            kind,
            subject,
        } = self.normal()?;
        let revision = match kind {
            SkipKind::ImageDigest if is_digest(&skipped) => None,
            SkipKind::ImageDigest => return Err(Refusal::Digest),
            SkipKind::EntryVersion => match pinned {
                Some((version, revision)) if version == skipped => Some(revision.to_owned()),
                Some(_) => return Err(Refusal::Version),
                None => return Err(Refusal::Entry),
            },
        };
        Ok(Skip {
            device,
            kind,
            subject,
            skipped,
            revision,
            skipped_at: now,
        })
    }
}

/// Marks each newer image whose digest the operator skipped for its tag (HOST-056), and gives
/// the skips that ended: the registry gives a digest other than the skipped one. A tag that the
/// registry did not answer for keeps its skip.
pub(super) fn applied(updates: &mut [ImageUpdate], skips: &[Skip]) -> Vec<Skip> {
    let subjects: Vec<Option<String>> = updates
        .iter()
        .map(|update| image_subject(&update.image))
        .collect();
    let mut ended = Vec::new();
    for skip in skips
        .iter()
        .filter(|skip| skip.kind == SkipKind::ImageDigest)
    {
        let ours = |subject: &Option<String>| subject.as_deref() == Some(skip.subject.as_str());
        let remote = updates
            .iter()
            .zip(&subjects)
            .filter(|(_, subject)| ours(subject))
            .find_map(|(update, _)| update.registry_digest.as_deref());
        match remote {
            None => {}
            Some(remote) if remote != skip.skipped => ended.push(skip.clone()),
            Some(_) => {
                for (update, subject) in updates.iter_mut().zip(&subjects) {
                    if ours(subject) && update.state == UpdateState::NewerImage {
                        update.state = UpdateState::Skipped;
                    }
                }
            }
        }
    }
    ended
}

/// The image updates of a device with the skips of the operator applied; it removes each skip
/// that ended.
pub(super) async fn marked(
    db: &PgPool,
    device: DeviceId,
    mut updates: Vec<ImageUpdate>,
) -> Result<Vec<ImageUpdate>, Error> {
    let skips = store::skips(db, device).await.map_err(Error::Store)?;
    let ended = applied(&mut updates, &skips);
    store::forget(db, &ended).await.map_err(Error::Store)?;
    Ok(updates)
}

/// The skips of a device. It removes each skip of an entry whose recipe changed or that left
/// the catalogue: `revision_of` gives the revision of the recipe that the catalogue pins now.
///
/// # Errors
/// `NotFound` for an unknown device; `Store` for a failed read.
pub async fn of_device(
    db: &PgPool,
    device: DeviceId,
    revision_of: impl Fn(&str) -> Option<String>,
) -> Result<Vec<Skip>, Error> {
    known(db, device).await?;
    let (ended, kept): (Vec<Skip>, Vec<Skip>) = store::skips(db, device)
        .await
        .map_err(Error::Store)?
        .into_iter()
        .partition(|skip| {
            skip.kind == SkipKind::EntryVersion && skip.revision != revision_of(&skip.subject)
        });
    store::forget(db, &ended).await.map_err(Error::Store)?;
    Ok(kept)
}

/// The device of a skip, for its audit entry.
///
/// # Errors
/// `NotFound` for an unknown device.
pub async fn device_of(db: &PgPool, device: DeviceId) -> Result<Device, Error> {
    known(db, device).await
}

/// Writes the skip in place of an earlier skip of its target.
///
/// # Errors
/// `Store` for a failed write; the caller rolls back.
pub async fn put(conn: &mut PgConnection, skip: &Skip) -> Result<(), Error> {
    store::put(conn, skip).await.map_err(Error::Store)
}

/// Removes the skip of the target, so that its update is listed again, and gives it.
///
/// # Errors
/// `Store` for a failed write; the caller rolls back.
pub async fn remove(conn: &mut PgConnection, target: &Target) -> Result<Option<Skip>, Error> {
    store::remove(conn, target).await.map_err(Error::Store)
}
