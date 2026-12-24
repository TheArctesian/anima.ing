//! Amazon EC2: `https://docs.aws.amazon.com/AWSEC2/latest/APIReference`. An account here is one
//! region of an AWS account.

mod answer;
mod images;
mod prices;
mod query;
mod regions;
pub mod sign;

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::TimeDelta;

use crate::{
    Caller, Connected, Credentials, Field, FirstBoot, Followed, Location, Offer, Order, Price,
    ProviderError, Server, ServerAccount, ServerState, ServerType, SshKey, Started,
};
use answer::{Instance, Instances, Keys, Made, RawType, Types};
use query::{Ec2, Form, decoded};

pub const FIELDS: &[Field] = &[
    Field {
        secret: false,
        longest: 128,
        ..Field::secret(
            "access_key_id",
            "Access key ID",
            "In the IAM console, make a user with a policy that allows ec2:DescribeInstances, ec2:DescribeInstanceTypes, ec2:DescribeImages, ec2:DescribeKeyPairs, ec2:RunInstances, ec2:CreateTags and ec2:TerminateInstances, and pricing:GetProducts to see prices. Then make an access key for the user.",
        )
        .at("https://console.aws.amazon.com/iam/home#/users")
    },
    Field::secret(
        "secret_access_key",
        "Secret access key",
        "AWS shows it one time, when the access key is made.",
    ),
    Field {
        secret: false,
        choices: regions::REGIONS,
        ..Field::secret(
            "region",
            "Region",
            "Servers are made in this region. Connect the account again for a different region. AWS must have the region turned on for the account.",
        )
    },
];

/// Types for general use, the newest generations and one that almost every region has.
const FAMILIES: [&str; 22] = [
    "t3", "t3a", "m6i", "m7i", "m7i-flex", "m7a", "m8i", "m8i-flex", "m8a", "c6i", "c7i",
    "c7i-flex", "c7a", "c8i", "c8i-flex", "c8a", "r6i", "r7i", "r7a", "r8i", "r8i-flex", "r8a",
];
const MOST_CORES: u32 = 16;
/// A type has no disk of its own: each order adds a root disk of this size.
const DISK_GB: u32 = 30;
/// The limit of EC2, before base64.
const MOST_USER_DATA: usize = 16 * 1024;
/// How long EC2 can say that a new server does not exist.
const UNKNOWN_FOR: TimeDelta = TimeDelta::minutes(5);

pub struct Aws<'a> {
    ec2: Ec2<'a>,
}

impl<'a> Aws<'a> {
    pub fn new(credentials: Credentials, caller: &'a dyn Caller) -> Self {
        Self {
            ec2: Ec2 {
                credentials,
                caller,
            },
        }
    }

    /// A deleted one too, while EC2 still shows it.
    async fn instance(&self, id: &str) -> Result<Option<Instance>, ProviderError> {
        let form = Form::new("DescribeInstances").with("InstanceId.1", checked(id)?);
        match self.ec2.all::<Instances>(&form).await {
            Ok(found) => Ok(found.into_iter().find(|one| one.id == id)),
            Err(ProviderError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn types(&self) -> Result<Vec<ServerType>, ProviderError> {
        let names = FAMILIES.map(|family| format!("{family}.*"));
        let form = Form::new("DescribeInstanceTypes")
            .with("MaxResults", "100")
            .filter(1, "instance-type", names.iter().map(String::as_str))
            .filter(2, "processor-info.supported-architecture", ["x86_64"])
            .filter(3, "bare-metal", ["false"])
            .filter(4, "supported-usage-class", ["on-demand"]);
        let mut types: Vec<ServerType> = (self.ec2.all::<Types>(&form).await?.into_iter())
            .filter_map(|raw| server_type(raw, self.ec2.region()))
            .collect();
        types.sort_by(|one, other| {
            let key = |of: &ServerType| (of.cores, of.memory_mb);
            key(one)
                .cmp(&key(other))
                .then_with(|| one.id.cmp(&other.id))
        });
        let names: Vec<&str> = types.iter().map(|one| one.id.as_str()).collect();
        let hourly = prices::hourly(&self.ec2, &names).await;
        for one in &mut types {
            one.prices[0].hourly = hourly.get(&one.id).copied();
        }
        Ok(types)
    }
}

#[async_trait]
impl ServerAccount for Aws<'_> {
    async fn connect(&self) -> Result<Connected, ProviderError> {
        let form = Form::new("DescribeInstances").with("MaxResults", "5");
        let _: Instances = self.ec2.read(&form).await?;
        Ok(Connected {
            label: format!("AWS {}", self.ec2.region()),
            credentials: self.ec2.credentials.clone(),
        })
    }

    async fn offer(&self) -> Result<Offer, ProviderError> {
        let region = self.ec2.region();
        let types = self.types().await?;
        let images = images::offered(&self.ec2).await?;
        let keys: Keys = self.ec2.read(&Form::new("DescribeKeyPairs")).await?;
        Ok(Offer {
            currency: "USD".to_owned(),
            locations: vec![Location {
                id: region.to_owned(),
                name: regions::name(region).to_owned(),
            }],
            types,
            images,
            ssh_keys: (keys.keys.items.into_iter())
                .map(|key| SshKey {
                    id: key.name.clone(),
                    name: key.name,
                })
                .collect(),
        })
    }

    async fn servers(&self) -> Result<Vec<Server>, ProviderError> {
        let form = Form::new("DescribeInstances").with("MaxResults", "1000");
        let found = self.ec2.all::<Instances>(&form).await?;
        Ok((found.into_iter())
            .filter_map(|one| one.server(self.ec2.region()))
            .collect())
    }

    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError> {
        let found = self.instance(id).await?;
        Ok(found.and_then(|one| one.server(self.ec2.region())))
    }

    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError> {
        let refused = |words: &str| Err(ProviderError::Refused(words.to_owned()));
        if order.location != self.ec2.region() {
            return refused("This account makes servers in its own region only.");
        }
        if boot.user_data.len() > MOST_USER_DATA {
            return refused("The user data is longer than the 16 KB that AWS takes.");
        }
        let root = images::root_device(&self.ec2, &order.image).await?;
        let form = order_form(order, boot, &root);
        // AWS makes one server for one token. The token follows from the whole order, with the
        // one-use code in its user data, so the same order sent again makes no second server.
        let token = form.digest();
        let answer = (self.ec2.change(&form.with("ClientToken", &token))).await?;
        // AWS took the order, so the server can exist when its answer is not readable.
        let made: Made = decoded(&answer).map_err(|_| ProviderError::Unavailable)?;
        let first = (made.instances.items.into_iter().next()).ok_or(ProviderError::Unavailable)?;
        Ok(Started {
            id: first.id,
            follow: self.ec2.caller.now().timestamp().to_string(),
        })
    }

    /// `follow` is the time of the order, in Unix seconds: EC2 can need a while to know its own
    /// new server.
    async fn follow(&self, id: &str, follow: &str) -> Result<Followed, ProviderError> {
        let Some(found) = self.instance(id).await? else {
            let ordered: i64 = follow.parse().unwrap_or_default();
            let age = self.ec2.caller.now().timestamp().saturating_sub(ordered);
            return if age < UNKNOWN_FOR.num_seconds() {
                Ok(Followed::Wait(follow.to_owned()))
            } else {
                Err(ProviderError::NotFound)
            };
        };
        match found.server(self.ec2.region()) {
            None => Err(ProviderError::NotFound),
            Some(server) if server.state == ServerState::Running => Ok(Followed::Running),
            Some(_) => Ok(Followed::Wait(follow.to_owned())),
        }
    }

    async fn delete(&self, id: &str) -> Result<(), ProviderError> {
        let form = Form::new("TerminateInstances").with("InstanceId.1", checked(id)?);
        match self.ec2.change(&form).await {
            Ok(_) | Err(ProviderError::NotFound) => Ok(()),
            Err(error) => Err(error),
        }
    }
}

fn order_form(order: &Order, boot: &FirstBoot, root: &str) -> Form {
    let form = Form::new("RunInstances")
        .with("ImageId", &order.image)
        .with("InstanceType", &order.server_type)
        .with("MinCount", "1")
        .with("MaxCount", "1")
        .with("UserData", &STANDARD.encode(boot.user_data.as_bytes()))
        .with("InstanceInitiatedShutdownBehavior", "stop")
        .with("MetadataOptions.HttpEndpoint", "enabled")
        .with("MetadataOptions.HttpTokens", "required")
        .with("BlockDeviceMapping.1.DeviceName", root)
        .with("BlockDeviceMapping.1.Ebs.VolumeType", "gp3")
        .with("BlockDeviceMapping.1.Ebs.VolumeSize", &DISK_GB.to_string())
        .with("BlockDeviceMapping.1.Ebs.DeleteOnTermination", "true")
        .with("TagSpecification.1.ResourceType", "instance")
        .with("TagSpecification.1.Tag.1.Key", "Name")
        .with("TagSpecification.1.Tag.1.Value", &order.name)
        .with("TagSpecification.1.Tag.2.Key", "anima")
        .with("TagSpecification.1.Tag.2.Value", "device");
    // EC2 takes one key pair.
    match order.ssh_keys.first() {
        Some(key) => form.with("KeyName", key),
        None => form,
    }
}

/// With no price yet: the price list is a different API.
fn server_type(raw: RawType, region: &str) -> Option<ServerType> {
    let cores = raw.v_cpu_info.count;
    (cores <= MOST_CORES).then(|| ServerType {
        name: raw.instance_type.clone(),
        id: raw.instance_type,
        cores,
        memory_mb: raw.memory_info.megabytes,
        disk_gb: DISK_GB,
        prices: vec![Price {
            location: region.to_owned(),
            hourly: None,
            monthly: None,
        }],
    })
}

fn checked(id: &str) -> Result<&str, ProviderError> {
    let small_hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    let digits = id.strip_prefix("i-").unwrap_or_default();
    if (8..=17).contains(&digits.len()) && digits.bytes().all(small_hex) {
        Ok(id)
    } else {
        Err(ProviderError::NotFound)
    }
}
