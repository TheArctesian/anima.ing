//! `anima link relay`: the relay of the hub's link, and a move that waits (HMD-083).

use super::documents::{LinkRelay, link_relay};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct RelayArgs;

impl RelayArgs {
    /// Prints the relay as a record or, with `--json`, as the K1 `LinkRelay`.
    ///
    /// # Errors
    /// [`Failure`] for a hub refusal (`UNAVAILABLE` when the hub has no link).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let answer = hub.run::<LinkRelay>(link_relay::Variables).await?;
        invocation.output.data(&answer.link_relay, record)
    }
}

fn record(link: &link_relay::LinkRelayLinkRelay) -> Table {
    let mut record = Table::record();
    record.pair("Relay", named(&link.relay));
    record.pair("Nodes", link.relay.nodes.join(", "));
    let Some(next) = &link.next else {
        record.pair("Next", "none");
        return record;
    };
    record.pair("Next", named(next));
    record.pair("Next nodes", next.nodes.join(", "));
    record.pair(
        "Move started",
        link.move_started_at
            .as_deref()
            .unwrap_or("no: announced by the operator, so the hub does not switch by itself"),
    );
    record
}

/// A relay with its kind: `name (own)` or `name (shared)`.
fn named(place: &link_relay::LinkRelayPlaceFields) -> String {
    let kind = enum_name(&place.kind).to_lowercase();
    format!("{} ({kind})", place.name)
}
