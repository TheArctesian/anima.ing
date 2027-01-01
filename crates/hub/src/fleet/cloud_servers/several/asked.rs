//! What a person confirmed, as the hub keeps it. Pure.

use std::collections::HashSet;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::fleet::cloud_servers::{
    Error,
    ending::Ending,
    making::checked_name,
    model::is_name,
    providers::{Order, Size},
};

/// The hub makes no more in a minute.
pub(in crate::fleet::cloud_servers) const MOST: usize = 10;

/// How long the ID of a plan makes a new order: a price is not old then.
const FRESH: TimeDelta = TimeDelta::hours(1);

/// The servers of one order: the same kind and the same end for each name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::fleet::cloud_servers) struct Asked {
    pub names: Vec<String>,
    location: String,
    server_type: String,
    image: String,
    ssh_keys: Vec<String>,
    /// The cores, the memory in MB and the disk in GB, only for a provider that is sized by hand.
    size: Option<(u32, u32, u32)>,
    after_hours: Option<i32>,
    idle_minutes: Option<i32>,
}

impl Asked {
    /// `kind` is an order with no name.
    ///
    /// # Errors
    /// No name, too many, one twice, one that is no host name, or an end that does not fit.
    pub fn new(names: Vec<String>, kind: Order, ending: Ending) -> Result<Self, Error> {
        let ending = ending.checked()?;
        checked_count(names.len(), "names")?;
        names.iter().try_for_each(|name| checked_name(name))?;
        if names.iter().collect::<HashSet<_>>().len() < names.len() {
            return Err(Error::Input {
                field: "names",
                message: "Give each server a different name.",
            });
        }
        Ok(Self {
            names,
            location: kind.location,
            server_type: kind.server_type,
            image: kind.image,
            ssh_keys: kind.ssh_keys,
            size: (kind.size).map(|size| (size.cores, size.memory_mb, size.disk_gb)),
            after_hours: ending.after_hours,
            idle_minutes: ending.idle_minutes,
        })
    }

    /// The order of the one server `name`.
    pub fn order(&self, name: &str) -> Order {
        Order {
            name: name.to_owned(),
            location: self.location.clone(),
            server_type: self.server_type.clone(),
            image: self.image.clone(),
            ssh_keys: self.ssh_keys.clone(),
            size: self.size.map(|(cores, memory_mb, disk_gb)| Size {
                cores,
                memory_mb,
                disk_gb,
            }),
        }
    }

    pub const fn ending(&self) -> Ending {
        Ending {
            after_hours: self.after_hours,
            idle_minutes: self.idle_minutes,
        }
    }
}

pub(super) fn checked_count(count: usize, field: &'static str) -> Result<usize, Error> {
    if (1..=MOST).contains(&count) {
        return Ok(count);
    }
    Err(Error::Input {
        field,
        message: "Order 1 to 10 servers at a time.",
    })
}

/// `count` names from `base` with the lowest numbers that are not `taken`; `base` itself for one
/// server when it is free.
pub(super) fn names(
    base: &str,
    count: usize,
    taken: &HashSet<String>,
) -> Result<Vec<String>, Error> {
    checked_name(base)?;
    if count == 1 && !taken.contains(base) {
        return Ok(vec![base.to_owned()]);
    }
    let numbered = (1_u32..).map(|number| format!("{base}-{number}"));
    let names: Vec<String> = numbered
        .filter(|name| !taken.contains(name))
        .take(count)
        .collect();
    if names.iter().all(|name| is_name(name)) {
        return Ok(names);
    }
    Err(Error::Input {
        field: "name",
        message: "Use a shorter name, so that a number fits after it.",
    })
}

/// The ID of a plan that is made at `now`.
pub(super) fn plan_id(now: DateTime<Utc>) -> Uuid {
    let seconds = u64::try_from(now.timestamp()).unwrap_or_default();
    let time = uuid::Timestamp::from_unix(uuid::NoContext, seconds, now.timestamp_subsec_nanos());
    Uuid::new_v7(time)
}

/// Whether `id` is of a plan of the last hour.
pub(super) fn is_fresh(id: Uuid, now: DateTime<Utc>) -> bool {
    let made = (id.get_version_num() == 7)
        .then(|| id.get_timestamp())
        .flatten()
        .and_then(|time| i64::try_from(time.to_unix().0).ok())
        .and_then(|seconds| DateTime::from_timestamp(seconds, 0));
    made.is_some_and(|made| (now - made).abs() <= FRESH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cvm_034_names_take_the_lowest_free_numbers() {
        let taken = HashSet::from(["web-2".to_owned(), "db".to_owned()]);
        assert_eq!(
            names("web", 3, &taken).unwrap(),
            ["web-1", "web-3", "web-4"]
        );
        assert_eq!(names("web", 1, &taken).unwrap(), ["web"]);
        assert_eq!(names("db", 1, &taken).unwrap(), ["db-1"]);
        assert!(names("Web", 2, &taken).is_err());
        assert!(names(&"a".repeat(62), 2, &taken).is_err());
    }

    #[test]
    fn cvm_034_the_id_of_a_plan_is_good_for_an_hour() {
        let now = DateTime::from_timestamp(1_900_000_000, 0).unwrap();
        let id = plan_id(now);
        assert!(is_fresh(id, now + TimeDelta::minutes(60)));
        assert!(!is_fresh(id, now + TimeDelta::minutes(61)));
        assert!(!is_fresh(Uuid::nil(), now));
    }
}
