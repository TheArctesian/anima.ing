use super::{Finding, UnitState, unit};
use std::{io, path::Path, time::Duration};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::UnixStream,
    time::timeout,
};

const PAIRED: &str = "/var/lib/anima-link/device.json";
const ENROLLED: &str = "/var/lib/anima-daemon/daemon.json";
const SOCKET: &str = "/var/lib/anima-daemon/link.sock";
const REQUEST: &[u8] = b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
const PATIENCE: Duration = Duration::from_secs(8);

struct Link {
    paired: Option<bool>,
    enrolled: Option<bool>,
    service: UnitState,
    /// Whether the hub answered through the link; `None` when the link could not be asked.
    hub: Option<bool>,
}

pub async fn check() -> Finding {
    let (service, hub) = tokio::join!(unit("anima-link.service"), hub(Path::new(SOCKET)));
    judge(&Link {
        paired: Path::new(PAIRED).try_exists().ok(),
        enrolled: Path::new(ENROLLED).try_exists().ok(),
        service,
        hub,
    })
}

async fn hub(socket: &Path) -> Option<bool> {
    match timeout(PATIENCE, status_line(socket)).await {
        Ok(Ok(line)) => Some(line.starts_with(b"HTTP/1.") && line[8..10] == *b" 2"),
        Ok(Err(error)) if error.kind() == io::ErrorKind::PermissionDenied => None,
        Ok(Err(_)) | Err(_) => Some(false),
    }
}

async fn status_line(socket: &Path) -> io::Result<[u8; 12]> {
    let mut stream = UnixStream::connect(socket).await?;
    stream.write_all(REQUEST).await?;
    let mut line = [0; 12];
    stream.read_exact(&mut line).await?;
    Ok(line)
}

fn judge(link: &Link) -> Finding {
    match (link.paired, link.enrolled) {
        (Some(true), Some(true)) => connected(link),
        (Some(false), Some(true)) => Finding::problem(
            "This computer reports to your hub, but it has no private link, so SSH and remote desktop through Anima do not work.",
        ),
        (_, Some(false)) => {
            Finding::problem("This computer is not connected to Anima. Connect it on Overview.")
        }
        _ => Finding::unchecked("The connection record of this computer could not be read."),
    }
}

fn connected(link: &Link) -> Finding {
    match (link.service, link.hub) {
        (UnitState::Active, Some(true)) => {
            Finding::ok("The private link runs and your hub answers.")
        }
        (UnitState::Active, Some(false)) => Finding::problem(
            "The private link runs, but your hub does not answer. Check the network here, and check that the hub is on.",
        ),
        (UnitState::Active, None) => {
            Finding::unchecked("The private link runs, but it could not be asked for the hub.")
        }
        (UnitState::Activating, _) => {
            Finding::unchecked("The private link is still starting. Check again in a minute.")
        }
        (UnitState::Unknown, _) => {
            Finding::unchecked("The state of the private link could not be read.")
        }
        (UnitState::Inactive | UnitState::Failed | UnitState::Deactivating, _) => Finding::problem(
            "The private link is not running, so your other devices cannot reach this computer through Anima. Restart this computer.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, Link, UnitState, hub, judge};
    use tokio::{
        io::{AsyncReadExt as _, AsyncWriteExt as _},
        net::UnixListener,
    };

    fn working() -> Link {
        Link {
            paired: Some(true),
            enrolled: Some(true),
            service: UnitState::Active,
            hub: Some(true),
        }
    }

    #[test]
    fn a_link_is_ok_only_when_the_hub_answers_through_it() {
        let unpaired = Link {
            paired: Some(false),
            service: UnitState::Unknown,
            ..working()
        };
        let paired_only = Link {
            enrolled: Some(false),
            ..working()
        };
        let failed = Link {
            service: UnitState::Failed,
            hub: Some(false),
            ..working()
        };
        let stopped = Link {
            service: UnitState::Inactive,
            ..working()
        };
        let silent = Link {
            hub: Some(false),
            ..working()
        };
        assert_eq!(judge(&working()).state, State::Ok);
        for link in [unpaired, paired_only, failed, stopped, silent] {
            assert_eq!(judge(&link).state, State::Problem);
        }
    }

    #[test]
    fn an_unread_part_of_the_link_is_never_ok() {
        let record = Link {
            paired: None,
            ..working()
        };
        let service = Link {
            service: UnitState::Unknown,
            ..working()
        };
        let starting = Link {
            service: UnitState::Activating,
            ..working()
        };
        let hub = Link {
            hub: None,
            ..working()
        };
        for link in [record, service, starting, hub] {
            assert_eq!(judge(&link).state, State::CouldNotCheck);
        }
    }

    #[tokio::test]
    async fn only_a_successful_health_answer_means_that_the_hub_answers() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("link.sock");
        assert_eq!(hub(&socket).await, Some(false));
        let listener = UnixListener::bind(&socket).unwrap();
        for (answer, expected) in [
            ("HTTP/1.1 200 OK\r\n\r\n", Some(true)),
            ("HTTP/1.1 502 Bad Gateway\r\n\r\n", Some(false)),
            ("", Some(false)),
        ] {
            let serve = async {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut request = [0; 11];
                stream.read_exact(&mut request).await.unwrap();
                assert_eq!(&request, b"GET /health");
                stream.write_all(answer.as_bytes()).await.unwrap();
            };
            let (reached, ()) = tokio::join!(hub(&socket), serve);
            assert_eq!(reached, expected, "{answer:?}");
        }
    }
}
