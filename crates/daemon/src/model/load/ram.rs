//! Bound both engine choices by the daemon's enclosing cgroup limits. Account for
//! reclaimable inactive file cache when planning a new worker under memory.max.
use std::{fs, path::Path};

pub(super) struct Ram {
    pub total: u64,
    pub available: u64,
}

impl Ram {
    fn constrain(&mut self, limit: u64, current: u64, inactive: u64) {
        self.total = self.total.min(limit);
        let used = current.saturating_sub(inactive);
        self.available = self.available.min(limit.saturating_sub(used));
    }

    fn group(&mut self, dir: &Path) -> Option<()> {
        let limit = match fs::read_to_string(dir.join("memory.max")) {
            Ok(text) if text.trim() == "max" => return Some(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(()),
            Ok(text) => text.trim().parse().ok()?,
            Err(_) => return None,
        };
        let current = fs::read_to_string(dir.join("memory.current"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let inactive = fs::read_to_string(dir.join("memory.stat"))
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("inactive_file ")?.parse().ok())
            })
            .unwrap_or_default();
        self.constrain(limit, current, inactive);
        Some(())
    }
}

pub(super) fn read() -> Option<Ram> {
    let memory = daemon_core::readings::linux::memory(&fs::read("/proc/meminfo").ok()?)?;
    let mut ram = Ram {
        total: memory.total_bytes,
        available: memory.total_bytes.saturating_sub(memory.used_bytes),
    };
    if let Some(group) = crate::model::tree::linux::own_cgroup() {
        for dir in group
            .ancestors()
            .take_while(|p| *p != Path::new("/sys/fs/cgroup"))
        {
            ram.group(dir)?;
        }
    }
    Some(ram)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_of_parent_and_child_apply_together() {
        let mut ram = Ram {
            total: 93,
            available: 70,
        };
        ram.constrain(18, 12, 8);
        assert_eq!((ram.total, ram.available), (18, 14));
        ram.constrain(32, 27, 0);
        assert_eq!((ram.total, ram.available), (18, 5));
        ram.constrain(5, 6, 0);
        assert_eq!((ram.total, ram.available), (5, 0));
    }
}
