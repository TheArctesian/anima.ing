use std::collections::BTreeSet;

use compose_rules::Node;
use serde::{Serialize, Serializer, ser::SerializeMap as _};

use super::{MAX_SLOTS, Port, Refusal, manifest::allowed_port};

pub(super) fn get_mut<'a>(node: &'a mut Node, key: &str) -> Option<&'a mut Node> {
    let Node::Map(entries) = node else {
        return None;
    };
    entries
        .iter_mut()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

pub(super) fn service_mut<'a>(node: &'a mut Node, name: &str) -> Option<&'a mut Node> {
    get_mut(get_mut(node, "services")?, name)
}

fn numeric(port: &Node, key: &str) -> Option<u16> {
    let value = port.get(key)?.text()?;
    let number = compose_rules::forms::whole(value)?;
    u16::try_from(number).ok().filter(|number| *number != 0)
}

pub(super) fn ports(document: &Node) -> Result<Vec<Port>, Refusal> {
    let services = document
        .get("services")
        .and_then(Node::entries)
        .ok_or(Refusal::InvalidFiles)?;
    if document.get("volumes").is_some()
        || services
            .iter()
            .any(|(_, service)| service.get("volumes").is_some())
    {
        return Err(Refusal::UnsupportedRecipe);
    }
    let mut published = BTreeSet::new();
    let mut targets = BTreeSet::new();
    let mut ports = Vec::new();
    for (name, service) in services {
        let Some(Node::List(bindings)) = service.get("ports") else {
            continue;
        };
        for entry in bindings {
            let target = numeric(entry, "target").ok_or(Refusal::UnsupportedRecipe)?;
            let port = numeric(entry, "published").ok_or(Refusal::UnsupportedRecipe)?;
            if entry.get("host_ip").and_then(Node::text) != Some("127.0.0.1")
                || !matches!(
                    entry.get("protocol").and_then(Node::text),
                    None | Some("tcp")
                )
                || !allowed_port(port)
                || !published.insert(port)
                || !targets.insert((name, target))
                || ports.len() >= MAX_SLOTS
            {
                return Err(Refusal::UnsupportedRecipe);
            }
            ports.push(Port {
                service: name.clone(),
                target,
                published: port,
            });
        }
    }
    ports.sort_unstable_by(|left, right| {
        (&left.service, left.target).cmp(&(&right.service, right.target))
    });
    Ok(ports)
}

pub(super) fn replace_port(
    document: &mut Node,
    service: &str,
    target: u16,
    published: u16,
) -> Result<(), Refusal> {
    let Some(Node::List(bindings)) =
        service_mut(document, service).and_then(|value| get_mut(value, "ports"))
    else {
        return Err(Refusal::InvalidFiles);
    };
    let found = bindings
        .iter_mut()
        .find(|node| numeric(node, "target") == Some(target))
        .and_then(|node| get_mut(node, "published"))
        .ok_or(Refusal::InvalidFiles)?;
    *found = Node::Text(published.to_string());
    Ok(())
}

// JSON is valid YAML. Preserve parsed keys, service order, and interpolation.
struct Original<'a>(&'a Node);

impl Serialize for Original<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Node::Null => serializer.serialize_none(),
            Node::Text(value) => serializer.serialize_str(value),
            Node::List(values) => serializer.collect_seq(values.iter().map(Original)),
            Node::Map(values) => {
                let mut map = serializer.serialize_map(Some(values.len()))?;
                for (key, value) in values {
                    map.serialize_entry(key, &Original(value))?;
                }
                map.end()
            }
        }
    }
}

pub(super) fn render(document: &Node) -> Result<String, Refusal> {
    serde_json::to_string_pretty(&Original(document)).map_err(|_| Refusal::InvalidFiles)
}
