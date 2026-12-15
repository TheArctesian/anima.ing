# Self-hosted VPN exits

- From the operator, 2026-12-14, in the company VPN chat.
- Status is Framed. Serves Foundation and the Extensions workflow.
- The VPN plan can own exit routes, the extensions plan the switch, and the cloud machines proposal the provider connection.

## The idea

In Anima, select which computer carries this device's internet traffic. Show every running node with its exit readiness. Offer setup where the node can forward traffic. Also let the owner rent a Linux node in a chosen Vultr country and city using their own account. The operator runs Headscale and owns the nodes. A company application is unnecessary.

## Evidence and overlap check

On 2026-12-14, the VPN plan and VPN-001 to VPN-014 covered the Headscale network, enrolment and sites. The extensions plan covers optional features. The cloud machines proposal includes accounts owned by the operator (CVM-025 to CVM-027). The register and deferred list had no task for internet exits.

- The existing Go link passed both peer tests in `link/tunnel/peer_test.go`, direct and relayed. It dials individual streams. A connected link alone gives no system default route.
- The 92 policy tests in `deploy/headscale/tests/policy.test.ts` passed. The deployed policy template excludes automatic approval and autogroup selectors. Site validation rejects both default routes. Keep those checks. An exit needs its own explicit approval and a reviewed internet grant for permitted clients. The [Headscale route guide](https://headscale.net/stable/ref/routes/) describes this mechanism.
- A disposable Headscale 0.29.7 instance used a copy of the contract configuration, loopback listeners, a temporary database and a lab-only internet grant. Three userspace Tailscale processes used independent sockets. Two advertised exits. Neither appeared as eligible before approval. After approval of both default routes per exit, the caller selected each in turn. HTTPS requests for the Vultr region list returned 33 entries through both. The first peer received 18,316 bytes and the second 18,204 bytes in the first run. Clearing the selection left neither selected. In a repeat run, killing the selected exit made curl report SOCKS error 97. The caller retained that selection. Manually selecting the first exit restored HTTPS and clearing it worked again.
- The [Vultr region API](https://api.vultr.com/v2/regions) returned 33 regions in 20 countries. The availability check found vc2-1c-1gb in 30 regions. Honolulu, Johannesburg and Milan returned no vc2 plans. Other plan families were listed there. Query capacity again at purchase and show the selected plan and cost.
- A simulated provider accepted a create and dropped its reply. After a simulated restart, lookup by operation tag found the pending instance. An active instance waited for exit approval and online status. Duplicate matches stopped reconciliation. The test issued one create and removed the simulated instance.

## Narrowest version and when to stop

1. Use the existing hub device list and Headscale inventory. Match each device to its enrolled node ID. Keep separate states for link only, setup needed, awaiting approval, offline, available and selected. A phone or restricted host can be a client even when it cannot forward packets.
2. Reuse the existing enrolment broker with a dedicated exit operation. Authorize the node and preserve its approved site prefixes. Let the local Tailscale client advertise or select an exit. Read local status for the selected peer and exit options. Keep the selection per client. A separate Off action clears it. Keep packet forwarding in the OS and Tailscale.
3. Keep Vultr behind a small provider adapter. List countries and cities from the live catalogue. On explicit purchase, persist an operation ID before creating a VM. Bootstrap with a short-lived, single-use enrolment credential. Reuse the same node approval and selection flow. On an ambiguous reply, reconcile by tag and provider ID before retry. Show a billable node until deletion is confirmed. Disconnect and destroy are distinct actions.
4. Stop rollout if the selected exit drops and traffic silently takes the ordinary route, or if the operator loses access to the hub. The local test covered a SOCKS client on one Mac. Real OS routes, DNS, IPv6, independent public addresses, a live Anima session and actual cloud creation and deletion still need a two-host check.

## Open question

Should a failed exit wait for manual selection or switch automatically among exits the owner has approved? Start with manual selection.

## Reviews

- 2026-12-14. The operator specified self-hosting and reuse of running nodes. This supersedes the companion launcher. The lab used isolated processes and simulated billing operations.
