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
    place(&mut record, ["Relay", "Kind", "Nodes"], &link.relay);
    let Some(next) = &link.next else {
        record.pair("Next relay", "-");
        return record;
    };
    place(&mut record, ["Next relay", "Next kind", "Next nodes"], next);
    record.pair(
        "Move started",
        link.move_started_at
            .as_deref()
            .unwrap_or("- (announced by an operator: the hub does not switch by itself)"),
    );
    record
}

fn place(record: &mut Table, labels: [&'static str; 3], place: &link_relay::LinkRelayPlaceFields) {
    let [name, kind, nodes] = labels;
    record.pair(name, place.name.as_str());
    record.pair(kind, enum_name(&place.kind));
    record.pair(nodes, place.nodes.join(", "));
}
