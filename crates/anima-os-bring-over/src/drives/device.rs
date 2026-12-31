//! What only the device of a drive can tell.
use std::{
    fs::{self, File},
    io::Read as _,
    path::Path,
};

use rustix::fs::{Mode, OFlags, open};

const BLOCK: usize = 4096;

/// Whether the device still gives bytes. The kernel can know the bytes of a drive that is gone, so
/// this read passes its memory by.
#[must_use]
pub fn answers(device: &str) -> bool {
    let flags = OFlags::RDONLY | OFlags::DIRECT | OFlags::CLOEXEC;
    open(device, flags, Mode::empty()).is_ok_and(|open| gives_bytes(open.into()))
}

fn gives_bytes(mut open: File) -> bool {
    // Such a read needs a place in memory at the start of a block.
    let mut memory = vec![0_u8; 2 * BLOCK];
    let start = memory.as_ptr().align_offset(BLOCK);
    let block = start.checked_add(BLOCK).map(|end| start..end);
    let block = block.and_then(|block| memory.get_mut(block));
    block.is_some_and(|block| open.read(block).is_ok_and(|count| count > 0))
}

/// The loop device that another run of this program has in front of `device`. `blocks` is
/// `/sys/block`.
pub(super) fn loop_of(blocks: &Path, device: &str) -> Option<String> {
    fs::read_dir(blocks).ok()?.flatten().find_map(|entry| {
        let name = entry.file_name().into_string().ok()?;
        let is = |file: &str, text: &str| {
            let found = fs::read_to_string(entry.path().join(file));
            found.is_ok_and(|found| found.trim_end() == text)
        };
        let ours = name.starts_with("loop")
            && is("loop/backing_file", device)
            && is("ro", "1")
            && is("loop/offset", "0")
            && is("loop/sizelimit", "0");
        ours.then(|| format!("/dev/{name}"))
    })
}

#[cfg(test)]
mod tests {
    use rustix::io::Errno;

    use super::*;

    #[test]
    fn a_device_that_is_gone_does_not_answer() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("drive");
        fs::write(&path, vec![0; 2 * BLOCK]).unwrap();
        let device = path.to_str().unwrap();
        // Not each file system can read past the memory of the kernel, and then it refuses to open.
        let direct = OFlags::RDONLY | OFlags::DIRECT;
        let can_read = match open(device, direct, Mode::empty()) {
            Ok(_) => true,
            Err(Errno::INVAL) => false,
            Err(other) => panic!("{other}"),
        };
        assert_eq!(answers(device), can_read);
        fs::remove_file(&path).unwrap();
        assert!(!answers(device));
    }

    #[test]
    fn a_device_answers_only_with_bytes() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("drive");
        fs::write(&path, vec![0; 2 * BLOCK]).unwrap();
        assert!(gives_bytes(File::open(&path).unwrap()));
        fs::write(&path, "").unwrap();
        assert!(!gives_bytes(File::open(&path).unwrap()));
        // It opens, and each read of it is an error.
        assert!(!gives_bytes(File::open(folder.path()).unwrap()));
    }

    #[test]
    fn bytes_that_only_the_kernel_knows_are_no_answer() {
        // The kernel makes these bytes itself, so it refuses each read past its memory.
        let made = "/proc/self/stat";
        assert!(gives_bytes(File::open(made).unwrap()));
        assert!(!answers(made));
    }

    #[test]
    fn only_a_closed_loop_over_the_whole_drive_is_used_again() {
        let folder = tempfile::tempdir().unwrap();
        let add = |name: &str, files: [&str; 4]| {
            let names = ["loop/backing_file", "ro", "loop/offset", "loop/sizelimit"];
            fs::create_dir_all(folder.path().join(name).join("loop")).unwrap();
            for (file, text) in names.iter().zip(files) {
                fs::write(folder.path().join(name).join(file), format!("{text}\n")).unwrap();
            }
        };
        add("loop0", ["/dev/sdc", "1", "0", "0"]);
        add("loop1", ["/dev/sdb", "0", "0", "0"]);
        add("loop2", ["/dev/sdb", "1", "512", "0"]);
        add("loop3", ["/dev/sdb", "1", "0", "512"]);
        fs::create_dir(folder.path().join("sda")).unwrap();
        assert_eq!(loop_of(folder.path(), "/dev/sdb"), None);
        add("loop4", ["/dev/sdb", "1", "0", "0"]);
        assert_eq!(
            loop_of(folder.path(), "/dev/sdb"),
            Some("/dev/loop4".into())
        );
    }
}
