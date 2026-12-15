//! Retain the verified file and reader slot across the second access check.
use super::{DeviceId, Error, File, JobId, Path, ReadLease, Receipt, Store, disk};
use serde::Serialize;
use std::{fs::Metadata, os::unix::fs::MetadataExt, path::PathBuf};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Summary {
    status: &'static str,
    source: &'static str,
    selected_digest: String,
    archive_bytes: String,
    target: String,
}

#[derive(PartialEq, Eq)]
struct Stamp {
    device: u64,
    inode: u64,
    length: u64,
    changed: (i64, i64),
    modified: (i64, i64),
}

impl From<Metadata> for Stamp {
    fn from(value: Metadata) -> Self {
        Self {
            device: value.dev(),
            inode: value.ino(),
            length: value.len(),
            changed: (value.ctime(), value.ctime_nsec()),
            modified: (value.mtime(), value.mtime_nsec()),
        }
    }
}

struct Verified {
    path: PathBuf,
    archive: File,
    file: Stamp,
    record: Stamp,
}

pub(crate) struct Observation {
    verified: Verified,
    receipt: Receipt,
    architecture: &'static str,
    _lease: ReadLease,
}

impl Verified {
    fn read(path: &Path, receipt: &Receipt, architecture: &str) -> Result<Self, Error> {
        let directory = path.parent().ok_or(Error::Invalid)?;
        let record = directory.join("receipt.json").symlink_metadata()?.into();
        if disk::receipt(directory)? != *receipt {
            return Err(Error::Conflict);
        }
        let offer = &receipt.artifact;
        let mut archive = disk::archive(path, offer.bytes)?;
        let file = archive.metadata()?.into();
        let claim = oci_artifact::Claim {
            bytes: offer.bytes,
            archive_digest: &offer.archive_digest,
            manifest_digest: &offer.manifest_digest,
        };
        let image = oci_artifact::verify(&mut archive, claim)
            .map_err(|error| match error {
                oci_artifact::Error::Io(io) => Error::from(io),
                _ => Error::Image,
            })?
            .image;
        let [target] = image.platforms.as_slice() else {
            return Err(Error::Image);
        };
        if image.media_type != "application/vnd.oci.image.manifest.v1+json"
            || image.digest != offer.manifest_digest
            || target.os != "linux"
            || target.architecture != architecture
            || target.variant.is_some()
        {
            return Err(Error::Image);
        }
        Ok(Self {
            path: directory.to_owned(),
            archive,
            file,
            record,
        })
    }

    fn matches(&self, receipt: &Receipt) -> Result<bool, Error> {
        Ok(disk::receipt(&self.path)? == *receipt
            && self.record == self.path.join("receipt.json").symlink_metadata()?.into()
            && self.file == self.path.join("archive.oci").symlink_metadata()?.into()
            && self.file == self.archive.metadata()?.into())
    }
}

impl Observation {
    pub(crate) async fn finish(self) -> Result<(Self, Summary), Error> {
        tokio::task::spawn_blocking(move || {
            // Move the complete observation into the blocking work, retaining the reader
            // permit on timeout until the underlying file checks have finished.
            let output = self.project()?;
            Ok((self, output))
        })
        .await
        .map_err(|_| Error::Busy)?
    }

    fn project(&self) -> Result<Summary, Error> {
        if !self.verified.matches(&self.receipt)? {
            return Err(Error::Conflict);
        }
        Ok(Summary {
            status: "retained-bytes-verified",
            source: "unproven",
            selected_digest: self.receipt.artifact.manifest_digest.clone(),
            archive_bytes: self.receipt.artifact.bytes.to_string(),
            target: format!("linux/{}", self.architecture),
        })
    }
}

impl Store {
    pub(crate) async fn observation(
        &self,
        id: (DeviceId, JobId, u32),
        architecture: &'static str,
    ) -> Result<Observation, Error> {
        let (receipt, verified, lease) = self
            .retained(id, move |path, receipt| {
                Verified::read(path, receipt, architecture)
            })
            .await?;
        Ok(Observation {
            verified,
            receipt,
            architecture,
            _lease: lease,
        })
    }
}
