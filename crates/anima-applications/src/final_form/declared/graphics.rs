//! The graphics processors and the shared memory of one service in the final form (contract K10
//! Section 6.4.4, version 0.11).

use compose_rules::{Node, forms::bytes};

use super::{Formed, Unsound};
use crate::json::Json;

/// `gpus: all` as the device request that each version of Compose reads.
fn reservation() -> Json {
    let request = Json::Record(vec![
        ("driver".to_owned(), Json::text("nvidia")),
        ("count".to_owned(), Json::text("all")),
        (
            "capabilities".to_owned(),
            Json::List(vec![Json::text("gpu")]),
        ),
    ]);
    let reservations = Json::Record(vec![("devices".to_owned(), Json::List(vec![request]))]);
    let resources = Json::Record(vec![("reservations".to_owned(), reservations)]);
    Json::Record(vec![("resources".to_owned(), resources)])
}

/// Each device at the same path in the container.
fn devices(node: &Node) -> Formed {
    let each = |device: &Node| {
        device
            .text()
            .map(|path| Json::Text(format!("{path}:{path}")))
            .ok_or(Unsound)
    };
    match node {
        Node::Text(_) => Ok(Json::List(vec![each(node)?])),
        Node::List(items) => Ok(Json::List(
            items.iter().map(each).collect::<Result<_, _>>()?,
        )),
        _ => Err(Unsound),
    }
}

fn present<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    node.get(key).filter(|value| **value != Node::Null)
}

/// The groups of the machine of the devices that the service names, each once: a user of the
/// container that is not root opens a device by its group.
fn groups(named: &Node, device_groups: &[(&str, u32)]) -> Json {
    let named: Vec<&str> = match named {
        Node::List(items) => items.iter().filter_map(Node::text).collect(),
        _ => named.text().into_iter().collect(),
    };
    let mut groups: Vec<u32> = Vec::new();
    for (device, group) in device_groups {
        if named.contains(device) && !groups.contains(group) {
            groups.push(*group);
        }
    }
    Json::List(
        groups
            .into_iter()
            .map(|group| Json::Whole(group.into()))
            .collect(),
    )
}

/// The members that give the service the graphics processors, and its shared memory, which is
/// not more than `memory`, the memory limit of the service. `device_groups` are the groups of
/// the graphics devices of the machine.
pub(super) fn members(
    node: &Node,
    memory: u64,
    device_groups: &[(&str, u32)],
) -> Result<Vec<(String, Json)>, Unsound> {
    let mut members = Vec::new();
    if let Some(gpus) = present(node, "gpus") {
        if gpus.text() != Some("all") {
            return Err(Unsound);
        }
        members.push(("deploy".to_owned(), reservation()));
    }
    if let Some(found) = present(node, "devices") {
        members.push(("devices".to_owned(), devices(found)?));
        let groups = groups(found, device_groups);
        if groups != Json::List(Vec::new()) {
            members.push(("group_add".to_owned(), groups));
        }
    }
    if let Some(size) = present(node, "shm_size") {
        let size = size.text().and_then(bytes).filter(|size| *size > 0);
        members.push((
            "shm_size".to_owned(),
            Json::Whole(size.ok_or(Unsound)?.min(memory)),
        ));
    }
    Ok(members)
}
