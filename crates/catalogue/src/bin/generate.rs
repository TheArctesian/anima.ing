//! The generator of the recipes of LinuxServer.io (task H39); it reaches no network.
//! It writes nothing when a recipe that exists would change in more than its digest, its version
//! or the description of Anima, or was written by a person (SF-244), and nothing when a pinned
//! image has no description of Anima (OD-HOST-128).

use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write as _,
    fs, io,
    path::Path,
    process::ExitCode,
};

use catalogue::{
    Recipe,
    linuxserver::{
        self, Assessment, Existing, Image, Pin, Unfit, assess, description, list, recipe, reviewed,
        revision, signed_in, tested, update,
    },
    published, read,
};
use serde::Deserialize;

/// A digest that no registry gives: the report uses it for an image with no pin.
const NO_DIGEST: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
/// The platform that a registry gives a manifest of no platform: the report uses it for an image
/// with no pin. No recipe is written with it.
const NO_PLATFORM: &str = "unknown/unknown";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read {
    tag: String,
    digest: String,
    resolved: String,
    /// The platforms of the digest, read from the registry with no pull (task H314).
    platforms: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
enum GenerateError {
    #[error("usage: generate <fleet.json> <pins.json> <entries folder>")]
    Usage,
    #[error("a file cannot be read or written")]
    File(#[from] io::Error),
    #[error(transparent)]
    Fleet(#[from] linuxserver::FleetError),
    #[error("the file of digests cannot be read")]
    Pins(#[from] serde_json::Error),
    #[error("the folder of the catalogue cannot be read")]
    Folder(#[from] catalogue::ReadError),
    #[error("{0} recipes were not written; nothing was written")]
    Refused(usize),
}

fn write(root: &Path, made: &Recipe) -> io::Result<()> {
    let folder = root.join(&made.folder);
    fs::create_dir_all(&folder)?;
    for (name, text) in [
        ("entry.json", &made.entry),
        ("compose.yaml", &made.compose),
        ("environment.example", &made.environment),
    ] {
        fs::write(folder.join(name), text.as_deref().unwrap_or_default())?;
    }
    Ok(())
}

fn report(places: &[(String, Assessment)]) -> String {
    let mut groups: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (name, place) in places {
        let group = match place {
            Assessment::Fits => "fits".to_owned(),
            Assessment::FitsWithPortMoved => "fits with a port moved".to_owned(),
            Assessment::FitsWithPartOff => "fits with an optional part off".to_owned(),
            Assessment::Unfit(Unfit::Capability(capability)) => format!("capability {capability}"),
            Assessment::Unfit(reason) => reason.code().to_owned(),
        };
        groups.entry(group).or_default().push(name);
    }
    let mut text = format!(
        "{} images\n\n| Place | Count | Images |\n| --- | --- | --- |\n",
        places.len()
    );
    for (group, names) in groups {
        writeln!(text, "| {group} | {} | {} |", names.len(), names.join(", "))
            .expect("a String takes text");
    }
    text
}

/// The run adds the ports of each recipe it makes, so no two recipes publish the same port.
fn taken_before(existing: &[Recipe], images: &[Image], pins: &BTreeMap<String, Read>) -> Vec<u16> {
    let made_here: BTreeSet<&str> = (images.iter())
        .filter(|image| !image.deprecated && pins.contains_key(&image.name))
        .map(|image| image.name.as_str())
        .collect();
    (existing.iter())
        .filter(|recipe| !made_here.contains(recipe.folder.as_str()))
        .flat_map(published)
        .collect()
}

/// The recipe of `image` that keeps what the catalogue holds in its recipe `old` (SF-255,
/// HOST-072, HOST-065).
fn remade(image: &Image, pin: &Pin, old: Option<&Recipe>, taken: &[u16]) -> Result<Recipe, Unfit> {
    let read = old.and_then(reviewed);
    let test = old.and_then(tested);
    let sign_in = old.and_then(signed_in);
    let around = Existing {
        reviewed: read.as_ref(),
        tested: test.as_ref(),
        taken,
        sign_in: sign_in.as_ref(),
        revision: old.and_then(revision),
    };
    recipe(image, pin, around)
}

fn run(arguments: &[String]) -> Result<String, GenerateError> {
    let [_, fleet, pins, root] = arguments else {
        return Err(GenerateError::Usage);
    };
    let fleet = list(&fs::read_to_string(fleet)?)?;
    let pins: BTreeMap<String, Read> = serde_json::from_str(&fs::read_to_string(pins)?)?;
    let root = Path::new(root);
    let existing = read(root)?;
    let mut taken = taken_before(&existing, &fleet.images, &pins);
    let mut writes = Vec::new();
    let mut refused = 0;
    let mut places = Vec::new();
    for image in fleet.images.iter().filter(|image| !image.deprecated) {
        let pinned = pins.get(&image.name);
        let pin = Pin {
            tag: pinned.map_or(image.version.clone(), |read| read.tag.clone()),
            digest: pinned.map_or(NO_DIGEST.to_owned(), |read| read.digest.clone()),
            resolved: pinned.map_or(fleet.read.clone(), |read| read.resolved.clone()),
            read: fleet.read.clone(),
            platforms: pinned.map_or(vec![NO_PLATFORM.to_owned()], |read| read.platforms.clone()),
        };
        places.push((image.name.clone(), assess(image, &pin)));
        if pinned.is_none() {
            continue;
        }
        if description(&image.name).is_none() {
            eprintln!(
                "{}: not written (no description in descriptions.json)",
                image.name
            );
            refused += 1;
            continue;
        }
        let old = existing.iter().find(|recipe| recipe.folder == image.name);
        let made = remade(image, &pin, old, &taken);
        if let Ok(made) = &made {
            taken.extend(published(made));
        }
        match made {
            Err(reason) => eprintln!("{}: not written ({reason})", image.name),
            Ok(made) => match old {
                None => writes.push(made),
                Some(old) => match update(old, &made) {
                    Ok(()) => writes.push(made),
                    Err(change) => {
                        eprintln!("{}: not written ({change})", image.name);
                        refused += 1;
                    }
                },
            },
        }
    }
    if refused > 0 {
        return Err(GenerateError::Refused(refused));
    }
    for made in &writes {
        write(root, made)?;
    }
    Ok(report(&places))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().collect();
    match run(&arguments) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("generate: {error}");
            ExitCode::FAILURE
        }
    }
}
