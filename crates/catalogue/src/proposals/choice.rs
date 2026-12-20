//! The newer version of one entry (HOST-067). The main image gives the version; each image whose
//! tag names the version moves with it (its GPU forms, and the images of other services built
//! from the same release). A bundled database never moves: its tag names its own version, and an
//! image of a database server of a fixed list stays even when its tag names the version.

use super::{
    Hold, Manifest, Moved, NotRead, Proposal, Registry,
    built::{self, not_older},
    tag::Scheme,
};
use crate::{
    Recipe,
    entry::{Entry, Kind, Pinned},
    file::{around, bare},
};

/// The last part of the repository of a database server, which only a person moves.
const DATABASES: [&str; 13] = [
    "postgres",
    "postgis",
    "pgvector",
    "mysql",
    "mariadb",
    "mongo",
    "redis",
    "valkey",
    "kvrocks",
    "clickhouse-server",
    "surrealdb",
    "opensearch",
    "meilisearch",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Propose a newer major version too.
    pub major: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Proposed(Proposal),
    /// No newer stable version in the major version of the entry; `newer_major` is the newest
    /// version outside it, which only `--major` proposes.
    Current {
        newer_major: Option<String>,
    },
    Held(Hold),
    Deprecated,
    Skipped(Skip),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Skip {
    #[error("the entry cannot be read")]
    NotReadable,
    #[error("the tag of the main image does not name the version")]
    VersionNotInTag,
    #[error("the tag of the main image has no number, so it moves")]
    MovingTag,
    #[error("the version is a pre-release")]
    PreRelease,
    #[error("the main image: {0}")]
    Registry(NotRead),
    #[error("the registry has no tag {tag} for the service {service}")]
    TagMissing { service: String, tag: String },
    #[error("the registry gives no processor type for the tag {tag}")]
    NoPlatform { tag: String },
    #[error("a database server changes its major version only by a person")]
    DatabaseMajor,
    #[error("the image of {tag}, and of the tags below it, was built before the pinned image")]
    Older { tag: String },
}

impl Skip {
    /// The reason as the report writes it.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotReadable => "not-readable",
            Self::VersionNotInTag => "version-not-in-tag",
            Self::MovingTag => "moving-tag",
            Self::PreRelease => "pre-release",
            Self::Registry(NotRead::Registry) => "registry-not-known",
            Self::Registry(_) => "registry-not-read",
            Self::TagMissing { .. } => "tag-missing",
            Self::NoPlatform { .. } => "no-platform",
            Self::DatabaseMajor => "database-major",
            Self::Older { .. } => "older-build",
        }
    }
}

fn repository(image: &str) -> &str {
    image
        .split_once('@')
        .map_or(image, |(repository, _)| repository)
}

fn is_database(image: &str) -> bool {
    let last = repository(image).rsplit('/').next().unwrap_or_default();
    DATABASES.contains(&last)
}

/// The image of the main service in `compose.yaml` (HOST-073).
fn main_image<'a>(entry: &'a Entry, recipe: &Recipe) -> Option<&'a Pinned> {
    let anima = &entry.anima;
    let service = anima.main.as_deref().unwrap_or(&anima.test.service);
    let compose = recipe.compose.as_deref()?;
    (anima.images.iter()).find(|image| image.service == service && compose.contains(&image.image))
}

/// Each newer stable version that a tag of the main image gives, in the scheme of `current`,
/// with the text of the tag around it unchanged.
fn versions<'a>(
    current: &Scheme,
    tags: &'a [String],
    around: (&str, &str),
) -> Vec<(&'a str, Scheme)> {
    let (before, after) = around;
    (tags.iter())
        .filter_map(|tag| {
            let middle = tag.strip_prefix(before)?.strip_suffix(after)?;
            let scheme = Scheme::read(middle)?;
            let newer =
                scheme.same_as(current) && !scheme.pre_release() && scheme.order(current).is_gt();
            newer.then_some((middle, scheme))
        })
        .collect()
}

/// `found`, highest number first.
fn highest_first<'a>(
    found: impl Iterator<Item = &'a (&'a str, Scheme)>,
) -> Vec<&'a (&'a str, Scheme)> {
    let mut found: Vec<_> = found.collect();
    found.sort_by(|left, right| right.1.order(&left.1));
    found
}

/// The places in `found` (highest number first) in groups of the same numbers: tags that
/// differ only by a commit name.
fn same_numbers(found: &[&(&str, Scheme)]) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (at, (_, scheme)) in found.iter().enumerate() {
        match groups.last_mut() {
            Some(group) if found[group[0]].1.order(scheme).is_eq() => group.push(at),
            _ => groups.push(vec![at]),
        }
    }
    groups
}

/// The processor types of `manifest`, each once and sorted, with no attestation
/// (`unknown/unknown`).
fn platforms(manifest: &Manifest) -> Vec<String> {
    let mut platforms: Vec<String> = (manifest.platforms.iter())
        .filter(|platform| !platform.starts_with("unknown/"))
        .cloned()
        .collect();
    platforms.sort();
    platforms.dedup();
    platforms
}

/// The image text and the processor types of `tag` of the image of `pinned`.
fn resolved(
    pinned: &Pinned,
    tag: &str,
    registry: &mut impl Registry,
) -> Result<(String, Vec<String>), Skip> {
    let place = repository(&pinned.image);
    let manifest = registry.manifest(place, tag).map_err(|error| match error {
        NotRead::Missing => Skip::TagMissing {
            service: pinned.service.clone(),
            tag: tag.to_owned(),
        },
        other => Skip::Registry(other),
    })?;
    Ok((format!("{place}@{}", manifest.digest), platforms(&manifest)))
}

/// Each image of `entry` that moves to `version`, read from the registry once for each tag.
fn moved(
    entry: &Entry,
    service: &str,
    version: &str,
    registry: &mut impl Registry,
) -> Result<Vec<Moved>, Skip> {
    let mut moved: Vec<Moved> = Vec::new();
    for (index, image) in entry.anima.images.iter().enumerate() {
        if image.service != service && is_database(&image.image) {
            continue;
        }
        let Some((before, after)) = around(&image.tag, &entry.version) else {
            continue;
        };
        let tag = format!("{before}{version}{after}");
        let place = repository(&image.image);
        let read = (moved.iter()).find(|done| repository(&done.image) == place && done.tag == tag);
        let (reference, kinds) = if let Some(done) = read {
            (done.image.clone(), done.platforms.clone())
        } else {
            resolved(image, &tag, registry)?
        };
        if kinds.is_empty() {
            return Err(Skip::NoPlatform { tag });
        }
        moved.push(Moved {
            index,
            service: image.service.clone(),
            from: image.tag.clone(),
            tag,
            image: reference,
            platforms: kinds,
        });
    }
    Ok(moved)
}

fn newer(
    entry: &Entry,
    recipe: &Recipe,
    registry: &mut impl Registry,
    options: Options,
) -> Result<Outcome, Skip> {
    let main = main_image(entry, recipe).ok_or(Skip::NotReadable)?;
    let place = around(&main.tag, &entry.version).ok_or(Skip::VersionNotInTag)?;
    let current = bare(&entry.version);
    let scheme = Scheme::read(current).ok_or(Skip::VersionNotInTag)?;
    if scheme.moves() {
        return Err(Skip::MovingTag);
    }
    if scheme.pre_release() {
        return Err(Skip::PreRelease);
    }
    let tags = registry
        .tags(repository(&main.image))
        .map_err(Skip::Registry)?;
    let found = versions(&scheme, &tags, place);
    let any = highest_first(found.iter());
    let same = highest_first((found.iter()).filter(|(_, found)| found.major() == scheme.major()));
    let candidates = if options.major { &any } else { &same };
    if candidates.is_empty() {
        let newer_major = any.first().map(|(version, _)| (*version).to_owned());
        return Ok(Outcome::Current { newer_major });
    }
    let groups = same_numbers(candidates);
    let (before, after) = place;
    let tags: Vec<Vec<String>> = (groups.iter())
        .map(|group| {
            (group.iter())
                .map(|at| format!("{before}{}{after}", candidates[*at].0))
                .collect()
        })
        .collect();
    let pinned = built::Pinned {
        repository: repository(&main.image),
        digest: main.image.split_once('@').map_or("", |(_, digest)| digest),
    };
    let (group, at) = not_older(registry, pinned, &tags)?;
    let (version, chosen) = candidates[groups[group][at]];
    let major = chosen.major() != scheme.major();
    if major && entry.anima.kind == Kind::Database {
        return Err(Skip::DatabaseMajor);
    }
    let lead = &entry.version[..entry.version.len() - current.len()];
    Ok(Outcome::Proposed(Proposal {
        entry: entry.id.clone(),
        from: entry.version.clone(),
        to: format!("{lead}{version}"),
        major,
        images: moved(entry, &main.service, version, registry)?,
    }))
}

/// The newer version of the entry of `recipe`: none for a deprecated entry or one that a hold
/// keeps; with `options.major`, also a newer major version.
pub fn propose(
    recipe: &Recipe,
    holds: &[Hold],
    registry: &mut impl Registry,
    options: Options,
) -> Outcome {
    let Some(entry) =
        (recipe.entry.as_deref()).and_then(|text| serde_json::from_str::<Entry>(text).ok())
    else {
        return Outcome::Skipped(Skip::NotReadable);
    };
    if entry.anima.deprecated.is_some() {
        return Outcome::Deprecated;
    }
    if let Some(hold) = holds.iter().find(|hold| hold.entry == entry.id) {
        return Outcome::Held(hold.clone());
    }
    newer(&entry, recipe, registry, options).unwrap_or_else(Outcome::Skipped)
}
