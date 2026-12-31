//! What Azure makes for one server, as one deployment:
//! `https://learn.microsoft.com/azure/templates/microsoft.compute/virtualmachines`.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ring::signature::{Ed25519KeyPair, KeyPair as _};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::{group, offer::ImageKind};
use crate::{FirstBoot, Order, ProviderError};

pub const DISK_GB: u32 = 30;
const NETWORK: &str = "2024-05-01";
const COMPUTE: &str = "2024-07-01";
const USER: &str = "azureuser";

/// The body of the deployment. The user data holds the one-use code, so it is a secure parameter,
/// which Azure keeps in no history. `key` is the public key of the person.
pub fn deployment(
    (order, boot): (&Order, &FirstBoot),
    (group, image): (&str, &ImageKind),
    key: Option<&str>,
) -> Result<Value, ProviderError> {
    let public_key = match key {
        Some(key) => key.to_owned(),
        None => unused_key(boot)?,
    };
    let name = &order.name;
    let resources = json!([
        security(name, key.is_some()),
        resource(
            name,
            "virtualNetworks",
            "-network",
            (
                json!({
                    "addressSpace": { "addressPrefixes": ["10.0.0.0/24"] },
                    "subnets": [{ "name": "default", "properties": {
                        "addressPrefix": "10.0.0.0/24",
                        "networkSecurityGroup": { "id": id_of("networkSecurityGroups", name, "-nsg") },
                    } }],
                }),
                &[id_of("networkSecurityGroups", name, "-nsg")]
            )
        ),
        address(name),
        resource(
            name,
            "networkInterfaces",
            "-nic",
            (
                json!({
                    "ipConfigurations": [{ "name": "main", "properties": {
                        "privateIPAllocationMethod": "Dynamic",
                        "subnet": { "id": format!("[resourceId('Microsoft.Network/virtualNetworks/subnets', '{name}-network', 'default')]") },
                        "publicIPAddress": { "id": id_of("publicIPAddresses", name, "-ip") },
                    } }],
                }),
                &[
                    id_of("virtualNetworks", name, "-network"),
                    id_of("publicIPAddresses", name, "-ip")
                ]
            )
        ),
        machine(name, group, image),
    ]);
    let values = json!({
        "userData": { "value": STANDARD.encode(boot.user_data.as_bytes()) },
        "publicKey": { "value": public_key },
        "size": { "value": order.server_type },
    });
    Ok(json!({ "properties": {
        "mode": "Incremental",
        "parameters": values,
        "template": template(&resources),
    } }))
}

fn template(resources: &Value) -> Value {
    json!({
        "$schema": "https://schema.management.azure.com/schemas/2019-04-01/deploymentTemplate.json#",
        "contentVersion": "1.0.0.0",
        "parameters": {
            "userData": { "type": "secureString" },
            "publicKey": { "type": "string" },
            "size": { "type": "string" },
        },
        "resources": resources,
    })
}

fn id_of(kind: &str, name: &str, end: &str) -> String {
    format!("[resourceId('Microsoft.Network/{kind}', '{name}{end}')]")
}

fn resource(name: &str, kind: &str, end: &str, (properties, needs): (Value, &[String])) -> Value {
    json!({
        "type": format!("Microsoft.Network/{kind}"),
        "apiVersion": NETWORK,
        "name": format!("{name}{end}"),
        "location": "[resourceGroup().location]",
        "dependsOn": needs,
        "properties": properties,
    })
}

/// Nothing reaches the server from outside, except SSH when the person gave a key.
fn security(name: &str, with_ssh: bool) -> Value {
    let ssh = json!({ "name": "ssh", "properties": {
        "priority": 1000, "direction": "Inbound", "access": "Allow", "protocol": "Tcp",
        "sourceAddressPrefix": "*", "sourcePortRange": "*",
        "destinationAddressPrefix": "*", "destinationPortRange": "22",
    } });
    let rules = if with_ssh { vec![ssh] } else { Vec::new() };
    resource(
        name,
        "networkSecurityGroups",
        "-nsg",
        (json!({ "securityRules": rules }), &[]),
    )
}

fn address(name: &str) -> Value {
    let properties =
        json!({ "publicIPAllocationMethod": "Static", "publicIPAddressVersion": "IPv4" });
    let mut address = resource(name, "publicIPAddresses", "-ip", (properties, &[]));
    address["sku"] = json!({ "name": "Standard" });
    address
}

fn machine(name: &str, group: &str, image: &ImageKind) -> Value {
    json!({
        "type": "Microsoft.Compute/virtualMachines",
        "apiVersion": COMPUTE,
        "name": name,
        "location": "[resourceGroup().location]",
        "tags": group::tags(group, name),
        "dependsOn": [id_of("networkInterfaces", name, "-nic")],
        "properties": {
            "hardwareProfile": { "vmSize": "[parameters('size')]" },
            "storageProfile": {
                "imageReference": {
                    "publisher": "Canonical", "offer": image.offer, "sku": image.sku, "version": "latest",
                },
                "osDisk": {
                    "name": format!("{name}-disk"),
                    "createOption": "FromImage",
                    "diskSizeGB": DISK_GB,
                    "deleteOption": "Delete",
                    "managedDisk": { "storageAccountType": "StandardSSD_LRS" },
                },
            },
            "osProfile": {
                "computerName": name,
                "adminUsername": USER,
                "customData": "[parameters('userData')]",
                "linuxConfiguration": {
                    "disablePasswordAuthentication": true,
                    "ssh": { "publicKeys": [{
                        "path": format!("/home/{USER}/.ssh/authorized_keys"),
                        "keyData": "[parameters('publicKey')]",
                    }] },
                },
            },
            "networkProfile": { "networkInterfaces": [{
                "id": id_of("networkInterfaces", name, "-nic"),
                "properties": { "primary": true, "deleteOption": "Delete" },
            }] },
        },
    })
}

/// Azure makes no server without a key or a password. For a person who gave no key this is the
/// public half of a key that nobody keeps, and SSH stays closed.
fn unused_key(boot: &FirstBoot) -> Result<String, ProviderError> {
    let mut seed = Sha256::new();
    seed.update(b"anima: an SSH key that nobody keeps\n");
    seed.update(boot.user_data.as_bytes());
    let pair = Ed25519KeyPair::from_seed_unchecked(&seed.finalize())
        .map_err(|_| ProviderError::Unexpected)?;
    let mut blob = Vec::new();
    for part in [b"ssh-ed25519".as_slice(), pair.public_key().as_ref()] {
        let length = u32::try_from(part.len()).map_err(|_| ProviderError::Unexpected)?;
        blob.extend_from_slice(&length.to_be_bytes());
        blob.extend_from_slice(part);
    }
    Ok(format!("ssh-ed25519 {} anima", STANDARD.encode(blob)))
}
