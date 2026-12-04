# Contract: the owner's choice of relay on a hosted hub (HMD-092)

Status: **accepted** (R-NEW-relayanswers, operator, 2026-12-03: as written, HM-D40), version 0.1, 2026-12-03. The
requirement is HMD-092 of [hosted-mode.md](../docs/proposals/hosted-mode.md), Section 6.13.3. The question to the
operator gave a summary of this text. It is not served yet. It changes only by a ruling (CON-001).

## What it is

A hosted hub that was given a relay at its launch (`--link-relay`, HMD-076) uses that relay. Its owner can choose the
public relays of the default relay map in its place, and can choose the given relay again. A hub that was given no
relay has no choice to make: a free hosted hub before the time of HMD-075, and each hub that is not hosted
(HUB-007 owns the choice of a self-hosted hub).

## The hub API

It adds to [hosted-relay.graphql](hosted-relay.graphql):

```graphql
"""Which relay the owner of a hosted hub chose (HMD-092)."""
enum LinkRelayChoice {
  "The relay that the hub was given at its launch (HMD-076). The choice of a hub before its owner chooses."
  GIVEN
  "The public relays of the default relay map, which Anima.ing does not run."
  PUBLIC
}

extend type LinkRelay {
  "The choice of the owner; null on a hub that was given no relay."
  choice: LinkRelayChoice
}

extend type Mutation {
  "Chooses the relay of a hosted hub (HMD-092). The hub then moves with a notice to its devices (HMD-079 to HMD-081); a move that waits for a different relay ends. The choice that already holds changes nothing. CONFLICT when the hub was given no relay. UNAVAILABLE as linkDevices is. Writes an audit entry with the choice. Login or browser token only (D-23)."
  chooseLinkRelay(choice: LinkRelayChoice!): LinkRelay!
}
```

The sentence of `linkRelay` in `hosted-relay.graphql` that says "There is no mutation: a hosted hub takes its relay at
its launch only (HMD-076)" then reads "A hosted hub takes its relay at its launch (HMD-076); its owner can choose the
public relays (HMD-092)".

The command is `anima link relay choose given|public`. There is no MCP tool: the choice says who carries the traffic
of the hub, which is a trust decision (CMD-030, [cli-mcp-plan.md](../docs/plans/cli-mcp-plan.md) Section 7).

## The control socket of the link

The verb `relay.choose` takes `{"choice": "given"}` or `{"choice": "public"}` and answers as `relay.show` does.
`relay.show` also answers `choice` on a hub link that was given a relay.

- The hub link saves the choice with its identity. It holds over each later start.
- With `public`, the link takes the nearest relay of the default relay map, fetches that map for it, and moves to it as
  HMD-079 to HMD-081 give. While the choice is `public`, a start with `-relay` does not move the hub to the given relay.
- With `given`, the link moves to the relay of `-relay` in the same way.
- A hub link that was given no relay answers the error `no_given_relay` and changes nothing.

## The keys that the hub reports

A hub that reports its keys to the relay controller ([hosted-relay-keys.md](hosted-relay-keys.md)) goes on with its
reports while a move to the public relays waits, because it still uses the relay that checks them. After the switch it
sends no more reports; Anima.ing then deletes its keys as HMD-097 gives, at the latest 30 days after the last report.
Before a move back to the given relay, the hub reports again and the controller must take the list (HMD-096).

## The client

The choice is in an advanced part of the settings of the hub (HMD-092), not on the relay row. The mockup changes before
the client does (PLN-019). Before the person confirms the public relays, the client says that Anima.ing cannot confirm
the privacy or security of those servers, as HUB-009 does for a self-hosted hub.
