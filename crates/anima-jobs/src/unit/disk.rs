//! The file system of the job folders (K10 Section 3; PRO-066): a new ext4 file system in a file of
//! root, mounted for the user of the jobs at each start of the unit. Its size is the disk limit of
//! the machine, at most three quarters of the free space, so that a job that fills it, or uses each
//! inode, fills only its own file system and never the one of the computer. The step reserves the
//! whole size on the disk at once, so that the space stays the jobs' while the unit runs (a file
//! system that copies on write, such as Btrfs, does not keep such a reserve). The unit
//! runs this step as root before the program, and unmounts the file system after the program.

use std::{
    fs::{self, DirBuilder, OpenOptions},
    io,
    os::unix::fs::{
        DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _,
    },
    path::Path,
    process::Command,
};

use daemon_core::work::socket::USER;

/// The folder of root that holds the file of the file system and its mount point.
pub const FOLDER: &str = "/var/lib/anima-jobs-disk";

/// The mount point: the root of the job folders that the unit gives the program.
pub const MOUNTED: &str = "/var/lib/anima-jobs-disk/mnt";

/// The file of the file system in [`FOLDER`].
const IMAGE: &str = "jobs.ext4";

/// The smallest file system that the step makes.
pub const LEAST: u64 = 1 << 30;

/// The size of the file system: the limit of the machine, at most three quarters of `free`;
/// `None` below [`LEAST`], and the unit does not start.
#[must_use]
pub fn size(limit: u64, free: u64) -> Option<u64> {
    let size = limit.min(free / 4 * 3);
    (size >= LEAST).then_some(size)
}

/// Makes and mounts a new file system of at most `limit` bytes at [`MOUNTED`], whose root only the
/// user of the jobs can open. The file system of an earlier start goes first.
///
/// # Errors
/// When a step fails; the unit then does not start.
pub fn make(limit: u64) -> io::Result<()> {
    let folder = Path::new(FOLDER);
    let mounted = Path::new(MOUNTED);
    let image = folder.join(IMAGE);
    private_folder(folder, 0o711)?;
    if fs::symlink_metadata(mounted).is_ok() && is_mount(mounted)? {
        let _ = run(Command::new("umount").arg("-l").arg(mounted));
        if is_mount(mounted)? {
            return Err(io::Error::other(
                "the file system of an earlier start is still mounted",
            ));
        }
    }
    private_folder(mounted, 0o755)?;
    match fs::remove_file(&image) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let free = rustix::fs::statvfs(folder)?;
    let size = size(limit, free.f_bavail.saturating_mul(free.f_frsize))
        .ok_or_else(|| io::Error::other("the disk has too little free space for the jobs"))?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&image)?;
    let length = i64::try_from(size).map_err(io::Error::other)?;
    nix::fcntl::posix_fallocate(&file, 0, length)?;
    drop(file);
    // `nodiscard`: by default mkfs punches holes in the whole file, which would give the reserved
    // space back to the computer.
    run(Command::new("mkfs.ext4")
        .args(["-q", "-F", "-m", "0", "-E", "nodiscard"])
        .arg(&image))?;
    run(Command::new("mount")
        .args(["-t", "ext4", "-o", "loop,nosuid,nodev,noatime"])
        .arg(&image)
        .arg(mounted))?;
    let user = nix::unistd::User::from_name(USER)?
        .ok_or_else(|| io::Error::other("the user of the jobs is not known"))?;
    std::os::unix::fs::chown(mounted, Some(user.uid.as_raw()), Some(user.gid.as_raw()))?;
    fs::set_permissions(mounted, fs::Permissions::from_mode(0o700))
}

/// Makes a folder of root, or checks that the one there is a folder of root and not a link, and
/// sets its mode.
fn private_folder(path: &Path, mode: u32) -> io::Result<()> {
    match DirBuilder::new().mode(mode).create(path) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() || metadata.uid() != 0 {
        return Err(io::Error::other(format!(
            "{} is not a folder of root",
            path.display()
        )));
    }
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

/// Whether a file system is mounted at `path`: its device differs from the one of its parent.
fn is_mount(path: &Path) -> io::Result<bool> {
    let parent = path.parent().unwrap_or(Path::new("/"));
    Ok(fs::metadata(path)?.dev() != fs::metadata(parent)?.dev())
}

fn run(command: &mut Command) -> io::Result<()> {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{command:?} ended with {status}")))
    }
}
