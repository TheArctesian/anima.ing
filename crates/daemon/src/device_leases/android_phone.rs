//! Explicit local selection of a USB debugging-authorized, unlocked Android test phone.

mod adb;
mod identity;

use std::path::Path;

use daemon_core::{
    phone_selection::{HubReply, Offered, Rechecked},
    wire::DevicePlatform,
};
use uuid::Uuid;
use zeroize::Zeroizing;

use adb::{Adb, Transport};

#[derive(Debug, thiserror::Error)]
pub(crate) enum PhoneError {
    #[error("Enter the exact Android USB hardware serial.")]
    Serial,
    #[error("The selected Android phone's private local ADB probe could not complete.")]
    Sdk,
    #[error(
        "The selected Android phone could not be verified as USB-connected, trusted and unlocked."
    )]
    Ineligible,
    #[error("The Android phone identity could not be kept privately on this node.")]
    Identity,
    #[error("The phone selection exchange with the hub could not be verified.")]
    Exchange,
}

pub(crate) struct AndroidSelection {
    adb: Adb,
    serial: Zeroizing<String>,
    transport: Transport,
    offer: Offered,
}

impl AndroidSelection {
    pub(crate) async fn prepare(
        serial: Zeroizing<String>,
        state: &Path,
        node: Uuid,
    ) -> Result<Self, PhoneError> {
        if !hardware_serial(&serial) {
            return Err(PhoneError::Serial);
        }
        let adb = Adb::at(state)?;
        let transport = adb.inspect(&serial, None).await?;
        let offer = Offered {
            selection: new_phone_uuid()?,
            phone: identity::stable_id(state, node, &serial)?,
            platform: DevicePlatform::Android,
        };
        Ok(Self {
            adb,
            serial,
            transport,
            offer,
        })
    }

    pub(crate) const fn offer(&self) -> Offered {
        self.offer
    }

    pub(crate) async fn recheck(self, reply: HubReply) -> Result<Rechecked, PhoneError> {
        let HubReply::Check { selection, nonce } = reply else {
            return Err(PhoneError::Exchange);
        };
        if selection != self.offer.selection || nonce.is_nil() {
            return Err(PhoneError::Exchange);
        }
        let probe = self.adb.inspect(&self.serial, Some(&self.transport));
        let eligible = tokio::time::timeout(std::time::Duration::from_millis(1400), probe)
            .await
            .is_ok_and(|checked| checked.is_ok());
        Ok(Rechecked { nonce, eligible })
    }
}

fn new_phone_uuid() -> Result<Uuid, PhoneError> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| PhoneError::Identity)?;
    Ok(uuid::Builder::from_random_bytes(bytes).into_uuid())
}

fn hardware_serial(serial: &str) -> bool {
    !serial.is_empty()
        && serial.len() <= 96
        && serial.as_bytes()[0].is_ascii_alphanumeric()
        && !serial.starts_with("emulator-")
        && !serial.eq_ignore_ascii_case("unknown")
        && serial
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_'))
}

#[cfg(test)]
mod tests;
