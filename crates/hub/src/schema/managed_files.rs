//! Supply the command queue with purpose-bound encryption without exposing the vault.
use crate::{
    fleet::{
        agent_threads::managed::PartCipher,
        credentials::{Sealed, Secret, Vault},
    },
    ids::DeviceId,
};
use uuid::Uuid;

fn context(device: DeviceId, request: Uuid) -> String {
    format!("anima/managed-file/v1/{device}/{request}")
}

impl PartCipher for Vault {
    fn seal_native(&self, context: &str, bytes: Vec<u8>) -> Option<Vec<u8>> {
        Some(
            self.seal(&Secret::new(bytes), context.as_bytes())
                .ok()?
                .to_bytes(),
        )
    }
    fn read_native(
        &self,
        context: &str,
        bytes: &[u8],
    ) -> Option<agent_threads::control::attach::remote::Part> {
        let data = self
            .open(&Sealed::from_bytes(bytes).ok()?, context.as_bytes())
            .ok()?;
        serde_json::from_slice(data.expose()).ok()
    }
    fn seal_part(&self, device: DeviceId, request: Uuid, bytes: Vec<u8>) -> Option<Vec<u8>> {
        let data = Secret::new(bytes);
        Some(
            self.seal(&data, context(device, request).as_bytes())
                .ok()?
                .to_bytes(),
        )
    }
    fn read_part(
        &self,
        device: DeviceId,
        request: Uuid,
        bytes: &[u8],
    ) -> Option<agent_threads::managed::Command> {
        let sealed = Sealed::from_bytes(bytes).ok()?;
        let data = self
            .open(&sealed, context(device, request).as_bytes())
            .ok()?;
        serde_json::from_slice(data.expose()).ok()
    }
}

#[cfg(test)]
pub(crate) fn test_cipher() -> impl PartCipher {
    crate::fleet::credentials::test_vault()
}
