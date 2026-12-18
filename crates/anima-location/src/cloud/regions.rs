//! Approximate regional centres. A zone suffix is valid only for its own provider.
use super::Provider;

type Point = (f64, f64);
type Registry = &'static [(&'static str, Point)];

const HETZNER: Registry = &[
    ("hil", (45.52, -122.99)),
    ("ash", (39.04, -77.49)),
    ("fsn1", (50.48, 11.94)),
    ("nbg1", (49.45, 11.08)),
    ("hel1", (60.17, 24.94)),
    ("sin", (1.35, 103.82)),
];
const AWS: Registry = &[
    ("us-east-1", (39.04, -77.49)),
    ("us-east-2", (40., -83.)),
    ("us-west-1", (37.77, -122.42)),
    ("us-west-2", (45.84, -119.7)),
    ("ca-central-1", (45.5, -73.6)),
    ("ca-west-1", (51.05, -114.07)),
    ("eu-west-1", (53.35, -6.26)),
    ("eu-west-2", (51.5, -0.12)),
    ("eu-west-3", (48.86, 2.35)),
    ("eu-central-1", (50.11, 8.68)),
    ("eu-central-2", (47.38, 8.54)),
    ("eu-north-1", (59.33, 18.07)),
    ("eu-south-1", (45.46, 9.19)),
    ("eu-south-2", (41.65, -0.89)),
    ("ap-southeast-1", (1.35, 103.82)),
    ("ap-southeast-2", (-33.87, 151.21)),
    ("ap-southeast-3", (-6.21, 106.85)),
    ("ap-southeast-4", (-37.81, 144.96)),
    ("ap-east-1", (22.32, 114.17)),
    ("ap-northeast-1", (35.68, 139.69)),
    ("ap-northeast-2", (37.57, 126.98)),
    ("ap-northeast-3", (34.69, 135.5)),
    ("ap-south-1", (19.08, 72.88)),
    ("ap-south-2", (17.39, 78.49)),
    ("sa-east-1", (-23.55, -46.63)),
    ("af-south-1", (-33.93, 18.42)),
];
const GOOGLE: Registry = &[
    ("us-east4", (39.04, -77.49)),
    ("us-east1", (33.2, -80.01)),
    ("us-east5", (40., -83.)),
    ("us-central1", (41.26, -95.86)),
    ("us-west1", (45.6, -121.2)),
    ("us-west2", (34.05, -118.24)),
    ("us-west3", (40.76, -111.89)),
    ("us-west4", (36.17, -115.14)),
    ("northamerica-northeast1", (45.5, -73.6)),
    ("northamerica-northeast2", (43.65, -79.38)),
    ("europe-west1", (50.45, 3.82)),
    ("europe-west2", (51.5, -0.12)),
    ("europe-west3", (50.11, 8.68)),
    ("europe-west4", (53.44, 6.83)),
    ("europe-west9", (48.86, 2.35)),
    ("europe-north1", (60.57, 27.2)),
    ("asia-southeast1", (1.35, 103.82)),
    ("asia-east2", (22.32, 114.17)),
    ("asia-northeast1", (35.68, 139.69)),
    ("asia-northeast3", (37.57, 126.98)),
    ("asia-south1", (19.08, 72.88)),
    ("australia-southeast1", (-33.87, 151.21)),
    ("southamerica-east1", (-23.55, -46.63)),
];
const AZURE: Registry = &[
    ("eastus", (37.37, -78.39)),
    ("eastus2", (36.67, -78.39)),
    ("westus", (37.77, -122.42)),
    ("westus2", (47.23, -119.85)),
    ("westus3", (33.45, -112.07)),
    ("centralus", (41.59, -93.62)),
    ("southcentralus", (29.42, -98.49)),
    ("northcentralus", (41.88, -87.63)),
    ("northeurope", (53.35, -6.26)),
    ("uksouth", (51.5, -0.12)),
    ("francecentral", (48.86, 2.35)),
    ("germanywestcentral", (50.11, 8.68)),
    ("westeurope", (52.37, 4.9)),
    ("southeastasia", (1.35, 103.82)),
    ("australiaeast", (-33.87, 151.21)),
    ("eastasia", (22.32, 114.17)),
    ("japaneast", (35.68, 139.69)),
];
const DIGITAL_OCEAN: Registry = &[
    ("nyc1", (40.7, -74.)),
    ("nyc2", (40.7, -74.)),
    ("nyc3", (40.7, -74.)),
    ("sfo1", (37.77, -122.42)),
    ("sfo2", (37.77, -122.42)),
    ("sfo3", (37.77, -122.42)),
    ("ams2", (52.37, 4.9)),
    ("ams3", (52.37, 4.9)),
    ("fra1", (50.11, 8.68)),
    ("lon1", (51.5, -0.12)),
    ("sgp1", (1.35, 103.82)),
    ("syd1", (-33.87, 151.21)),
    ("tor1", (43.65, -79.38)),
    ("blr1", (12.97, 77.59)),
    ("atl1", (33.75, -84.39)),
];
const VULTR: Registry = &[
    ("ewr", (40.74, -74.17)),
    ("lax", (34.05, -118.24)),
    ("sea", (47.61, -122.33)),
    ("ord", (41.88, -87.63)),
    ("dfw", (32.9, -97.04)),
    ("lhr", (51.5, -0.12)),
    ("fra", (50.11, 8.68)),
    ("ams", (52.37, 4.9)),
    ("sgp", (1.35, 103.82)),
];

impl Provider {
    pub(super) fn region(self, name: &str) -> Option<Point> {
        let key = name.trim().to_ascii_lowercase();
        let registry = match self {
            Self::Hetzner => HETZNER,
            Self::Aws => AWS,
            Self::Google => GOOGLE,
            Self::Azure => AZURE,
            Self::DigitalOcean => DIGITAL_OCEAN,
            Self::Vultr => VULTR,
        };
        registry.iter().find_map(|(region, point)| {
            let suffix = key.strip_prefix(region)?;
            let valid = suffix.is_empty()
                || match self {
                    Self::Hetzner => matches!(
                        key.as_str(),
                        "hil-dc1" | "ash-dc1" | "hel1-dc2" | "fsn1-dc14" | "nbg1-dc3" | "sin-dc1"
                    ),
                    Self::Aws => zone(suffix),
                    Self::Google => suffix.strip_prefix('-').is_some_and(zone),
                    Self::Azure => matches!(suffix, "-1" | "-2" | "-3"),
                    Self::DigitalOcean | Self::Vultr => false,
                };
            valid.then_some(*point)
        })
    }
}

fn zone(suffix: &str) -> bool {
    matches!(suffix.as_bytes(), [b'a'..=b'f'])
}
