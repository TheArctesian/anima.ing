//! The regions of Azure that are open to every subscription (December 2026).

use crate::Choice;

const fn region(value: &'static str, label: &'static str) -> Choice {
    Choice { value, label }
}

pub const REGIONS: &[Choice] = &[
    region("eastus", "East US (Virginia)"),
    region("eastus2", "East US 2 (Virginia)"),
    region("centralus", "Central US (Iowa)"),
    region("northcentralus", "North Central US (Illinois)"),
    region("southcentralus", "South Central US (Texas)"),
    region("westcentralus", "West Central US (Wyoming)"),
    region("westus", "West US (California)"),
    region("westus2", "West US 2 (Washington)"),
    region("westus3", "West US 3 (Arizona)"),
    region("canadacentral", "Canada Central (Toronto)"),
    region("canadaeast", "Canada East (Quebec)"),
    region("mexicocentral", "Mexico Central"),
    region("brazilsouth", "Brazil South"),
    region("chilecentral", "Chile Central"),
    region("northeurope", "North Europe (Ireland)"),
    region("westeurope", "West Europe (Netherlands)"),
    region("uksouth", "UK South (London)"),
    region("ukwest", "UK West (Cardiff)"),
    region("francecentral", "France Central (Paris)"),
    region("germanywestcentral", "Germany West Central (Frankfurt)"),
    region("switzerlandnorth", "Switzerland North (Zurich)"),
    region("norwayeast", "Norway East"),
    region("swedencentral", "Sweden Central"),
    region("polandcentral", "Poland Central (Warsaw)"),
    region("italynorth", "Italy North (Milan)"),
    region("spaincentral", "Spain Central (Madrid)"),
    region("austriaeast", "Austria East (Vienna)"),
    region("israelcentral", "Israel Central"),
    region("qatarcentral", "Qatar Central"),
    region("uaenorth", "UAE North (Dubai)"),
    region("southafricanorth", "South Africa North (Johannesburg)"),
    region("centralindia", "Central India (Pune)"),
    region("southindia", "South India (Chennai)"),
    region("westindia", "West India (Mumbai)"),
    region("eastasia", "East Asia (Hong Kong)"),
    region("southeastasia", "Southeast Asia (Singapore)"),
    region("indonesiacentral", "Indonesia Central (Jakarta)"),
    region("malaysiawest", "Malaysia West"),
    region("japaneast", "Japan East (Tokyo)"),
    region("japanwest", "Japan West (Osaka)"),
    region("koreacentral", "Korea Central (Seoul)"),
    region("koreasouth", "Korea South (Busan)"),
    region("australiaeast", "Australia East (Sydney)"),
    region("australiasoutheast", "Australia Southeast (Melbourne)"),
    region("newzealandnorth", "New Zealand North (Auckland)"),
];

/// The name of a region, or its code.
pub fn name(code: &str) -> &str {
    (REGIONS.iter().find(|one| one.value == code)).map_or(code, |one| one.label)
}
