//! Sizes: the partitions of a new drive, and what two drives of different sizes can hold.

const MIB: u64 = 1024 * 1024;
/// Where the system partition begins, as the installer makes it. The boot partition is before it.
pub const SYSTEM_START_MIB: u64 = 1025;
/// Room for the second table at the end, also on a drive with sectors of 4096 bytes.
const TABLE_END: u64 = 5 * 4096;

/// The size of the system partition on a new drive, or `None` when the drive cannot hold
/// `at_least` bytes. One percent stays free, so that a replacement may be a little smaller.
pub fn system_mib(drive: u64, at_least: u64) -> Option<u64> {
    let largest = (drive.checked_sub(TABLE_END)? / MIB)
        .checked_sub(SYSTEM_START_MIB)
        .filter(|size| *size > 0)?;
    let needed = at_least.div_ceil(MIB);
    let usual = largest.saturating_sub(drive / 100 / MIB);
    (needed <= largest).then(|| usual.max(needed))
}

pub fn bytes(mib: u64) -> u64 {
    mib.saturating_mul(MIB)
}

/// What two members hold together: as much as the smaller one. The rest of the larger is unused.
#[derive(Debug, PartialEq, Eq)]
pub struct Pair {
    pub usable: u64,
    pub unused: u64,
}

pub fn pair(one: u64, two: u64) -> Pair {
    Pair {
        usable: one.min(two),
        unused: one.abs_diff(two),
    }
}

/// The stored bytes and a tenth more must fit.
pub fn fits(used: u64, usable: u64) -> bool {
    used.checked_add(used.div_ceil(10))
        .is_some_and(|needed| needed <= usable)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * MIB;

    #[test]
    fn a_new_drive_keeps_one_percent_free_unless_it_replaces_an_equal_one() {
        let drive = 500 * GIB;
        let usual = system_mib(drive, 0).expect("a partition");
        assert_eq!(usual, 500 * 1024 - 1 - 1025 - 5 * 1024);
        // The installer gives the first drive everything, so an equal drive must do that too.
        let installed = bytes(500 * 1024 - 1 - 1025);
        assert_eq!(system_mib(drive, installed).map(bytes), Some(installed));
        assert_eq!(system_mib(drive, installed + 1), None);
    }

    #[test]
    fn a_drive_without_room_for_a_system_has_no_partition() {
        for drive in [0, TABLE_END, 1025 * MIB, 1025 * MIB + TABLE_END] {
            assert_eq!(system_mib(drive, 0), None);
        }
    }

    #[test]
    fn two_sizes_hold_as_much_as_the_smaller_drive() {
        let expected = Pair {
            usable: 100,
            unused: 150,
        };
        assert_eq!(pair(100, 250), expected);
        assert_eq!(pair(250, 100), expected);
    }

    #[test]
    fn the_used_space_and_a_tenth_must_fit() {
        assert!(fits(100, 110));
        assert!(!fits(100, 109));
        assert!(!fits(101, 111));
        assert!(!fits(u64::MAX, u64::MAX));
    }
}
