//! Reads the checks of this machine from the socket of the image, `/run/anima-machine-check.sock`
//! (AOS-048, `os/modules/machine-check.nix`), which runs `anima-osd check --states`: identifiers
//! and states, with no reason. Parsing is in [`daemon_core::machine_check_status`] (MET-016).

use std::{path::Path, time::Duration};

use chrono::{DateTime, Utc};
use daemon_core::wire::BatchMachineCheck;

use super::os_socket::{self, Unreadable};

/// How long one run may take: each check has its own limit of some seconds, and they overlap.
const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// The checks behind `socket`, made at `now`. `Ok(None)` when there is no socket.
///
/// # Errors
/// The socket could not be read, or it gave no report of a known form.
pub async fn read(
    socket: &Path,
    now: DateTime<Utc>,
) -> Result<Option<BatchMachineCheck>, Unreadable> {
    let Some(bytes) = os_socket::read(socket, READ_TIMEOUT).await? else {
        return Ok(None);
    };
    daemon_core::machine_check_status::report(&bytes, now)
        .map(Some)
        .ok_or(Unreadable::NoReport)
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};

    use super::{Unreadable, read};
    use crate::readers::os_update::tests::serving;

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_797_478_800, 0).unwrap()
    }

    #[tokio::test]
    async fn aos_048_the_socket_gives_the_checks_with_the_time_of_the_read() {
        let output = br#"{"schema":1,"checks":[{"id":"os.docker","state":"problem"}]}"#;
        let (_folder, path) = serving(output.to_vec());
        let report = read(&path, now()).await.unwrap().unwrap();
        assert_eq!(report.checked_at, now().timestamp());
        assert_eq!(report.checks.len(), 1);
    }

    #[tokio::test]
    async fn aos_048_no_socket_is_no_report_and_another_answer_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        let missing = folder.path().join("check.sock");
        assert!(matches!(read(&missing, now()).await, Ok(None)));

        let (_folder, path) = serving(b"failed at /persist/x".to_vec());
        let error = read(&path, now()).await.unwrap_err();
        assert!(matches!(error, Unreadable::NoReport));
        assert!(!error.to_string().contains("persist"));
    }
}
