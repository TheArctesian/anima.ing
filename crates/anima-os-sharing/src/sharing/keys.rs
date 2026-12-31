//! The directory with the passwords of Samba. A fault in Samba can leave anything in it: a pipe, a
//! link, a directory or a file without end. So nothing here waits, follows a link or reads all.
#[cfg(test)]
mod tests;

use std::{
    fs::{self, File},
    io::{self, Read as _},
    path::Path,
};

use rustix::fs::{Mode, OFlags};
use zeroize::Zeroizing;

/// 32 lines of about 100 bytes, with room.
const MAX_BYTES: u64 = 16 << 10;

/// The text of the file, when it is a file of the size that this program writes.
pub fn read(path: &Path) -> Option<Zeroizing<String>> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = File::from(rustix::fs::open(path, flags, Mode::empty()).ok()?);
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut text = Zeroizing::new(String::new());
    let length = file.take(MAX_BYTES + 1).read_to_string(&mut text).ok()?;
    (length as u64 <= MAX_BYTES).then_some(text)
}

/// Remove all that is in the directory, and nothing that a link there names. Only while Samba does
/// not run.
pub fn empty(directory: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
