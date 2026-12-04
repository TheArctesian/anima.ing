# A hub on the person's own server shares the load of a hosted hub

- From: the operator, 2026-12-03
- Source: the chat of the orchestrating session, about 8:42 PM PT
- Status: Raw
- Serves: not known
- Owner if it becomes work: [hosted-offering-plan.md](../../plans/hosted-offering-plan.md) (OFR-014, OFR-015), or [hosted-mode.md](../../proposals/hosted-mode.md) for the relay (HM-D36, HUB-009)
- Effort: L, an estimate. Recommendation: could

## The idea

The words of the operator: "there is also the posibility for someone to add another self hosted hub to share the load so they don't have to upgrade that is fine they can add another hub and nominate it as a self hosted hub so people can use both anima's cloud and their own".

A person who has a hosted hub adds a hub on a server of their own and nominates it. Their devices then use both: the cloud of Anima.ing and their own server. The load that their own server takes does not count toward the limits that make the person upgrade.

## Open questions

1. Which load: the relay traffic (the person's server is a relay for their devices beside the relay of Anima.ing, so the allowance of OFR-015 lasts longer), the work of the hub (devices, checks and history: the busy hub of OFR-014 that gets an offer of Solo Plus), or both? Asked of the operator on 2026-12-03.
2. Where does the person nominate the hub: in the hosted hub, in the application, or on the account page?
3. If the work of the hub is shared: which hub holds the devices and the records? ACL-045 of the private pool plan permits no free hub beside a hub of another plan.
4. Can a free hosted hub nominate a hub of its own?

## Evidence

- OFR-014 of hosted-offering-plan.md: a busy hub gets an offer of Solo Plus, and the load of a hub is never billed on top.
- R-670 (c): a self-hosted hub uses by default a relay that its own server runs.
- OFR-061 of hosted-offering-plan.md: an application that connects to more than one hub is not built.

## Overlap check

- 2026-12-03: no row of [ownership.md](../../plan/ownership.md) owns a hosted hub that shares its relay or its work with a hub of the person. [coordinator-standby.md](../../proposals/coordinator-standby.md) is about copies of the coordinator and is parked (R-161). [deferred.md](../../deferred.md) has no line about it.

## Narrowest version, and when to stop

- Narrowest version: for the relay reading, the relay of the person's own hub is added beside the relay of Anima.ing for the devices of their hosted hub, and the bytes that it carries do not count in the allowance.
- Stop if: the operator drops it, or the reading of the work of the hub needs an application that connects to more than one hub (OFR-061) before the launch.
