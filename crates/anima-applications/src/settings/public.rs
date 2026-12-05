//! "Public ports" (contract K10 Section 6.4.2, version 0.7): the ports of applications that the
//! administrator lets be on the internet through a public route of the hub (OD-HOST-43).

pub use anima_applications_wire::PublicPort;

use crate::{
    forms::is_uuid,
    strict::{Members, Value},
};

use super::reading::SettingsFault;

/// The most entries the file may hold.
const MOST_PUBLIC: usize = 256;

/// The ports that are never public: SSH, VNC, RDP and the ports of Anima (OD-HOST-58).
pub const NEVER_PUBLIC: [u16; 7] = [22, 5900, 3389, 4822, 8443, 41641, 3478];

/// Why an entry is not reported; the program logs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotPublic {
    /// A port of [`NEVER_PUBLIC`].
    PortNeverPublic,
    /// The hub did not install the application on this machine, or it is removed.
    NotInstalled,
    /// The record of the application does not publish the port now.
    NotPublished,
    /// The application holds the socket of the engine (Section 6.4.4).
    HoldsEngine,
}

/// The settings writer and the reader refuse an entry on these ports.
#[must_use]
pub fn may_be_public(port: u16) -> bool {
    port != 0 && !NEVER_PUBLIC.contains(&port)
}

/// Reads `publicPorts`. A file written before version 0.7 has no such member: it is read as
/// empty. A repeated pair is one entry. An entry on a port of [`NEVER_PUBLIC`] is kept in the
/// settings and never reported (see [`NotPublic::PortNeverPublic`]).
pub(super) fn read(members: &mut Members) -> Result<Vec<PublicPort>, SettingsFault> {
    let wrong = SettingsFault::ValueNotPermitted;
    let entries = match members.take("publicPorts") {
        None => return Ok(Vec::new()),
        Some(Value::List(entries)) if entries.len() <= MOST_PUBLIC => entries,
        Some(_) => return Err(wrong),
    };
    let mut ports: Vec<PublicPort> = Vec::new();
    for entry in entries {
        let mut entry = Members::of(entry).ok_or(wrong)?;
        let application = entry.text("application").filter(|id| is_uuid(id));
        let port = entry
            .whole("port")
            .and_then(|port| u16::try_from(port).ok());
        let (Some(application), Some(port)) = (application, port) else {
            return Err(wrong);
        };
        if port == 0 || !entry.is_empty() {
            return Err(wrong);
        }
        let entry = PublicPort { application, port };
        if !ports.contains(&entry) {
            ports.push(entry);
        }
    }
    Ok(ports)
}
