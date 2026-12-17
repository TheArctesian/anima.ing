//! Only the two private provider mounts use this marker. Keep it after
//! expiry so the runner cannot fall back to a different local identity.
use std::{
    fs::{self, File},
    io,
    os::unix::fs::MetadataExt,
    path::Path,
    time::{Duration, SystemTime},
};

use daemon_core::wire::MAX_SIGN_IN_BYTES;
use tempfile::NamedTempFile;

use super::invalid;

const MARKER: &str = ".anima-shared";
const LIFETIME: Duration = Duration::from_hours(8);

pub(super) fn lock(directory: &Path) -> io::Result<File> {
    let handle = File::open(directory)?;
    handle.try_lock().map_err(|_| invalid())?;
    Ok(handle)
}

fn private(path: &Path, owner: u32) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file()
        || meta.uid() != owner
        || meta.mode() & 0o077 != 0
        || meta.nlink() != 1
        || !(1..=MAX_SIGN_IN_BYTES as u64).contains(&meta.len())
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn install(directory: &Path, file: &str, candidate: &Path) -> io::Result<()> {
    private(candidate, directory.metadata()?.uid())?;
    let marker = NamedTempFile::new_in(directory)?;
    fs::rename(candidate, directory.join(file))?;
    if marker.persist(directory.join(MARKER)).is_err() {
        fs::remove_file(directory.join(file))?;
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn active(directory: &Path, file: &str, now: SystemTime) -> io::Result<bool> {
    let path = directory.join(file);
    let meta = match directory.join(MARKER).symlink_metadata() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return match path.symlink_metadata() {
                Err(missing) if missing.kind() == io::ErrorKind::NotFound => Ok(false),
                _ => Err(invalid()),
            };
        }
        result => result?,
    };
    if !meta.is_file() || meta.nlink() != 1 || meta.len() != 0 {
        return Err(invalid());
    }
    if !now
        .duration_since(meta.modified()?)
        .is_ok_and(|age| age < LIFETIME)
    {
        // Unlink only the fixed entry inside the locked tmpfs, never a symlink target.
        if path.symlink_metadata().is_ok_and(|entry| entry.is_file()) {
            fs::remove_file(path)?;
        }
        return Err(invalid());
    }
    private(&path, directory.metadata()?.uid())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write as _, os::unix::fs::symlink};

    #[test]
    fn renewal_expiry_and_private_profile_isolation() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path();
        let _guard = lock(dir).unwrap();
        assert!(lock(dir).is_err());
        let name = "auth.json";
        assert!(!active(dir, name, SystemTime::now()).unwrap());
        for text in ["first", "renewed"] {
            let mut staged = NamedTempFile::new_in(dir).unwrap();
            staged.write_all(text.as_bytes()).unwrap();
            install(dir, name, staged.path()).unwrap();
            assert!(active(dir, name, SystemTime::now()).unwrap());
        }
        let bad = dir.join("alias");
        symlink(dir.join(name), &bad).unwrap();
        assert!(install(dir, name, &bad).is_err());
        assert_eq!(fs::read_to_string(dir.join(name)).unwrap(), "renewed");
        let expires = dir.join(MARKER).metadata().unwrap().modified().unwrap() + LIFETIME;
        assert!(active(dir, name, expires).is_err());
        assert!(!dir.join(name).exists());
        assert!(active(dir, name, SystemTime::now()).is_err());
        let personal = NamedTempFile::new().unwrap();
        symlink(personal.path(), dir.join(name)).unwrap();
        assert!(active(dir, name, expires).is_err());
        assert!(personal.path().exists());
    }
}
