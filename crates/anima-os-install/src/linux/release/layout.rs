//! Compare the devices that would be released, including nested mounts.
//! Never use paths from the client as arguments to a release command.
use super::Disk;

pub(super) fn unchanged(live: &Disk, reviewed: &Disk) -> bool {
    live.path == reviewed.path
        && live.kind == reviewed.kind
        && live.number == reviewed.number
        && live.size == reviewed.size
        && live.uuid == reviewed.uuid
        && live.fstype == reviewed.fstype
        && live.label == reviewed.label
        && live.partlabel == reviewed.partlabel
        && live.parttype == reviewed.parttype
        && live.mountpoints == reviewed.mountpoints
        && live.children.len() == reviewed.children.len()
        && live
            .children
            .iter()
            .zip(&reviewed.children)
            .all(|(a, b)| unchanged(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn changed_usage_of_a_partition_requires_another_review() {
        let live: Disk = serde_json::from_value(json!({
            "type":"disk","path":"/dev/sda","children":[
                {"type":"part","path":"/dev/sda1","uuid":"current","mountpoints":["/media/data"]}
            ]
        }))
        .expect("mounted partition");
        let mut before = live.clone();
        before.children[0].mountpoints = None;
        assert!(!unchanged(&live, &before));
        before.clone_from(&live);
        before.children[0].uuid = Some("previous".into());
        assert!(!unchanged(&live, &before));
    }
}
