//! Bind the stable peer handle and exact direct Docker worker to an inspected socket.

use std::{
    fs::{self, File, Metadata},
    io::Read as _,
    os::{
        fd::{AsRawFd as _, OwnedFd},
        unix::{
            fs::{FileTypeExt as _, MetadataExt as _},
            net::UnixStream,
        },
    },
    path::Path,
};

use nix::sys::socket::{
    getsockopt,
    sockopt::{PeerCredentials, PeerPidfd},
};
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    net::{AddressFamily, SocketAddrUnix, SocketFlags, SocketType, connect, socket_with},
};

const SOCKET: &str = anima_os_maintenance::hosting::SYSTEM_SOCKET;
const HOST: &str = "unix:///run/docker.sock";
const PROGRAM: &str = "/usr/bin/dockerd";

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileId(u64, u64);

impl From<Metadata> for FileId {
    fn from(metadata: Metadata) -> Self {
        Self(metadata.dev(), metadata.ino())
    }
}

pub(super) struct Engine {
    socket: FileId,
    exe: FileId,
    pid: i32,
    pidfd: OwnedFd,
}

impl Engine {
    pub(super) fn open(path: &str) -> Option<(Self, UnixStream)> {
        if path != SOCKET || !rustix::process::geteuid().is_root() {
            return None;
        }
        let socket = socket_id()?;
        let connection = connect_now()?;
        let cred = getsockopt(&connection, PeerCredentials).ok()?;
        let pidfd = getsockopt(&connection, PeerPidfd).ok()?;
        let pid = cred.pid();
        if cred.uid() != 0 || pid <= 1 || handle_pid(&pidfd)? != pid {
            return None;
        }
        let engine = Self {
            socket,
            exe: executable()?,
            pid,
            pidfd,
        };
        engine.current().then_some((engine, connection))
    }

    pub(super) fn current(&self) -> bool {
        if !alive(&self.pidfd) || socket_id() != Some(self.socket) || executable() != Some(self.exe)
        {
            return false;
        }
        let process = format!("/proc/{}", self.pid);
        if fs::metadata(format!("{process}/exe"))
            .ok()
            .map(FileId::from)
            != Some(self.exe)
        {
            return false;
        }
        let Some(command) = bounded(&format!("{process}/cmdline")) else {
            return false;
        };
        direct(&command) && alive(&self.pidfd)
    }

    pub(super) fn same_live_peer(&self, other: &Self) -> bool {
        self.pid == other.pid
            && self.socket == other.socket
            && self.exe == other.exe
            && self.current()
            && other.current()
    }
}

fn connect_now() -> Option<UnixStream> {
    let socket = socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::CLOEXEC | SocketFlags::NONBLOCK,
        None,
    )
    .ok()?;
    connect(&socket, &SocketAddrUnix::new(SOCKET).ok()?).ok()?;
    let stream = UnixStream::from(socket);
    stream.set_nonblocking(false).ok()?;
    Some(stream)
}

fn executable() -> Option<FileId> {
    let program = crate::startup::protected_program(Path::new(PROGRAM)).ok()?;
    fs::metadata(program).ok().map(FileId::from)
}

fn socket_id() -> Option<FileId> {
    crate::startup::socket_directory(Path::new("/run")).ok()?;
    let metadata = fs::symlink_metadata(SOCKET).ok()?;
    (metadata.uid() == 0 && metadata.file_type().is_socket()).then(|| metadata.into())
}

fn alive(pidfd: &OwnedFd) -> bool {
    let mut one = [PollFd::new(pidfd, PollFlags::IN)];
    matches!(
        poll(
            &mut one,
            Some(&Timespec {
                tv_sec: 0,
                tv_nsec: 0
            })
        ),
        Ok(0)
    )
}

fn bounded(path: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(8193)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= 8192).then_some(bytes)
}

fn handle_pid(handle: &OwnedFd) -> Option<i32> {
    let data = bounded(&format!("/proc/self/fdinfo/{}", handle.as_raw_fd()))?;
    std::str::from_utf8(&data)
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("Pid:"))?
        .trim()
        .parse()
        .ok()
}

fn direct(cmdline: &[u8]) -> bool {
    let Ok(command) = std::str::from_utf8(cmdline) else {
        return false;
    };
    let mut words = command.split_terminator('\0').skip(1);
    let mut endpoint = None;
    while let Some(arg) = words.next() {
        if arg == "--rootless" || arg.starts_with("--rootless=") {
            return false;
        }
        let host = if matches!(arg, "-H" | "--host") {
            words.next()
        } else {
            let long = arg.strip_prefix("--host=");
            long.or_else(|| arg.strip_prefix("-H").filter(|value| !value.is_empty()))
        };
        if let Some(host) = host {
            if endpoint.replace(host).is_some() {
                return false;
            }
        } else if matches!(arg, "-H" | "--host") {
            return false;
        }
    }
    endpoint == Some(HOST)
}

#[cfg(test)]
mod tests {
    use super::direct;

    #[test]
    fn h107_only_one_explicit_direct_listener_qualifies() {
        for (command, accepted) in [
            ("/usr/bin/dockerd\0-H\0unix:///run/docker.sock\0", true),
            ("/usr/bin/dockerd\0--host=unix:///run/docker.sock\0", true),
            ("/usr/bin/dockerd\0-H\0fd://\0", false),
            ("/usr/bin/dockerd\0", false),
            (
                "/usr/bin/dockerd\0--host=unix:///run/docker.sock\0-H\0tcp://127.0.0.1:2375\0",
                false,
            ),
        ] {
            assert_eq!(direct(command.as_bytes()), accepted, "{command:?}");
        }
    }
}
