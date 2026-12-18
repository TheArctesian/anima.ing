//! One identity and one supervisor per OS user (B8sharedlink). A lock has no stale PID after a crash.
use super::{DeviceLink, LinkError, LinkFolders, PROGRAM, device::WATCH_EVERY, folder, kept};
use crate::user_folders::{self, Channel};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

static IDENTITY: OnceLock<Channel> = OnceLock::new();
static OWNER: AtomicBool = AtomicBool::new(false);
static EXITING: AtomicBool = AtomicBool::new(false);

pub fn identity() -> Result<Channel, LinkError> {
    IDENTITY.get().copied().ok_or(LinkError::Folder)
}

pub fn owner() -> bool {
    OWNER.load(Ordering::Acquire)
}

mod locks;
pub use locks::{Changing, change};
use locks::{acquire, open, root};

fn enrolled(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
        && fs::symlink_metadata(path.join("device.json")).is_ok_and(|m| m.is_file())
        && folder::read_port(path).is_some()
}

// Keep an existing identity in place, including its port, private key, ACLs and unit name.
// Remember a Nightly selection even after leave so a retired Stable identity cannot come back.
fn choose(dir: &Path, nightly: &Path) -> io::Result<Channel> {
    let marker = dir.join("use-nightly");
    if marker.try_exists()? {
        return Ok(Channel::Nightly);
    }
    let device = nightly.join("link/device");
    if enrolled(&device)
        || (!device.try_exists()? && enrolled(&device.with_file_name("device.old")))
    {
        open(&marker)?;
        return Ok(Channel::Nightly);
    }
    Ok(Channel::Stable)
}

struct Election {
    dir: PathBuf,
    channel: Channel,
    nightly: Option<File>,
    controller: Option<File>,
}

impl Election {
    fn new(dir: PathBuf, channel: Channel) -> io::Result<Self> {
        let nightly = if channel == Channel::Nightly {
            acquire(&dir.join("nightly.lock"))?
        } else {
            None
        };
        Ok(Self {
            dir,
            channel,
            nightly,
            controller: None,
        })
    }

    fn preferred(&mut self) -> io::Result<bool> {
        if self.channel == Channel::Stable {
            return Ok(acquire(&self.dir.join("nightly.lock"))?.is_some());
        }
        if self.nightly.is_none() {
            self.nightly = acquire(&self.dir.join("nightly.lock"))?;
        }
        Ok(self.nightly.is_some())
    }

    fn take(&mut self) -> io::Result<bool> {
        if self.controller.is_none() && self.preferred()? {
            self.controller = acquire(&self.dir.join("controller.lock"))?;
        }
        Ok(self.controller.is_some())
    }

    fn update(&mut self, device: &Arc<DeviceLink>, program: &Path) -> io::Result<()> {
        if self.controller.is_some() && self.preferred()? {
            return Ok(());
        }
        let Some(_change) = acquire(&self.dir.join("change.lock"))? else {
            return Ok(());
        };
        if self.controller.is_some() {
            OWNER.store(false, Ordering::Release);
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            super::rdp::close();
            #[cfg(target_os = "linux")]
            super::wayvnc::close();
            device.stop();
            self.controller = None;
        }
        let folders = super::folders().map_err(|_| io::ErrorKind::NotFound)?;
        if self.take()? {
            device.stop();
            if let Err(error) = activate(device, program, &folders) {
                self.controller = None;
                return Err(error);
            }
            OWNER.store(true, Ordering::Release);
        } else {
            observe(device, program, &folders.device);
        }
        Ok(())
    }
}

fn observe(device: &DeviceLink, program: &Path, folder: &Path) {
    let Some(port) = folder::read_port(folder) else {
        if device.state().phase != super::Phase::Stopped {
            device.stop();
        }
        return;
    };
    if device.state().port == Some(port)
        && device.state().phase != super::Phase::Stopped
        && device.watching()
    {
        return;
    }
    if let Ok(mut link) = kept::at(folder, port) {
        program.clone_into(&mut link.program);
        device.watch(port, move || link.serving().filter(|p| *p == port));
    }
}

fn activate(device: &Arc<DeviceLink>, program: &Path, folders: &LinkFolders) -> io::Result<()> {
    folders.recover()?;
    if identity() == Ok(Channel::Nightly) {
        kept::retire_stable(program).map_err(|_| io::ErrorKind::Other)?;
    }
    super::resume(device, Some(program.to_owned()), folders);
    if folder::wants_unit(&folders.device) {
        kept::hand_over(device, program.to_owned(), &folders.device);
    }
    Ok(())
}

/// Prefer the installed Nightly helper even if only the Stable window is open. Never
/// search PATH or use an unsigned sibling. Other platforms use the active owner's bundle.
pub(super) fn program() -> Option<PathBuf> {
    let bundled = crate::carried::program(PROGRAM)?;
    #[cfg(target_os = "macos")]
    if !cfg!(debug_assertions)
        && user_folders::channel() == Channel::Stable
        && let Some(apps) = bundled.ancestors().nth(4)
    {
        let candidate = apps.join("Anima.ing Nightly.app/Contents/MacOS/anima-link");
        if anima_cli::mcp::install::setup::check_command(&candidate, nix::unistd::getuid().as_raw())
            .is_ok()
            && crate::daemon::trusted_link(&candidate)
        {
            return Some(candidate);
        }
    }
    Some(bundled)
}

pub fn start(device: &Arc<DeviceLink>, restore: impl Fn() + Send + 'static) -> io::Result<()> {
    let dir = root()?;
    let nightly = user_folders::of_channel(Channel::Nightly).ok_or(io::ErrorKind::NotFound)?;
    let selected = choose(&dir, &nightly)?;
    let _ = IDENTITY.set(selected);
    let Some(program) = program() else {
        device.record(super::Event::Unable(super::Reason::NotCarried));
        return Ok(());
    };
    if let Some(port) = folder::read_port(
        &LinkFolders::below(&user_folders::of_channel(selected).ok_or(io::ErrorKind::NotFound)?)
            .device,
    ) {
        device.record(super::Event::Starting { port });
    }
    let mut election = Election::new(dir, user_folders::channel())?;
    let device = Arc::clone(device);
    thread::spawn(move || {
        while !EXITING.load(Ordering::Acquire) {
            let was_owner = owner();
            if let Err(error) = election.update(&device, &program) {
                tauri_plugin_log::log::warn!("device link handover failed: {}", error.kind());
            }
            if !was_owner && owner() {
                restore();
            }
            thread::sleep(WATCH_EVERY);
        }
        device.stop();
    });
    Ok(())
}

pub fn shutdown(device: &DeviceLink) {
    EXITING.store(true, Ordering::Release);
    OWNER.store(false, Ordering::Release);
    device.stop();
}

#[cfg(test)]
mod tests;
