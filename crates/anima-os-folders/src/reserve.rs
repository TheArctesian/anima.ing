//! Space that folders may never promise, because they share the drive with the system.
const GIB: u64 = 1 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    pub total: u64,
    pub free: u64,
}

impl Space {
    /// A tenth of the drive, at least 5 GiB and at most 50 GiB.
    pub fn reserve(self) -> u64 {
        (self.total / 10).clamp(5 * GIB, 50 * GIB)
    }

    /// Whether the reserve stays free after the folders took every byte of the promise.
    pub fn keeps(self, promised: u64) -> bool {
        self.free >= self.reserve().saturating_add(promised)
    }
}

#[cfg(test)]
mod tests {
    use super::{GIB, Space};

    #[test]
    fn the_reserve_follows_the_drive_within_its_bounds() {
        let reserve = |gib| {
            let (total, free) = (gib * GIB, 0);
            Space { total, free }.reserve() / GIB
        };
        assert_eq!([reserve(20), reserve(200), reserve(4000)], [5, 20, 50]);
    }

    #[test]
    fn a_promise_never_takes_the_reserve() {
        let (total, free) = (200 * GIB, 100 * GIB);
        let space = Space { total, free };
        assert!(space.keeps(80 * GIB) && !space.keeps(80 * GIB + 1));
    }
}
