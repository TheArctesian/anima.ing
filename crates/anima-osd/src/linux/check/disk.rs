use super::{
    super::status::bounded_text,
    Finding,
    finding::{GIB, gibibytes},
};

const STORAGE: &str = "/persist";
/// The free space that `anima-os-execution` always keeps: below it, no new workspace starts.
const RESERVE: u64 = 32 * GIB;

struct Storage {
    read_only: bool,
    free: u64,
    total: u64,
}

pub fn check() -> Finding {
    judge(read().as_ref())
}

fn read() -> Option<Storage> {
    let read_only = mounted_read_only(&bounded_text("/proc/self/mounts", 262_144)?)?;
    let capacity = nix::sys::statvfs::statvfs(STORAGE).ok()?;
    let bytes = |blocks: u64| blocks.checked_mul(capacity.fragment_size());
    Some(Storage {
        read_only,
        free: bytes(capacity.blocks_available())?,
        total: bytes(capacity.blocks())?,
    })
}

/// `None` when the storage is not mounted.
fn mounted_read_only(mounts: &str) -> Option<bool> {
    let options = mounts
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .rfind(|fields| fields.get(1) == Some(&STORAGE))?
        .get(3)
        .copied()?;
    Some(options.split(',').any(|option| option == "ro"))
}

fn judge(storage: Option<&Storage>) -> Finding {
    let Some(storage) = storage else {
        return Finding::unchecked("The storage of this computer could not be read.");
    };
    let (free, total) = (gibibytes(storage.free), gibibytes(storage.total));
    if storage.read_only {
        Finding::problem(
            "The storage accepts no changes, which often means a disk fault. Copy your important files to another device, then restart this computer.",
        )
    } else if storage.free < RESERVE {
        Finding::problem(format!(
            "Only {free} of {total} is free, and new agent workspaces need more than 32 GiB. Remove workloads or files that you do not need."
        ))
    } else {
        Finding::ok(format!("{free} of {total} is free."))
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, GIB, Storage, judge, mounted_read_only};

    fn storage(read_only: bool, free: u64) -> Storage {
        Storage {
            read_only,
            free: free * GIB,
            total: 500 * GIB,
        }
    }

    #[test]
    fn low_or_read_only_storage_is_a_problem() {
        assert_eq!(judge(Some(&storage(false, 32))).state, State::Ok);
        assert_eq!(judge(Some(&storage(false, 31))).state, State::Problem);
        assert_eq!(judge(Some(&storage(true, 400))).state, State::Problem);
        assert_eq!(judge(None).state, State::CouldNotCheck);
    }

    #[test]
    fn the_last_mount_of_the_storage_counts_and_a_missing_mount_is_unknown() {
        let writable =
            "/dev/sda2 / btrfs ro,relatime 0 0\n/dev/sda2 /persist btrfs rw,errors=ro 0 0\n";
        assert_eq!(mounted_read_only(writable), Some(false));
        let remounted = format!("{writable}/dev/sda2 /persist btrfs ro,relatime 0 0\n");
        assert_eq!(mounted_read_only(&remounted), Some(true));
        assert_eq!(mounted_read_only("/dev/sda2 / btrfs rw 0 0\n"), None);
    }
}
