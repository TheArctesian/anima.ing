//! Where the applications program of this computer listens, and the user that it runs as
//! (K10 Section 6.4.1): root on Linux, the user of the daemon on a Mac.
use std::path::PathBuf;

use tokio::net::UnixStream;

use super::Error;

#[derive(Clone)]
pub(crate) struct Owner {
    socket: PathBuf,
    user: u32,
}

impl Owner {
    #[cfg(target_os = "linux")]
    #[expect(
        clippy::unnecessary_wraps,
        reason = "a Mac with no home folder has no such socket"
    )]
    pub(crate) fn of_this_computer() -> Option<Self> {
        Some(Self {
            socket: anima_applications_wire::SOCKET.into(),
            user: 0,
        })
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn of_this_computer() -> Option<Self> {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        let folders = crate::units::mac_applications::Folders::of(&home);
        Self::of_user(folders.control_socket().filter(|_| home.is_absolute())?)
    }

    /// The program of the user of this daemon, at `socket`.
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn of_user(socket: PathBuf) -> Option<Self> {
        Some(Self {
            socket,
            user: crate::config::private_file::running_user().ok()?,
        })
    }

    /// Whether the program made its socket; a connection shows if it runs.
    pub(crate) fn is_installed(&self) -> bool {
        std::fs::symlink_metadata(&self.socket).is_ok()
    }

    pub(super) async fn connect(&self) -> Result<UnixStream, Error> {
        // A socket of the user must be in a folder that no other user can write.
        if self.user != 0 && crate::hub::link_socket::trusted(&self.socket).is_err() {
            return Err(Error::Owner);
        }
        let stream = UnixStream::connect(&self.socket)
            .await
            .map_err(|_| Error::Connection)?;
        if stream.peer_cred().map_err(|_| Error::Owner)?.uid() != self.user {
            return Err(Error::Owner);
        }
        Ok(stream)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use tokio::net::UnixListener;

    use super::*;

    #[tokio::test]
    async fn h62_only_the_user_of_the_program_in_a_private_folder_is_accepted() {
        let folder = tempfile::tempdir().unwrap();
        let permit = |mode| {
            std::fs::set_permissions(folder.path(), std::fs::Permissions::from_mode(mode)).unwrap();
        };
        permit(0o700);
        let socket = folder.path().join("control.sock");
        let owner = Owner::of_user(socket.clone()).unwrap();
        assert!(!owner.is_installed());
        let _listener = UnixListener::bind(&socket).unwrap();
        assert!(owner.is_installed());
        assert!(owner.connect().await.is_ok());

        let other = Owner {
            user: owner.user + 1,
            ..owner.clone()
        };
        assert!(matches!(other.connect().await, Err(Error::Owner)));

        permit(0o777);
        assert!(matches!(owner.connect().await, Err(Error::Owner)));
    }
}
