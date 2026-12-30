//! The memory of the machine, and the most memory that a container used.

use std::{fs, path::Path};

/// `text` is `/proc/meminfo`.
pub(crate) fn of_the_machine(text: &str) -> Option<u64> {
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?;
    let kilobytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kilobytes.checked_mul(1024)
}

/// The kernel keeps the peak, so no short peak is missed between two looks.
pub(crate) fn peak(groups: &Path, container: &str) -> Option<u64> {
    [
        format!("system.slice/docker-{container}.scope/memory.peak"),
        format!("docker/{container}/memory.peak"),
    ]
    .into_iter()
    .find_map(|path| fs::read_to_string(groups.join(path)).ok())
    .and_then(|text| text.trim().parse().ok())
}

#[cfg(test)]
mod tests {
    use super::of_the_machine;

    #[test]
    fn the_memory_of_the_machine_is_read_in_bytes() {
        let text = "MemFree:  1 kB\nMemTotal:       16384 kB\n";
        assert_eq!(of_the_machine(text), Some(16_777_216));
        assert_eq!(of_the_machine("MemFree: 1 kB\n"), None);
    }
}
