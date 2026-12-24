//! The files of the daemon home that decide what the publication may share: a change of one of
//! them rings the publication through inotify, so that a person who turns sharing off is not
//! waiting for a clock (OD-THR19, AIS-008). The journals that the cycle writes itself are other
//! files and ring nothing. The events are read on a thread of their own, blocked in `read` while
//! nothing changes: tokio can poll a raw descriptor only through `unsafe`, which this workspace
//! forbids.

use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::sync::Weak;

use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use rustix::io::Errno;
use tokio::sync::Notify;

use crate::config::{agent_usage::SETTINGS_FILE, home::Home};

/// The settings of agent usage, the switch of OD-THR19, the remote code policy and the
/// enrollment of the daemon.
const SHARING: [&str; 4] = [
    SETTINGS_FILE,
    super::super::transcript::SETTINGS,
    crate::remote_code::policy::SETTINGS,
    crate::config::home::CONFIG_FILE,
];

/// Follows the daemon home on a thread of its own; `false` when inotify or the thread is not
/// available, and then the backstop of the cycle is the only wake. The thread ends at the first
/// change after `changed` is gone.
pub(super) fn follow(home: &Home, changed: Weak<Notify>) -> bool {
    let Ok(fd) = inotify::init(CreateFlags::CLOEXEC) else {
        return false;
    };
    let mask = WatchFlags::CLOSE_WRITE
        | WatchFlags::MOVED_TO
        | WatchFlags::MOVED_FROM
        | WatchFlags::DELETE;
    if inotify::add_watch(&fd, home.dir(), mask).is_err() {
        return false;
    }
    std::thread::Builder::new()
        .name("sharing-files".to_owned())
        .spawn(move || read(&fd, &changed))
        .is_ok()
}

fn read(fd: &OwnedFd, changed: &Weak<Notify>) {
    let mut events = [MaybeUninit::<u8>::uninit(); 4096];
    let mut reader = inotify::Reader::new(fd, &mut events);
    loop {
        let sharing = match reader.next() {
            Ok(event) => decides_sharing(event.file_name()),
            Err(Errno::INTR) => continue,
            Err(_) => return,
        };
        if sharing {
            let Some(changed) = changed.upgrade() else {
                return;
            };
            changed.notify_one();
        }
    }
}

/// An event with no name (a lost event, an overflow) may have been one of the files.
fn decides_sharing(name: Option<&CStr>) -> bool {
    name.is_none_or(|name| {
        SHARING
            .iter()
            .any(|file| name.to_bytes() == file.as_bytes())
    })
}
