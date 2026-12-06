//! Disposable Android emulator offers in an authenticated K10 device claim.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::inventory::mobile::{offered_identifier, offered_package};

pub const MAX_ANDROID_EMULATOR_OFFERS: usize = 16;
const REPORT_LIMIT: usize = 4096;

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AndroidEmulatorOffer {
    pub image: String,
    pub device_type: String,
}

impl AndroidEmulatorOffer {
    #[must_use]
    pub fn valid(&self) -> bool {
        let mut image = self.image.split(';');
        image.next() == Some("system-images")
            && image.clone().count() == 3
            && image.all(profile_identifier)
            && offered_package(&self.image)
            && profile_identifier(&self.device_type)
    }
}

fn profile_identifier(value: &str) -> bool {
    value.len() <= 96
        && offered_identifier(value)
        && value
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "Vec<AndroidEmulatorOffer>")]
pub struct AndroidEmulatorOffers(Vec<AndroidEmulatorOffer>);

impl AndroidEmulatorOffers {
    #[must_use]
    pub fn as_slice(&self) -> &[AndroidEmulatorOffer] {
        &self.0
    }
}

#[derive(Debug, thiserror::Error)]
#[error("invalid Android emulator offers")]
pub struct InvalidAndroidEmulatorOffers;

impl TryFrom<Vec<AndroidEmulatorOffer>> for AndroidEmulatorOffers {
    type Error = InvalidAndroidEmulatorOffers;

    fn try_from(offers: Vec<AndroidEmulatorOffer>) -> Result<Self, Self::Error> {
        if offers.len() > MAX_ANDROID_EMULATOR_OFFERS
            || offers.iter().any(|offer| !offer.valid())
            || offers
                .iter()
                .map(|offer| 32 + offer.image.len() + offer.device_type.len())
                .sum::<usize>()
                > REPORT_LIMIT
            || offers.iter().collect::<BTreeSet<_>>().len() != offers.len()
        {
            return Err(InvalidAndroidEmulatorOffers);
        }
        Ok(Self(offers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn optional_android_catalogue_is_a_bounded_array_of_exact_pairs() {
        let pair = json!({
            "image": "system-images;android-36;google_apis;x86_64",
            "deviceType": "pixel_6"
        });
        let valid = json!([pair.clone()]);
        let typed = serde_json::from_value::<AndroidEmulatorOffers>(valid.clone()).unwrap();
        assert_eq!(serde_json::to_value(typed).unwrap(), valid);
        let mut other = pair.clone();
        other["deviceType"] = Value::String("../pixel_6".to_owned());
        for malformed in [
            json!([pair.clone(), pair]),
            json!([other]),
            json!([{"image": "platforms;android-36", "deviceType": "pixel"}]),
            json!([{"image": "system-images;..;google_apis;x86_64", "deviceType": "pixel"}]),
        ] {
            assert!(serde_json::from_value::<AndroidEmulatorOffers>(malformed).is_err());
        }
    }
}
