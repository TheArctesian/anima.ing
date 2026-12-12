use std::collections::BTreeMap;

use crate::work::containers::model::ContainerId;

use super::{User, Volume, VolumeConsumer, using};

pub(super) fn correlate(volumes: &mut [Volume], users: &[User]) {
    let identified = identified_users(users);
    for volume in volumes {
        volume.containers = using(users, |user| User::lists(&user.mounts, &volume.name));
        volume.observed_consumers = identified
            .iter()
            .filter_map(|(&id, user)| {
                user.filter(|user| User::lists(&user.mounts, &volume.name))
                    .map(|user| VolumeConsumer {
                        container_id: id.to_owned(),
                        name: user.name(),
                    })
            })
            .collect();
    }
}

/// Index the same rows that reported the mounts. Conflicting duplicates cannot identify a consumer.
fn identified_users(users: &[User]) -> BTreeMap<&str, Option<&User>> {
    let mut identified = BTreeMap::new();
    for user in users {
        let Some(id) = user
            .id
            .as_deref()
            .filter(|id| id.len() == 64 && ContainerId::parse(id).is_ok())
        else {
            continue;
        };
        identified
            .entry(id)
            .and_modify(|seen: &mut Option<&User>| {
                if seen.is_some_and(|row| row != user) {
                    *seen = None;
                }
            })
            .or_insert(Some(user));
    }
    identified
}
