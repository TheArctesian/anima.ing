//! The read of the hub's own relay (HMD-083). It says what the link says, and no write exists.

use async_graphql::{Context, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{
    super::model::{LinkRelayKind, ShownRelay},
    Error, RELAY_CHARS, Request, control_of, to_graphql,
};
use crate::{fleet::access::Authenticated, text::clean};

/// A node is a host name with its port.
const NODE_CHARS: usize = RELAY_CHARS + ":65535".len();

/// One relay of the link.
#[derive(SimpleObject)]
pub struct LinkRelayPlace {
    /// The name of the relay.
    name: String,
    /// Each node as host or host:port, in the order that a device tries them (HMD-077).
    nodes: Vec<String>,
    kind: LinkRelayKind,
}

/// The relay of the hub link, and the move to a different relay when one waits (HMD-083).
#[derive(SimpleObject)]
pub struct LinkRelay {
    /// The relay that the hub uses now.
    relay: LinkRelayPlace,
    /// The relay that the hub tells its devices to expect; null when none is announced.
    next: Option<LinkRelayPlace>,
    /// When the hub began to move to next by itself (HMD-079); null for an announcement of the operator, which does not switch by itself.
    move_started_at: Option<DateTime<Utc>>,
}

#[derive(Default)]
pub struct RelayQuery;

#[Object(name = "LinkRelayQuery")]
impl RelayQuery {
    /// The relay of the hub link. Open to a read key. A hosted hub takes its relay at its launch (HMD-076); its owner can choose the public relays (HMD-092). UNAVAILABLE as linkDevices is.
    #[graphql(guard = "Authenticated")]
    async fn link_relay(&self, ctx: &Context<'_>) -> Result<LinkRelay> {
        let shown = control_of(ctx)?
            .call::<ShownRelay>(Request::RelayShow)
            .await;
        shown
            .and_then(told)
            .map_err(|error| to_graphql(&error, None))
    }
}

/// The reply as the API says it. An announced relay with no nodes or kind is an unreadable reply.
fn told(shown: ShownRelay) -> std::result::Result<LinkRelay, Error> {
    let next = match (shown.next, shown.next_nodes, shown.next_kind) {
        (None, None, None) => None,
        (Some(name), Some(nodes), Some(kind)) => Some(place(&name, &nodes, kind)),
        _ => return Err(Error::Unreadable),
    };
    Ok(LinkRelay {
        relay: place(&shown.relay, &shown.nodes, shown.kind),
        next,
        move_started_at: shown.since,
    })
}

fn place(name: &str, nodes: &[String], kind: LinkRelayKind) -> LinkRelayPlace {
    LinkRelayPlace {
        name: clean(name, RELAY_CHARS),
        nodes: nodes.iter().map(|node| clean(node, NODE_CHARS)).collect(),
        kind,
    }
}
