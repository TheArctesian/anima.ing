//! The Compose file of a recipe against its entry (task H28).

mod images;
mod version;

pub(crate) use images::each_image_used;
use images::{images, used};
pub(crate) use version::{around, bare, matched as version_matched};

use compose_rules::{Node, Settings, forms::whole};

use crate::{
    ANIMA_PORTS, Code,
    entry::{Anima, HealthTest, Kind, Mark, Protocol, Reach},
    example, privileges,
};

const LONGEST_TEST: u32 = 900;
const LOCAL: &str = "127.0.0.1";

fn services(document: &Node) -> &[(String, Node)] {
    document
        .get("services")
        .and_then(Node::entries)
        .unwrap_or(&[])
}

fn ports(service: &Node) -> &[Node] {
    match service.get("ports") {
        Some(Node::List(ports)) => ports,
        _ => &[],
    }
}

fn open_ports(document: &Node) -> Vec<(u64, Protocol)> {
    let mut open: Vec<(u64, Protocol)> = services(document)
        .iter()
        .flat_map(|(_, service)| ports(service))
        .filter(|port| port.get("host_ip").and_then(Node::text) != Some(LOCAL))
        .filter_map(|port| {
            let published = port.get("published").and_then(Node::text).and_then(whole)?;
            let protocol = match port.get("protocol").and_then(Node::text) {
                Some("udp") => Protocol::Udp,
                _ => Protocol::Tcp,
            };
            Some((published, protocol))
        })
        .collect();
    open.sort_unstable();
    open.dedup();
    open
}

pub(crate) fn published(document: &Node) -> Vec<u16> {
    let mut published: Vec<u16> = services(document)
        .iter()
        .flat_map(|(_, service)| ports(service))
        .filter_map(|port| port.get("published").and_then(Node::text).and_then(whole))
        .filter_map(|port| u16::try_from(port).ok())
        .collect();
    published.sort_unstable();
    published.dedup();
    published
}

fn publishes_anima_port(document: &Node) -> bool {
    published(document)
        .iter()
        .any(|port| ANIMA_PORTS.contains(port))
}

fn marked_ports(marks: &[Mark]) -> Vec<(u64, Protocol)> {
    let mut marked: Vec<(u64, Protocol)> = marks
        .iter()
        .flat_map(|mark| match mark {
            Mark::NetworkPort { port, protocols } => protocols
                .iter()
                .map(|protocol| (u64::from(*port), *protocol))
                .collect(),
            _ => Vec::new(),
        })
        .collect();
    marked.sort_unstable();
    marked.dedup();
    marked
}

/// What the check of one Compose file of a recipe found.
pub(crate) struct Checked {
    pub codes: Vec<Code>,
    /// The rules of a Compose file passed the file.
    pub passed: bool,
    /// The names of the services, in the order of the file.
    pub services: Vec<String>,
    /// The ports of the machine that the file publishes.
    pub published: Vec<u16>,
    /// The service and the image of each service.
    pub used: Vec<(String, String)>,
}

/// `compose` passes the check of `compose.yaml` with no other form of the recipe.
pub(crate) fn sound_alone(anima: &Anima, compose: &str, environment: &str) -> bool {
    let checked = check(anima, compose, environment, false);
    checked.codes.is_empty() && each_image_used(anima, &checked.used)
}

fn volumes_described(anima: &Anima, document: &Node) -> bool {
    let mut declared: Vec<&str> = document
        .get("volumes")
        .and_then(Node::entries)
        .unwrap_or(&[])
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    let mut described: Vec<&str> = anima
        .volumes
        .iter()
        .map(|kept| kept.volume.as_str())
        .collect();
    declared.sort_unstable();
    described.sort_unstable();
    declared == described
}

fn publishes(document: &Node) -> bool {
    services(document)
        .iter()
        .any(|(_, service)| !ports(service).is_empty())
}

/// A database server publishes no port, so its test reaches a port that the service exposes.
fn test_complete(test: &HealthTest, kind: Kind, document: &Node) -> bool {
    let port = test.port.to_string();
    let published = services(document)
        .iter()
        .find(|(name, _)| *name == test.service)
        .is_some_and(|(_, service)| match kind {
            Kind::Application => ports(service)
                .iter()
                .any(|entry| entry.get("target").and_then(Node::text) == Some(port.as_str())),
            Kind::Database => match service.get("expose") {
                Some(Node::List(exposed)) => exposed
                    .iter()
                    .any(|entry| entry.text() == Some(port.as_str())),
                _ => false,
            },
        });
    let answer = match test.reach {
        Reach::Http => {
            test.path
                .as_deref()
                .is_some_and(|path| path.starts_with('/'))
                && !test.statuses.is_empty()
                && test
                    .statuses
                    .iter()
                    .all(|status| (100..=599).contains(status))
                && test.body.as_deref().is_none_or(|body| !body.is_empty())
        }
        Reach::Tcp => test.path.is_none() && test.statuses.is_empty() && test.body.is_none(),
    };
    published && answer && (1..=LONGEST_TEST).contains(&test.limit_seconds)
}

/// The install fills a variable after the static test, which would not see it (SF-226, SF-251).
fn variable_in_fixed_value(unfilled: &Node) -> bool {
    let has_variable = |node: Option<&Node>| match node {
        Some(Node::Text(text)) => text.contains('$'),
        Some(Node::List(items)) => items
            .iter()
            .any(|item| item.text().is_some_and(|text| text.contains('$'))),
        _ => false,
    };
    services(unfilled).iter().any(|(_, service)| {
        ["image", "command", "entrypoint", "hostname"]
            .into_iter()
            .any(|key| has_variable(service.get(key)))
            || ports(service).iter().any(|port| {
                has_variable(port.get("published")) || has_variable(port.get("host_ip"))
            })
    })
}

fn streams_published(anima: &Anima, document: &Node) -> bool {
    let published: Vec<(String, Protocol)> = services(document)
        .iter()
        .flat_map(|(_, service)| ports(service))
        .filter_map(|port| {
            let target = port.get("target").and_then(Node::text)?.to_owned();
            let protocol = match port.get("protocol").and_then(Node::text) {
                Some("udp") => Protocol::Udp,
                _ => Protocol::Tcp,
            };
            Some((target, protocol))
        })
        .collect();
    anima.streams.iter().all(|stream| {
        !stream.protocols.is_empty()
            && stream
                .protocols
                .iter()
                .all(|protocol| published.contains(&(stream.port.to_string(), *protocol)))
    })
}

fn written(anima: &Anima, unfilled: &Node) -> Vec<Code> {
    let mut codes = Vec::new();
    if variable_in_fixed_value(unfilled) {
        codes.push(Code::VariableNotPermitted);
    }
    if example::secret_in_file(services(unfilled)) {
        codes.push(Code::SecretInFile);
    }
    codes.extend(
        privileges::check(
            services(unfilled),
            &anima.exceptions,
            anima.origin.is_some(),
        )
        .into_iter()
        .map(Code::PrivilegeNotPermitted),
    );
    codes
}

/// The findings in a file that the rules of a Compose file passed.
fn of_the_document(anima: &Anima, document: &Node, unfilled: &Node) -> Vec<Code> {
    let mut codes = written(anima, unfilled);
    codes.extend(images(anima, document));
    let failed = [
        (
            !volumes_described(anima, document),
            Code::VolumeNotDescribed,
        ),
        (
            !streams_published(anima, document),
            Code::StreamNotPublished,
        ),
        (publishes_anima_port(document), Code::AnimaPortPublished),
        (
            anima.kind == Kind::Database && publishes(document),
            Code::DatabasePortPublished,
        ),
        (
            !test_complete(&anima.test, anima.kind, document),
            Code::TestNotComplete,
        ),
    ];
    codes.extend(
        failed
            .into_iter()
            .filter_map(|(failed, code)| failed.then_some(code)),
    );
    codes
}

/// The static test of one Compose file of a recipe; `graphics` is the setting "Graphics
/// processors" that the file is for (`compose.yaml`: off; a GPU form: on).
pub(crate) fn check(anima: &Anima, compose: &str, environment: &str, graphics: bool) -> Checked {
    let mut codes: Vec<Code> = anima
        .marks
        .iter()
        .filter(|mark| !matches!(mark, Mark::NetworkPort { .. }))
        .map(|mark| Code::MarkNotPermitted(mark.clone()))
        .collect();
    let marked = marked_ports(&anima.marks);
    let settings = Settings {
        open_to_network: !marked.is_empty(),
        label_prefixes: Vec::new(),
        graphics_processors: graphics,
    };
    let (document, unfilled) = match compose_rules::check(compose, environment, &settings) {
        Ok(checked) => (checked.document, checked.unfilled),
        Err(refusal) => {
            codes.push(Code::ComposeRefused(refusal));
            return Checked {
                codes,
                passed: false,
                services: Vec::new(),
                published: Vec::new(),
                used: Vec::new(),
            };
        }
    };
    if settings.open_to_network {
        let closed = Settings {
            graphics_processors: graphics,
            ..Settings::default()
        };
        if compose_rules::check(compose, environment, &closed).is_ok() {
            codes.push(Code::MarkNotNeeded);
        }
        if open_ports(&document) != marked {
            codes.push(Code::MarkNotMatched);
        }
    }
    codes.extend(of_the_document(anima, &document, &unfilled));
    Checked {
        codes,
        passed: true,
        services: services(&document)
            .iter()
            .map(|(name, _)| name.clone())
            .collect(),
        published: published(&document),
        used: used(&document),
    }
}
