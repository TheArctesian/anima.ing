//! Which jobs have a record.
use std::{collections::BTreeSet, path::Path};

use uuid::Uuid;

use crate::{Error, Result};

/// The jobs that have a record in the folder.
pub(super) fn all(folder: &Path) -> Result<BTreeSet<Uuid>> {
    in_two_looks(|| look(folder))
}

fn look(folder: &Path) -> Result<BTreeSet<Uuid>> {
    let mut ids = BTreeSet::new();
    for entry in std::fs::read_dir(folder).map_err(Error::at_records)? {
        let name = entry.map_err(Error::at_records)?.file_name();
        let id = name.to_str().and_then(|name| name.strip_suffix(".json"));
        ids.extend(id.and_then(|id| Uuid::parse_str(id).ok()));
    }
    Ok(ids)
}

/// One look can miss a record that is replaced at the same time: Btrfs puts it at the end of the
/// folder, where a look that began before does not go.
fn in_two_looks(look: impl Fn() -> Result<BTreeSet<Uuid>>) -> Result<BTreeSet<Uuid>> {
    let mut ids = look()?;
    ids.append(&mut look()?);
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn a_record_that_one_look_misses_is_found() {
        let id = Uuid::from_u128(7);
        for missed in 0..2 {
            let looks = Cell::new(0);
            let look = || {
                Ok(BTreeSet::from_iter(
                    (looks.replace(looks.get() + 1) != missed).then_some(id),
                ))
            };
            assert_eq!(in_two_looks(look), Ok(BTreeSet::from([id])));
        }
    }
}
