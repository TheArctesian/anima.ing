//! The stock images of Ubuntu and Debian. Anyone can publish an image under any name, so an image
//! counts only with the account of its publisher.

use serde::Deserialize;

use super::{
    answer::List,
    query::{Ec2, Form, Page},
};
use crate::{Image, ProviderError};

/// `documentation.ubuntu.com/aws`.
const CANONICAL: &str = "099720109477";
/// `wiki.debian.org/Cloud/AmazonEC2Image`.
const DEBIAN: &str = "136693071363";

/// The name of an image of the release is `start`, any text, `middle` and its date.
struct Release {
    name: &'static str,
    owner: &'static str,
    start: &'static str,
    middle: &'static str,
}

const fn ubuntu(name: &'static str, middle: &'static str) -> Release {
    Release {
        name,
        owner: CANONICAL,
        start: "ubuntu/images/hvm-ssd",
        middle,
    }
}

const fn debian(name: &'static str, start: &'static str) -> Release {
    Release {
        name,
        owner: DEBIAN,
        start,
        middle: "",
    }
}

const RELEASES: [Release; 5] = [
    ubuntu("Ubuntu 26.04 LTS", "-26.04-amd64-server-"),
    ubuntu("Ubuntu 24.04 LTS", "-24.04-amd64-server-"),
    ubuntu("Ubuntu 22.04 LTS", "-22.04-amd64-server-"),
    debian("Debian 13", "debian-13-amd64-"),
    debian("Debian 12", "debian-12-amd64-"),
];

#[derive(Deserialize)]
struct Images {
    #[serde(rename = "imagesSet")]
    images: List<RawImage>,
    #[serde(rename = "nextToken")]
    next: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawImage {
    image_id: String,
    #[serde(default)]
    name: String,
    image_owner_id: String,
    architecture: String,
    root_device_name: Option<String>,
    #[serde(default)]
    creation_date: String,
}

impl Page for Images {
    type Row = RawImage;

    fn split(self) -> (Vec<RawImage>, Option<String>) {
        (self.images.items, self.next)
    }
}

impl Release {
    fn has(&self, image: &RawImage) -> bool {
        let rest = image.name.strip_prefix(self.start);
        image.image_owner_id == self.owner
            && image.architecture == "x86_64"
            && rest.is_some_and(|rest| rest.contains(self.middle))
    }
}

fn asked() -> Form {
    Form::new("DescribeImages")
        .with("Owner.1", CANONICAL)
        .with("Owner.2", DEBIAN)
}

/// The newest image of each release that the region has.
pub async fn offered(ec2: &Ec2<'_>) -> Result<Vec<Image>, ProviderError> {
    let names = RELEASES.map(|one| format!("{}*{}*", one.start, one.middle));
    let form = asked()
        .with("MaxResults", "1000")
        .filter(1, "name", names.iter().map(String::as_str))
        .filter(2, "architecture", ["x86_64"])
        .filter(3, "state", ["available"])
        .filter(4, "root-device-type", ["ebs"]);
    let found = ec2.all::<Images>(&form).await?;
    let newest = |release: &Release| {
        let image = (found.iter().filter(|one| release.has(one)))
            .max_by(|one, other| one.creation_date.cmp(&other.creation_date))?;
        Some(Image {
            id: image.image_id.clone(),
            name: release.name.to_owned(),
            location: Some(ec2.region().to_owned()),
        })
    };
    Ok(RELEASES.iter().filter_map(newest).collect())
}

/// The name of the root disk of a stock image. It differs between Ubuntu and Debian, and a wrong
/// one in an order would add a second disk.
pub async fn root_device(ec2: &Ec2<'_>, id: &str) -> Result<String, ProviderError> {
    let form = asked().with("ImageId.1", id);
    let found: Images = ec2.read(&form).await?;
    (found.images.items.into_iter())
        .find(|image| image.image_id == id && RELEASES.iter().any(|one| one.has(image)))
        .and_then(|image| image.root_device_name)
        .ok_or_else(|| {
            ProviderError::Refused("The image is not one of the offered images.".to_owned())
        })
}
