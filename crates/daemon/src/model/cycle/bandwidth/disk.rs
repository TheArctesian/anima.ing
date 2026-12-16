//! Linux task-level I/O counters distinguish physical reads from page-cache hits.
//! Only our anonymous eight MiB test file gets `POSIX_FADV_DONTNEED`.
use super::{LIMIT, rate};
use crate::model::folders;
use rustix::fs::{Advice, fadvise};
use std::io::{Read as _, Seek as _, Write as _};
use std::path::Path;
use std::time::Instant;

const SIZE: usize = 8 << 20;
const CHUNK: usize = 256 << 10;

fn pressure(text: &str) -> Option<f32> {
    let avg = text
        .lines()
        .find_map(|line| line.strip_prefix("some avg10="))?;
    avg.split_ascii_whitespace().next()?.parse().ok()
}

pub(super) fn quiet() -> Option<()> {
    for (name, ceiling) in [("io", 1.0), ("memory", 1.0), ("cpu", 5.0)] {
        let status = std::fs::read_to_string(format!("/proc/pressure/{name}")).ok()?;
        if !(0.0..ceiling).contains(&pressure(&status)?) {
            return None;
        }
    }
    Some(())
}

fn physical_reads() -> Option<u64> {
    std::fs::read_to_string("/proc/thread-self/io")
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("read_bytes: "))?
        .parse()
        .ok()
}

fn proof(before: u64, after: u64) -> Option<u64> {
    let bytes = after.checked_sub(before)?;
    (SIZE as u64..=2 * SIZE as u64)
        .contains(&bytes)
        .then_some(bytes)
}

pub(super) fn read(start: Instant, path: &Path, reserve: u64) -> Option<(u64, u64)> {
    if start.elapsed() >= LIMIT
        || !path.symlink_metadata().ok()?.is_dir()
        || folders::free_bytes(path).ok()? < reserve.checked_add(SIZE as u64)?
    {
        return None;
    }
    let mut file = tempfile::tempfile_in(path).ok()?;
    let mut block = vec![0; CHUNK];
    getrandom::fill(&mut block).ok()?;
    for _ in 0..SIZE / CHUNK {
        if start.elapsed() >= LIMIT {
            return None;
        }
        file.write_all(&block).ok()?;
    }
    file.sync_data().ok()?;
    fadvise(&file, 0, None, Advice::DontNeed).ok()?;
    file.rewind().ok()?;
    quiet()?;
    let before = physical_reads()?;
    let then = Instant::now();
    for _ in 0..SIZE / CHUNK {
        if start.elapsed() >= LIMIT {
            return None;
        }
        file.read_exact(&mut block).ok()?;
    }
    let bytes = rate(SIZE as u64, then.elapsed())?;
    let physical = proof(before, physical_reads()?)?;
    quiet()?;
    Some((bytes, physical))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_cache_hit_or_counter_reset_cannot_be_a_disk_result() {
        assert_eq!(proof(8, 0), None);
        assert_eq!(proof(1024, 1024), None);
        assert_eq!(proof(0, 7 << 20), None);
        assert_eq!(proof(9, 9 + (8 << 20)), Some(8 << 20));
        assert_eq!(pressure("some avg10=0.25 avg60=1.0"), Some(0.25));
        assert_eq!(pressure("full avg10=1.0"), None);
    }

    #[test]
    fn no_disk_test_with_insufficient_reserve() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(read(Instant::now(), root.path(), u64::MAX), None);
        assert_eq!(root.path().read_dir().unwrap().count(), 0);
    }
}
