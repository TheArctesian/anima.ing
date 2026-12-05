//! Local desktop discovery and preparation. No hub can invoke these operations.

use std::{path::Path, time::Duration};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use crate::{Error, Prompt};

/// Whether this machine has a desktop, including an installed but logged-out Linux desktop.
#[must_use]
pub fn present() -> bool {
    if cfg!(target_os = "macos") {
        return true;
    }
    if cfg!(target_os = "windows") {
        return std::env::var_os("SystemRoot")
            .is_some_and(|root| Path::new(&root).join("explorer.exe").is_file());
    }
    ["/usr/share/xsessions", "/usr/share/wayland-sessions"]
        .iter()
        .any(|folder| {
            std::fs::read_dir(folder).is_ok_and(|mut entries| {
                entries.any(|entry| {
                    entry.is_ok_and(|entry| {
                        entry.path().extension().is_some_and(|ext| ext == "desktop")
                    })
                })
            })
        })
}

/// A listener alone is not evidence of a supported, authenticated sharing protocol.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Unavailable,
    Listening,
    Ready,
}

/// Checks a protocol reply, rather than treating an unrelated listener as a sharing server.
pub async fn ready(port: u16) -> bool {
    status(port).await == Status::Ready
}

/// Reports a listening port separately when its protocol cannot be verified.
pub async fn status(port: u16) -> Status {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    let connection = tokio::time::timeout_at(
        deadline,
        tokio::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)),
    )
    .await;
    let Ok(Ok(mut stream)) = connection else {
        return Status::Unavailable;
    };
    let verified = tokio::time::timeout_at(deadline, async {
        if port == 5900 {
            return Ok::<_, std::io::Error>(crate::vnc::requires_authentication(&mut stream).await);
        }
        if port != 3389 {
            return Ok(false);
        }
        stream
            .write_all(&[3, 0, 0, 19, 14, 224, 0, 0, 0, 0, 0, 1, 0, 8, 0, 3, 0, 0, 0])
            .await?;
        let mut reply = [0; 11];
        stream.read_exact(&mut reply).await?;
        Ok(reply[0] == 3 && reply[1] == 0 && reply[5] == 0xd0)
    })
    .await
    .is_ok_and(|result| matches!(result, Ok(true)));
    if verified {
        Status::Ready
    } else {
        Status::Listening
    }
}

/// Prepares supported sharing servers. Unsupported systems require their own sharing settings.
///
/// # Errors
/// Returns an error when permission is denied, no desktop exists, or no verified server starts.
pub async fn enable(port: u16, prompt: Prompt) -> Result<(), Error> {
    if !present() {
        return Err(Error::Unsupported);
    }
    if !needs_setup(port, status(port).await, linux_rdp_installer())? {
        return Ok(());
    }
    let user = whoami::username().map_err(|_| Error::User)?;
    if !super::valid_user(&user) {
        return Err(Error::User);
    }
    let source = source(port).ok_or(Error::Unsupported)?;
    crate::elevation::run_source(prompt, &source.replace("ANIMA_LOGIN_USER", &user)).await?;
    for _ in 0..15 {
        if ready(port).await {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    Err(Error::NotReady)
}

fn source(port: u16) -> Option<&'static str> {
    match (std::env::consts::OS, port) {
        ("linux", 3389) => Some(include_str!("rdp-linux.sh")),
        ("windows", 3389) => Some(include_str!("rdp-windows.ps1")),
        _ => None,
    }
}

fn linux_rdp_installer() -> bool {
    !cfg!(target_os = "linux")
        || Path::new("/etc/anima/xrdp.ini").is_file()
        || [
            "/usr/sbin/apt-get",
            "/usr/bin/apt-get",
            "/sbin/apt-get",
            "/bin/apt-get",
        ]
        .iter()
        .any(|program| Path::new(program).is_file())
}

fn needs_setup(port: u16, observed: Status, installer: bool) -> Result<bool, Error> {
    if observed == Status::Ready {
        return Ok(false);
    }
    if port == 5900 {
        return Err(if observed == Status::Unavailable {
            Error::VncServerMissing
        } else {
            Error::VncAuthentication
        });
    }
    if port == 3389 && !installer {
        return Err(Error::RdpSetupUnsupported);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_reports_missing_servers_without_blaming_authentication() {
        assert!(matches!(
            needs_setup(5900, Status::Unavailable, false),
            Err(Error::VncServerMissing)
        ));
        assert!(matches!(
            needs_setup(5900, Status::Listening, false),
            Err(Error::VncAuthentication)
        ));
    }

    #[test]
    fn unsupported_installers_do_not_block_existing_ready_servers() {
        assert!(matches!(
            needs_setup(3389, Status::Unavailable, false),
            Err(Error::RdpSetupUnsupported)
        ));
        assert!(matches!(needs_setup(3389, Status::Ready, false), Ok(false)));
        assert!(matches!(
            needs_setup(3389, Status::Unavailable, true),
            Ok(true)
        ));
    }
}
