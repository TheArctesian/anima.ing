# Atlas automatic placement acceptance

Use this procedure for [D18-ATLAS-RESOLVE](../plans/ui-site-language-plan.md).
Record installed results under [HT-435](../need-human-testing.md#ht-435--the-devices-map-in-the-installed-desktop-client-d18-atlas).
This matrix describes expected results. It does not certify a build.

## Run the database checks

From the integrated checkout, use the disposable PostgreSQL 17 harness.

```sh
env -u DATABASE_URL CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it devices::writes::atlas
```

The [tests](../../crates/hub/tests/it/devices/writes/atlas.rs) use a fixed clock and synthetic observations.
The DB column names the part each test covers. A dash leaves the case to the installed check.
Database fixtures start after authentication of reports. They cannot prove transport, sensor permission,
gateway detection, isolation between installations or operating system confinement.

## Installed checks

Use isolated test hubs and disposable accounts. Start each case from a clean snapshot.
Use two distinct physical LANs, A and B. Leave sites unassigned and pins clear unless a step sets one.
On A, enrol a GPS phone with access to physical gateway evidence, a second independent
observer and two headless nodes. For restricted phones use a sharing desktop as
the observer. Deny discovery first and verify direct reporting without donation.
Then allow discovery, check both encrypted names on Wi-Fi and wait for a new
measurement after the match. Repeat with multicast blocked, withdrawal, a VPN,
handoff and a second hub. If a phone cannot browse, use a confirmed gpsd device
as the first donor to check the remaining network cases.
Do not record a phone donation pass from a gpsd test.
Permit measurement and sharing on both observers. Wait for fresh signed reports after consent.
Compare the map with the hub response for each device. Record the build, case, time, source, status,
confidence and outcome. Omit coordinates, network identifiers, credentials and session content.

| Case | Action | Expected result | DB coverage |
| --- | --- | --- | --- |
| 1. GPS phone | Start with only the phone. Bring the second observer online nearby. | The phone shows high-confidence GPS. Receivers inherit only after corroboration and show a larger uncertainty radius. | corroboration |
| 2. Two confined nodes | Boot both headless nodes from the candidate AnimaOS image on A. | Both show inherited positions with medium confidence. Neither becomes a donor. | corroboration, receiver results |
| 3. Separate networks | Put one receiver on B. Keep the other on A. | Only the receiver on A inherits from A. | corroboration |
| 4. Moving laptop | Move a laptop from A to B. Send fresh evidence on B, then reconnect to A. | The old network position disappears on change. A new position follows fresh evidence on the current LAN. | corroboration, network change |
| 5. Shared NAT | Route A and B through the same public address with different physical gateways. | A shared public address alone gives no inherited position on B. | — |
| 6. Conflicting cities | Simulate distant GPS fixes from the two observers on A. Restore agreement. | Each keeps its own measurement. Inheritance stops during disagreement and resumes after agreement. | conflicting |
| 7. VPN | Join A and B to one overlay and select the same VPN exit. | The overlay and exit do not establish physical proximity. | — |
| 8. Cloud hil | Replay a Hetzner metadata fixture for `hil-dc1` on a test VM. Compare it with an unverified host named hil. | The verified region gives approximate cloud placement near Hillsboro, Oregon. The name alone gives no verified location. | — |
| 9. Malformed lookup | Use a local lookup stub. Return truncated JSON, then out-of-range coordinates. | No invalid point appears. Metrics continue and the last valid fix ages normally. | — |
| 10. Offline hub only | Block internet access. Keep the hub and A reachable. Stop reports after confirming local placement. | Local observations work offline. The hub stops using expired network evidence and labels retained measurements last known. | offline, corroboration |
| 11. Reconnect | Disconnect a reporting laptop for six minutes. Reconnect with a new measurement and then replay an older one. | The new measurement becomes current. The older one cannot replace it. | clear, refreshed position only |
| 12. Expiry | Stop all reports. Inspect at five minutes and seven days from measurement. | At five minutes the direct fix becomes last known with low confidence. At seven days its coordinates and expiry disappear. | offline |
| 13. Revoke | Revoke OS permission on one observer. Deliver its withdrawal, then replay its previous fix. | The withdrawn fix stays absent. Dependent inheritance stops. Restoring permission alone does not restore sharing. | consent, sharing revocation only |
| 14. Disable | Disable automatic location on one observer, then enable it again. | Coordinates and sharing clear. Re-enabling waits for new evidence. | consent |
| 15. Pin and clear | Pin two devices. Age one automatic fix to five minutes. Clear both together, refresh the stale fix and retry. | The first request leaves both pins intact. The second removes both pins and keeps categories and automatic positions. | clear |
| 16. Legacy upgrade | Upgrade a disposable older hub with two measured devices, one opted out and pinned. | The allowed fix and manual pin survive. The opted-out fix is removed. Neither device starts sharing. | legacy |
| 17. Hub restart | Restart the hub after disabling sharing. Read the map from another signed-in client. | Consent and pins persist. Restart does not extend freshness or restore old sharing. | consent, schema recreation only |
| 18. Malicious donor | Send an unsigned matching observation, then a report for a different enrolment. | Neither can corroborate the phone or move the other device. | conflicting, unsigned evidence only |
| 19. Confined image | Inspect the booted daemon unit, effective privileges and outbound requests during a report. | The daemon remains unprivileged. Local gateway evidence works without a public location lookup. | — |
| 20. Account isolation | Sign out and try to read the map and clear a pin. Switch to an unrelated account without access to the first hub. | Requests without a session fail. No earlier account positions appear and the pin remains intact. | signed_out, unauthenticated requests |
| 21. Multiple hubs | Enrol separate receivers on two independent hubs on A. Supply both observers only to the first hub. Switch hubs twice. | Only the first hub resolves the receivers from those observers. No prior map appears on the other hub. | — |
| 22. 1,000 devices | Run the fleet fixture with two donors and 998 receivers. Read the map, clear all pins and read again. | Both reads return 1,000 distinct devices. All pins clear together and automatic positions remain current. | thousand |
