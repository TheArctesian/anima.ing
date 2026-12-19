//! Optional volume evidence on one authenticated Linux system Docker connection.

mod http;

use std::{collections::BTreeSet, time::Instant};

use serde::{Deserialize, Deserializer, de};
use serde_json::json;

use crate::{EngineKind, Inventory, forms::is_engine_name, startup::Ready};

use super::{super::docker_peer::Engine, NAMES};

const PROJECT_LABEL: &str = "com.docker.compose.project";

pub(super) struct Measurement {
    engine: Engine,
    http: http::Connection,
    before: BTreeSet<String>,
}

impl Measurement {
    pub(super) fn start(
        ready: &Ready,
        (project, inventory): (&str, &Inventory),
        deadline: Instant,
    ) -> Option<Self> {
        if ready.engine() != EngineKind::System || !is_engine_name(project) {
            return None;
        }
        let expected = inventory
            .volumes
            .iter()
            .map(|volume| volume.name.as_str())
            .collect::<BTreeSet<_>>();
        if expected.len() > NAMES || inventory.volumes.len() > NAMES {
            return None;
        }
        let (engine, socket) = Engine::open(&ready.paths().socket)?;
        let mut http = http::Connection::new(socket, deadline);
        let project_filter = json!({"label":[format!("{PROJECT_LABEL}={project}")]});
        let before = names(&http.volumes(&project_filter)?, Some(project))?;
        if !engine.current() || !before.iter().map(String::as_str).eq(expected) {
            return None;
        }
        Some(Self {
            engine,
            http,
            before,
        })
    }

    pub(super) fn current(&self) -> bool {
        self.engine.current() && self.http.time_left()
    }

    pub(super) fn count(mut self) -> Option<u64> {
        if !self.current() {
            return None;
        }
        // An empty prior set needs no post-removal query.
        if self.before.is_empty() {
            return self.http.time_left().then_some(0);
        }
        let filter = name_filter(&self.before);
        let after = names(&self.http.volumes(&filter)?, None)?;
        if !self.engine.current() || !self.http.time_left() {
            return None;
        }
        absent_count(&self.before, &after)
    }
}

/// The R-849 count: the number of prior names absent from the complete read after the removal.
/// A name outside the prior set makes the read ambiguous, so it gives no count.
fn absent_count(before: &BTreeSet<String>, after: &BTreeSet<String>) -> Option<u64> {
    if !after.is_subset(before) {
        return None;
    }
    u64::try_from(before.difference(after).count()).ok()
}

fn name_filter(names: &BTreeSet<String>) -> serde_json::Value {
    let alternatives: Vec<_> = names.iter().map(|name| name.replace('.', "\\.")).collect();
    json!({"name":[format!("^({})$", alternatives.join("|"))]})
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct VolumeList {
    #[serde(deserialize_with = "bounded_volumes")]
    volumes: Vec<Volume>,
    warnings: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Volume {
    name: String,
    labels: Option<Labels>,
}

#[derive(Deserialize)]
struct Labels {
    #[serde(rename = "com.docker.compose.project")]
    project: Option<String>,
}

fn bounded_volumes<'de, D: Deserializer<'de>>(decoder: D) -> Result<Vec<Volume>, D::Error> {
    struct Volumes;

    impl<'de> de::Visitor<'de> for Volumes {
        type Value = Vec<Volume>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(formatter, "at most {NAMES} Docker volume entries")
        }

        fn visit_seq<A: de::SeqAccess<'de>>(self, mut list: A) -> Result<Self::Value, A::Error> {
            let mut rows = Vec::new();
            while rows.len() < NAMES {
                let Some(entry) = list.next_element()? else {
                    return Ok(rows);
                };
                rows.push(entry);
            }
            if list.next_element::<de::IgnoredAny>()?.is_some() {
                return Err(de::Error::custom(
                    "Docker volume response exceeds the row limit",
                ));
            }
            Ok(rows)
        }
    }

    decoder.deserialize_seq(Volumes)
}

fn names(body: &[u8], expected_project: Option<&str>) -> Option<BTreeSet<String>> {
    let parsed: VolumeList = serde_json::from_slice(body).ok()?;
    if parsed.volumes.len() > NAMES || parsed.warnings.is_some_and(|warnings| !warnings.is_empty())
    {
        return None;
    }
    let mut unique = BTreeSet::new();
    for volume in parsed.volumes {
        let project = volume
            .labels
            .as_ref()
            .and_then(|labels| labels.project.as_deref());
        if !is_engine_name(&volume.name)
            || expected_project.is_some_and(|expected| project != Some(expected))
            || !unique.insert(volume.name)
        {
            return None;
        }
    }
    Some(unique)
}

#[cfg(test)]
mod tests;
