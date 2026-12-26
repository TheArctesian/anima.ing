//! The regions of Google Cloud with their places (December 2026).

use crate::Choice;

const fn region(value: &'static str, label: &'static str) -> Choice {
    Choice { value, label }
}

pub const REGIONS: &[Choice] = &[
    region("africa-south1", "Johannesburg (africa-south1)"),
    region("asia-east1", "Taiwan (asia-east1)"),
    region("asia-east2", "Hong Kong (asia-east2)"),
    region("asia-northeast1", "Tokyo (asia-northeast1)"),
    region("asia-northeast2", "Osaka (asia-northeast2)"),
    region("asia-northeast3", "Seoul (asia-northeast3)"),
    region("asia-south1", "Mumbai (asia-south1)"),
    region("asia-south2", "Delhi (asia-south2)"),
    region("asia-southeast1", "Singapore (asia-southeast1)"),
    region("asia-southeast2", "Jakarta (asia-southeast2)"),
    region("australia-southeast1", "Sydney (australia-southeast1)"),
    region("australia-southeast2", "Melbourne (australia-southeast2)"),
    region("europe-central2", "Warsaw (europe-central2)"),
    region("europe-north1", "Finland (europe-north1)"),
    region("europe-north2", "Stockholm (europe-north2)"),
    region("europe-southwest1", "Madrid (europe-southwest1)"),
    region("europe-west1", "Belgium (europe-west1)"),
    region("europe-west2", "London (europe-west2)"),
    region("europe-west3", "Frankfurt (europe-west3)"),
    region("europe-west4", "Netherlands (europe-west4)"),
    region("europe-west6", "Zurich (europe-west6)"),
    region("europe-west8", "Milan (europe-west8)"),
    region("europe-west9", "Paris (europe-west9)"),
    region("europe-west10", "Berlin (europe-west10)"),
    region("europe-west12", "Turin (europe-west12)"),
    region("me-central1", "Doha (me-central1)"),
    region("me-central2", "Dammam (me-central2)"),
    region("me-west1", "Tel Aviv (me-west1)"),
    region(
        "northamerica-northeast1",
        "Montreal (northamerica-northeast1)",
    ),
    region(
        "northamerica-northeast2",
        "Toronto (northamerica-northeast2)",
    ),
    region("northamerica-south1", "Mexico (northamerica-south1)"),
    region("southamerica-east1", "Sao Paulo (southamerica-east1)"),
    region("southamerica-west1", "Santiago (southamerica-west1)"),
    region("us-central1", "Iowa (us-central1)"),
    region("us-east1", "South Carolina (us-east1)"),
    region("us-east4", "Northern Virginia (us-east4)"),
    region("us-east5", "Columbus (us-east5)"),
    region("us-south1", "Dallas (us-south1)"),
    region("us-west1", "Oregon (us-west1)"),
    region("us-west2", "Los Angeles (us-west2)"),
    region("us-west3", "Salt Lake City (us-west3)"),
    region("us-west4", "Las Vegas (us-west4)"),
];
