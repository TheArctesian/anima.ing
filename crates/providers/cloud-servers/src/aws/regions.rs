//! The commercial regions that AWS lists in `global-infrastructure/latest/regions` (December 2026).

use crate::Choice;

const fn region(value: &'static str, label: &'static str) -> Choice {
    Choice { value, label }
}

pub const REGIONS: &[Choice] = &[
    region("us-east-1", "US East (N. Virginia)"),
    region("us-east-2", "US East (Ohio)"),
    region("us-west-1", "US West (N. California)"),
    region("us-west-2", "US West (Oregon)"),
    region("af-south-1", "Africa (Cape Town)"),
    region("ap-east-1", "Asia Pacific (Hong Kong)"),
    region("ap-south-2", "Asia Pacific (Hyderabad)"),
    region("ap-southeast-3", "Asia Pacific (Jakarta)"),
    region("ap-southeast-5", "Asia Pacific (Malaysia)"),
    region("ap-southeast-4", "Asia Pacific (Melbourne)"),
    region("ap-south-1", "Asia Pacific (Mumbai)"),
    region("ap-southeast-6", "Asia Pacific (New Zealand)"),
    region("ap-northeast-3", "Asia Pacific (Osaka)"),
    region("ap-northeast-2", "Asia Pacific (Seoul)"),
    region("ap-southeast-1", "Asia Pacific (Singapore)"),
    region("ap-southeast-2", "Asia Pacific (Sydney)"),
    region("ap-east-2", "Asia Pacific (Taipei)"),
    region("ap-southeast-7", "Asia Pacific (Thailand)"),
    region("ap-northeast-1", "Asia Pacific (Tokyo)"),
    region("ca-central-1", "Canada (Central)"),
    region("ca-west-1", "Canada West (Calgary)"),
    region("eu-central-1", "Europe (Frankfurt)"),
    region("eu-west-1", "Europe (Ireland)"),
    region("eu-west-2", "Europe (London)"),
    region("eu-south-1", "Europe (Milan)"),
    region("eu-west-3", "Europe (Paris)"),
    region("eu-south-2", "Europe (Spain)"),
    region("eu-north-1", "Europe (Stockholm)"),
    region("eu-central-2", "Europe (Zurich)"),
    region("il-central-1", "Israel (Tel Aviv)"),
    region("mx-central-1", "Mexico (Central)"),
    region("me-south-1", "Middle East (Bahrain)"),
    region("me-central-1", "Middle East (UAE)"),
    region("sa-east-1", "South America (São Paulo)"),
];

/// The name of a region, or its code.
pub fn name(code: &str) -> &str {
    (REGIONS.iter().find(|one| one.value == code)).map_or(code, |one| one.label)
}
