//! Read-only enumeration of installed images and verified AVD hardware identifiers.

use std::collections::BTreeSet;

use daemon_core::wire::{AndroidEmulatorOffer, AndroidEmulatorOffers, MAX_ANDROID_EMULATOR_OFFERS};

use super::{EmulatorError, Probe, Scope, Sdk};

impl Sdk {
    pub(in super::super) async fn offers(
        &self,
        scope: &Scope,
    ) -> Result<AndroidEmulatorOffers, EmulatorError> {
        let root = self.root.clone();
        let Probe::Read(images) =
            tokio::task::spawn_blocking(move || crate::readers::mobile::sdk::read(&root))
                .await
                .map_err(|_| EmulatorError::Tool)?
        else {
            return Err(EmulatorError::Selection);
        };
        let profiles = self
            .run_avdmanager(scope, &["list", "device", "-c"])
            .await?;
        let abi = match std::env::consts::ARCH {
            "x86_64" => "x86_64",
            "aarch64" => "arm64-v8a",
            _ => return Err(EmulatorError::Selection),
        };
        pairs(
            images.entries.into_iter().map(|entry| entry.path),
            &profiles,
            abi,
        )
    }
}

fn pairs(
    images: impl Iterator<Item = String>,
    profiles: &str,
    abi: &str,
) -> Result<AndroidEmulatorOffers, EmulatorError> {
    let images: BTreeSet<_> = images
        .filter(|image| image.rsplit(';').next() == Some(abi))
        .collect();
    let mut profiles: Vec<_> = profiles
        .lines()
        .map(str::trim)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    // Keep common handset profiles accessible when the SDK lists more devices than the wire limit.
    profiles.sort_by_key(|profile| (!profile.starts_with("pixel_"), std::cmp::Reverse(*profile)));
    let pairs = profiles
        .into_iter()
        .flat_map(|device_type| {
            images.iter().map(move |image| AndroidEmulatorOffer {
                image: image.clone(),
                device_type: device_type.to_owned(),
            })
        })
        .filter(AndroidEmulatorOffer::valid)
        .take(MAX_ANDROID_EMULATOR_OFFERS)
        .collect::<Vec<_>>();
    AndroidEmulatorOffers::try_from(pairs).map_err(|_| EmulatorError::Selection)
}
