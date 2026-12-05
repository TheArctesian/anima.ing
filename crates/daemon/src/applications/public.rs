//! Asks the applications program for the ports that the administrator made public (K10
//! Section 6.4.2, "Public ports"), for the claim member `publicPorts` (Section 4).

use anima_applications_wire::{Command, MAX_PUBLIC_PORTS, Reply};
use daemon_core::wire::PublicPort;
use uuid::Uuid;

use super::{CONNECT, Client};

impl Client {
    /// The ports that count now; an empty list when the program does not answer, is off or is
    /// paired with a different hub, so the hub withdraws each consent of this machine.
    pub(crate) async fn public_ports(&self) -> Vec<PublicPort> {
        let Ok((_, Reply::PublicPorts { ports })) =
            self.exchange(Command::PublicPorts, CONNECT).await
        else {
            return Vec::new();
        };
        ports
            .into_iter()
            .filter_map(|entry| {
                let application = Uuid::parse_str(&entry.application).ok()?;
                (entry.port != 0).then_some(PublicPort {
                    application,
                    port: entry.port,
                })
            })
            .take(MAX_PUBLIC_PORTS)
            .collect()
    }
}
