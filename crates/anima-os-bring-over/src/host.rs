//! What a copy needs from the server around it: drives, the network, shared folders and units.
use std::{
    io,
    net::SocketAddr,
    os::fd::OwnedFd,
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};

use anima_os_disks::disks;
use anima_os_maintenance::Admission;
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    Error, Result, address,
    drives::{self, Drive},
    request::Password,
    server::{Login, mount, shares},
    work::Origin,
};

/// The shared folder that gets the files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shelf {
    pub name: String,
    pub path: PathBuf,
    /// The bytes that still fit, or `None` when nobody knows.
    pub free: Option<u64>,
    /// The folder is in Removed.
    pub removed: bool,
}

/// The top folder of a drive or a share, open for reading only.
#[derive(Debug)]
pub struct Attached {
    pub top: OwnedFd,
    /// The drive was not closed well, so its newest files can be missing.
    pub unclean: bool,
    /// The time of the last change of a file is a true one, which no program can set.
    pub true_times: bool,
    /// The device of a drive.
    pub device: Option<String>,
}

pub trait Host {
    /// # Errors
    /// The drives cannot be listed.
    fn drives(&self) -> Result<Vec<Drive>>;
    /// # Errors
    /// The system does not know the name.
    fn resolve(&self, name: &str) -> io::Result<Vec<SocketAddr>>;
    /// # Errors
    /// The server is away or refuses the sign-in.
    fn shares(&self, login: Login<'_>) -> Result<Vec<String>>;
    /// Open the top folder of a drive, or of the share `share` of a server, for reading only.
    ///
    /// # Errors
    /// The source is away or refuses the sign-in.
    fn attach(&self, from: &Origin, password: Option<&Password>, share: &str) -> Result<Attached>;
    /// Whether the device of a drive that is open still gives bytes.
    fn answers(&self, device: &str) -> bool;
    /// # Errors
    /// `FolderGone`: there is no such folder.
    fn shelf(&self, folder: Uuid) -> Result<Shelf>;
    /// The files of every shared folder, also of those in Removed.
    ///
    /// # Errors
    /// The folders cannot be listed.
    fn shelves(&self) -> Result<Vec<PathBuf>>;
    /// Start the unit that works on a job.
    ///
    /// # Errors
    /// The unit does not start.
    fn launch(&self, job: Uuid) -> Result<()>;
    /// Keep maintenance away for one short step.
    ///
    /// # Errors
    /// `Busy`: maintenance runs now.
    fn short_step(&self) -> Result<Option<Admission>>;
}

/// This server.
#[derive(Clone, Copy, Debug)]
pub struct Linux;

const LISTING: Duration = Duration::from_secs(20);
/// The program of the folders can start again in a moment, so a copy does not end here.
const UNREAD: Error = Error::FoldersUnavailable;

fn scan() -> Result<Vec<disks::Disk>> {
    disks::scan_within(LISTING).map_err(|_| Error::Failed("The list of drives cannot be read."))
}

impl Host for Linux {
    fn drives(&self) -> Result<Vec<Drive>> {
        Ok(drives::offered(&scan()?, &drives::reserved()?))
    }

    fn resolve(&self, name: &str) -> io::Result<Vec<SocketAddr>> {
        address::resolve(name)
    }

    fn shares(&self, login: Login<'_>) -> Result<Vec<String>> {
        shares::list(login, "smbclient")
    }

    fn attach(&self, from: &Origin, password: Option<&Password>, share: &str) -> Result<Attached> {
        match from {
            // The list is made again, because the server can use the drive itself by now.
            Origin::Drive { id, .. } => {
                let drive = drives::choose(&scan()?, &drives::reserved()?, id);
                drives::open(&drive.map_err(|_| Error::SourceGone)?)
            }
            Origin::Server { address, user, .. } => {
                let login = Login {
                    address: *address,
                    name: user.as_deref(),
                    password,
                };
                mount::open(login, share).map(|top| Attached {
                    top,
                    unclean: false,
                    // A server can keep its files on any format, and it does not say which.
                    true_times: false,
                    device: None,
                })
            }
        }
    }

    fn answers(&self, device: &str) -> bool {
        drives::answers(device)
    }

    fn shelf(&self, folder: Uuid) -> Result<Shelf> {
        let mut found = shelf(&folders(&["show", &folder.to_string()])?)?;
        let drive = rustix::fs::statvfs(&found.path).map_err(|_| UNREAD)?;
        let free = drive.f_bavail.saturating_mul(drive.f_frsize);
        found.free = found.free.map(|below_limit| below_limit.min(free));
        Ok(found)
    }

    fn shelves(&self) -> Result<Vec<PathBuf>> {
        shelves(&folders(&["list"])?)
    }

    fn launch(&self, job: Uuid) -> Result<()> {
        let unit = format!("anima-bring-over@{job}.service");
        // After too many failures the system would refuse the start, and nobody would see it.
        let _ = Command::new("systemctl")
            .args(["reset-failed", &unit])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let started = Command::new("systemctl")
            // A run that ends in this moment would take the wish of a plain start with it.
            .args(["restart", "--no-block", &unit])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if started.is_ok_and(|status| status.success()) {
            Ok(())
        } else {
            Err(Error::Failed("The copy could not be started."))
        }
    }

    fn short_step(&self) -> Result<Option<Admission>> {
        let admission = Admission::configuration()
            .map_err(|_| Error::Busy("The server is busy with maintenance. Try again soon."))?;
        Ok(Some(admission))
    }
}

/// The answer of the program that owns the shared folders.
fn folders(words: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("timeout")
        // A change before this question can wait for the home network.
        .args(["--kill-after=5", "90", "anima-os-folders"])
        .args(words)
        .stdin(Stdio::null())
        .output();
    output.map(|output| output.stdout).map_err(|_| UNREAD)
}

#[derive(Deserialize)]
struct Reply<T> {
    ok: bool,
    data: Option<T>,
    error: Option<Refusal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Folder {
    name: String,
    path: PathBuf,
    limit_bytes: u64,
    used_bytes: Option<u64>,
    removed: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct List {
    folders: Vec<Folder>,
}

#[derive(Deserialize)]
struct Refusal {
    code: String,
}

/// The answer of `anima-os-folders show`.
fn shelf(answer: &[u8]) -> Result<Shelf> {
    let reply: Reply<Folder> = serde_json::from_slice(answer).map_err(|_| UNREAD)?;
    match reply {
        Reply {
            ok: true,
            data: Some(folder),
            ..
        } => Ok(Shelf {
            free: folder
                .used_bytes
                .map(|used| folder.limit_bytes.saturating_sub(used)),
            name: folder.name,
            path: folder.path,
            removed: folder.removed.is_some(),
        }),
        Reply {
            error: Some(Refusal { code }),
            ..
        } if code == "not_found" => Err(Error::FolderGone),
        _ => Err(UNREAD),
    }
}

/// The answer of `anima-os-folders list`.
fn shelves(answer: &[u8]) -> Result<Vec<PathBuf>> {
    let reply: Reply<List> = serde_json::from_slice(answer).map_err(|_| UNREAD)?;
    let list = reply.data.filter(|_| reply.ok).ok_or(UNREAD)?;
    Ok(list.folders.into_iter().map(|folder| folder.path).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_of_the_folder_program_is_understood() {
        let folder = |used: &str| {
            format!(
                r#"{{"version":1,"ok":true,"data":{{"id":"x","name":"Films","path":"/persist/folders/x/data",
                "filesId":60600,"limitBytes":10,"usedBytes":{used},"createdAt":null,"removed":null,"access":[],"points":0}}}}"#
            )
        };
        let found = shelf(folder("4").as_bytes()).unwrap();
        assert_eq!(
            (&*found.name, found.free, found.removed),
            ("Films", Some(6), false)
        );
        assert_eq!(shelf(folder("null").as_bytes()).unwrap().free, None);
        assert_eq!(shelf(folder("40").as_bytes()).unwrap().free, Some(0));
        let gone = br#"{"version":1,"ok":false,"error":{"code":"not_found","message":"x"}}"#;
        assert_eq!(shelf(gone), Err(Error::FolderGone));
        assert_eq!(shelf(b""), Err(UNREAD));
        assert_eq!(UNREAD.code(), "folders_unavailable");

        let one: serde_json::Value = serde_json::from_str(&folder("4")).unwrap();
        let list =
            serde_json::json!({ "version": 1, "ok": true, "data": { "folders": [one["data"]] } });
        let paths = shelves(list.to_string().as_bytes()).unwrap();
        assert_eq!(paths, [PathBuf::from("/persist/folders/x/data")]);
        assert_eq!(shelves(gone), Err(UNREAD));
    }
}
