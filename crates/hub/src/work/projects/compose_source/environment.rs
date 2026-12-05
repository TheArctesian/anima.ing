//! The operator's environment file of a followed source, sealed by the vault and bound to its
//! application and machine, so a later apply of a newer commit can send it again. It comes only
//! from the operator: the hub never reads an environment file from the repository.

use uuid::Uuid;

use crate::{
    fleet::credentials::{Sealed, Secret, Vault},
    ids::DeviceId,
};

/// Fixed words: never the file or a part of it (LOG-007).
#[derive(Debug, thiserror::Error)]
#[error("the environment file of the application could not be sealed or opened")]
pub(super) struct Sealing;

fn context(application: Uuid, device: DeviceId) -> Vec<u8> {
    format!("projects.application_sources:{application}:{device}:environment_file").into_bytes()
}

pub(super) fn seal(
    vault: &Vault,
    (application, device): (Uuid, DeviceId),
    file: &Secret,
) -> Result<Vec<u8>, Sealing> {
    vault
        .seal(file, &context(application, device))
        .map(|sealed| sealed.to_bytes())
        .map_err(|_| Sealing)
}

pub(super) fn open(
    vault: &Vault,
    (application, device): (Uuid, DeviceId),
    sealed: &[u8],
) -> Result<Secret, Sealing> {
    let sealed = Sealed::from_bytes(sealed).map_err(|_| Sealing)?;
    vault
        .open(&sealed, &context(application, device))
        .map_err(|_| Sealing)
}
