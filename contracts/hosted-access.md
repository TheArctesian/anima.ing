# The answer of the account that gives a device access to its hosted hub

Status: **accepted** (R-667, operator, 2026-12-03: the text as written), version 0.2, 2026-12-04; version 0.2 adds Section 4 (R-NEW-hubaddresscall, operator, 2026-12-04: the text as written). Task HM-T43 of [hosted-mode.md](../docs/proposals/hosted-mode.md). It writes down the answer that the application reads today (HMD-043, R-130) and adds one member for HMD-082 (R-454, HM-D27). It changes only by a ruling (CON-001). The account site and the pool service, in the private repositories, make the answer; HM-T52 builds both halves against this text.

## 1. Request

`POST <cloud>/v1/hub/access` with the bearer token of the account that the shell holds, and the JSON body `{"device": "<name of the device>"}`.

## 2. The answer

`200` with a JSON body; `Cache-Control: no-store`:

```json
{ "invite": null, "claim": "<one-time claim>", "address": "<hub address>" }
```

| Member | Meaning | How the device uses it |
| --- | --- | --- |
| `invite` | A link invite (LNK-003), or `null` when a device with this name is on the link already (HMD-039). | Joins with it; with `null`, keeps the link that it has. |
| `claim` | The one-time claim for the token of the device (HMD-040). | Trades it at the hub, through the link. |
| `address` | **New (HMD-082).** The address that the hub has now. Optional: absent when the account does not know it. | With `invite` of `null`, the device link takes it only when it is the same hub as the one that it joined: the same key and pre-shared key (`SameHub`), as it takes an announced address. A different hub, or a text that is no address, changes nothing. |

An application that does not know `address` ignores it.

## 3. Secrets

`invite`, `claim` and `address` are secrets. `address` holds the pre-shared key of the hub. None of them goes into a log, a URL, an event or an error (LNK-008, LOG-007). The account keeps `address` only as long as it needs it to answer, and gives it only to a signed-in device of the account that owns the hub.

## 4. How the account gets the address from the hub

The account calls `hostedLinkAddress` (`schema.graphql`) with the cloud key, on the path that it uses for `hostedDeviceInvite`. It calls only when the invite call gave `invite` of `null`, and passes the value on as `address`. It does not store it. A failed call (a hub with an older image, a link that does not run, no answer in time) leaves `address` out; it never fails the access.
