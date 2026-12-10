//! The place "the hub" on a one-click hub (R-782, task TH220 of agent-threads.md; K12 Section
//! 10): the node of the same computer serves it. `anima-local-hub` names the folder of the daemon
//! of that computer (`ANIMA_THIS_COMPUTER_DAEMON`); the device that its enrolment names is that
//! node when this hub enrolled it. A start on the hub is then a start on that node, with the
//! gates of a start on a node, and no runner, copy of a sign-in or install of the hub takes part.
//!
//! The file is the person's own and can be changed by any program of the person, so the hub reads
//! at most [`CONFIG_MOST`] bytes, takes only the device from it, accepts it only when this hub has
//! that device with an enrolled daemon, and writes nothing of it to a log or an error (LOG-007).

use std::path::{Path, PathBuf};

use serde::Deserialize;
use sqlx::PgPool;
use tokio::io::AsyncReadExt as _;
use uuid::Uuid;

use super::super::{Error, Program, store, targets};
use crate::ids::DeviceId;

/// The sentence of K12 Section 10 when no daemon of the computer of a one-click hub is enrolled.
pub(in crate::fleet) const NO_NODE: &str = "This hub has no runner on this computer.";

/// The configuration file in the folder of the daemon, as `crates/daemon/src/config/home.rs`
/// names it.
const CONFIG_FILE: &str = "daemon.json";
/// The most bytes of the configuration that the hub reads; the daemon writes far fewer.
const CONFIG_MOST: u64 = 64 * 1024;

/// What serves the place "the hub" of this hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet) enum HubServed {
    /// The runner of the hub (K12), or no runner at all: the hub is not a one-click hub.
    Runner,
    /// The node of the computer of a one-click hub.
    Node(DeviceId),
    /// A one-click hub with no enrolled daemon of its computer: `NOT_INSTALLED` with [`NO_NODE`].
    NoNode,
}

/// The member of the configuration of the daemon that the hub reads; each other member is
/// ignored.
#[derive(Deserialize)]
struct Enrolment {
    device: Uuid,
}

/// The device that the configuration `bytes` of a daemon names, or `None` for any text that is
/// not such a configuration. Pure.
#[must_use]
pub(in crate::fleet) fn enrolled_device(bytes: &[u8]) -> Option<Uuid> {
    serde_json::from_slice::<Enrolment>(bytes)
        .ok()
        .map(|enrolment| enrolment.device)
        .filter(|device| !device.is_nil())
}

/// What serves the place "the hub": `daemon` is the folder that the configuration of the hub names
/// (`None` on each hub that is not a one-click hub).
///
/// # Errors
/// Returns a store error when the device of the enrolment cannot be looked up.
pub(in crate::fleet) async fn hub_served(
    db: &PgPool,
    daemon: Option<&Path>,
) -> Result<HubServed, sqlx::Error> {
    let Some(folder) = daemon else {
        return Ok(HubServed::Runner);
    };
    let Some(device) = read_enrolment(&folder.join(CONFIG_FILE))
        .await
        .as_deref()
        .and_then(enrolled_device)
    else {
        return Ok(HubServed::NoNode);
    };
    Ok(if store::enrolled_daemon(db, device).await? {
        HubServed::Node(DeviceId::from(device))
    } else {
        HubServed::NoNode
    })
}

/// The bytes of a regular file at `path`, at most [`CONFIG_MOST`]; `None` when there is none.
async fn read_enrolment(path: &PathBuf) -> Option<Vec<u8>> {
    let kind = tokio::fs::symlink_metadata(path).await.ok()?;
    if !kind.is_file() {
        return None;
    }
    let file = tokio::fs::File::open(path).await.ok()?;
    let mut bytes = Vec::new();
    file.take(CONFIG_MOST + 1)
        .read_to_end(&mut bytes)
        .await
        .ok()?;
    (u64::try_from(bytes.len()).ok()? <= CONFIG_MOST).then_some(bytes)
}

/// The one folder that `device` offers now to `account` for `program` and `project`; `None` when
/// it offers none or more than one (K10 Section 6.5).
///
/// # Errors
/// Returns the error of the offers when they cannot be read.
pub(in crate::fleet) async fn offered_folder(
    db: &PgPool,
    (account, device): (Uuid, Uuid),
    (project, program): (Uuid, Program),
) -> Result<Option<String>, Error> {
    let offers = targets(db, account).await?;
    let mut matching = offers.into_iter().filter(|target| {
        target.device == device && target.pair.program == program && target.pair.project == project
    });
    Ok(match (matching.next(), matching.next()) {
        (Some(only), None) => Some(only.pair.folder),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::enrolled_device;

    #[test]
    fn r782_the_device_comes_only_from_a_configuration_of_the_daemon() {
        let device = "0190a4c2-7c1e-7a3b-9f00-000000000001";
        let config =
            format!(r#"{{"hub":"unix:/x/link.sock","device":"{device}","deviceName":"m"}}"#);
        assert_eq!(
            enrolled_device(config.as_bytes()).map(|id| id.to_string()),
            Some(device.to_owned())
        );
        for refused in [
            &b""[..],
            b"{}",
            b"[]",
            b"{\"device\":\"not a uuid\"}",
            b"{\"device\":\"00000000-0000-0000-0000-000000000000\"}",
            b"\xff\xfe",
        ] {
            assert_eq!(enrolled_device(refused), None, "{refused:?}");
        }
    }
}
