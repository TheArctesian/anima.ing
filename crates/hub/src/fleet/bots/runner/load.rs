//! Whether the hub is small, so that a run on it needs the confirmation `hubLoad` (THR-290).
//!
//! A run on the hub uses the processor and the memory of the hub, which also runs the database
//! and the hub program. The size of a small hub is a parameter, [`SmallHub`]. Its value
//! [`SmallHub::PLACEHOLDER`] is a placeholder: no run of an agent program on a hub was measured,
//! and TH204 must measure the processor and the memory that one run of each program with its
//! workers needs on a hosted hub, then set the value (R-NEW-codev6e: "TH204 measures it").
//! The hub reads its own size once at start ([`measure`]); the rule itself is pure.

/// The processors and the memory that the hub may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HubSize {
    pub processors: u32,
    pub memory_mib: u64,
}

/// Below either value the hub is small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmallHub {
    pub processors: u32,
    pub memory_mib: u64,
}

impl SmallHub {
    /// A placeholder until TH204 measures a run (see the module text): 4 processors and 8 GiB.
    pub const PLACEHOLDER: Self = Self {
        processors: 4,
        memory_mib: 8 * 1024,
    };

    /// Whether a hub of `size` is small. A size that the hub could not read counts as small, so
    /// the person is asked rather than not.
    #[must_use]
    pub const fn holds(self, size: Option<HubSize>) -> bool {
        match size {
            Some(size) => size.processors < self.processors || size.memory_mib < self.memory_mib,
            None => true,
        }
    }
}

/// What the schema knows of the size of the hub: whether it is small. Registered as schema data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HubLoad {
    pub small: bool,
}

/// The memory limit of the control group of the hub (cgroup v2 `memory.max`), in MiB. `None`
/// for `max` (no limit) and for text that is not a whole number of bytes.
#[must_use]
pub fn cgroup_limit_mib(text: &str) -> Option<u64> {
    text.trim()
        .parse::<u64>()
        .ok()
        .map(|bytes| bytes / (1024 * 1024))
}

/// `MemTotal` of `/proc/meminfo`, in MiB.
#[must_use]
pub fn mem_total_mib(text: &str) -> Option<u64> {
    let rest = text
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?;
    let mut words = rest.split_whitespace();
    let kib = words.next()?.parse::<u64>().ok()?;
    (words.next() == Some("kB") && words.next().is_none()).then_some(kib / 1024)
}

/// The size of the hub: the processors that it may use, and the smaller of the memory of the
/// machine and the limit of its control group. `None` when either cannot be read (not Linux).
#[must_use]
pub fn measure() -> Option<HubSize> {
    let processors = u32::try_from(std::thread::available_parallelism().ok()?.get()).ok()?;
    let total = mem_total_mib(&std::fs::read_to_string("/proc/meminfo").ok()?)?;
    let limit = std::fs::read_to_string("/sys/fs/cgroup/memory.max")
        .ok()
        .and_then(|text| cgroup_limit_mib(&text));
    Some(HubSize {
        processors,
        memory_mib: limit.map_or(total, |limit| limit.min(total)),
    })
}
