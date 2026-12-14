//! The same fixed release for the local check and automatic loads. The fetch child
//! receives no model information and cannot choose a different source or digest.
use super::{
    Error, Result,
    worker::{SHA, SIZE},
};
use crate::model::{fetch, folders, install};
use daemon_core::model_work::{
    cause::Cause,
    releases::fetch::{FetchOrder, download_deadline},
};
use std::path::{Path, PathBuf};

const ADDRESS: &str = "https://github.com/magnitudedev/magnitude/releases/download/%40magnitudedev/cli%400.3.29/magnitude-icn-base-linux-x64-gnu.tar.gz";
const HOSTS: &[&str] = &[
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

pub(super) async fn archive(cache: &Path, launcher: &Path) -> Result<PathBuf> {
    let path = cache.join(SHA);
    if !path.try_exists()? {
        let order = FetchOrder {
            runtime: "magnitude".into(),
            address: ADDRESS.into(),
            sha256: SHA.into(),
            size_bytes: SIZE,
            archive_folder: cache.to_str().ok_or(Error::Usage)?.to_owned(),
            unpack_folder: String::new(),
            reserve: install::DEFAULT_RESERVE,
            parent: std::process::id(),
        };
        fetch::spawn::fetch_in_child(launcher, &order, download_deadline(SIZE))
            .await
            .map_err(|_| Error::Release)?;
    }
    if !path.symlink_metadata()?.is_file() {
        return Err(Error::Release);
    }
    Ok(path)
}

pub(in crate::model) fn download(order: &FetchOrder) -> std::result::Result<(), Cause> {
    if order.address != ADDRESS || order.size_bytes != SIZE || order.sha256 != SHA {
        return Err(Cause::RuntimeNotConfigured);
    }
    let dir = Path::new(&order.archive_folder);
    if folders::free_bytes(dir).map_err(|_| Cause::LimitDisk)? < SIZE + install::DEFAULT_RESERVE {
        return Err(Cause::LimitDisk);
    }
    let mut archive = tempfile::NamedTempFile::new_in(dir).map_err(|_| Cause::LimitDisk)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Cause::FetchFailed)?;
    let download = fetch::download(ADDRESS, HOSTS, SIZE, archive.as_file_mut());
    if fetch::child::within(&runtime, download_deadline(SIZE), download)
        .ok_or(Cause::SourceFailed)??
        != SHA
    {
        return Err(Cause::Checksum);
    }
    archive
        .persist_noclobber(dir.join(SHA))
        .map_err(|_| Cause::LimitDisk)?;
    Ok(())
}
