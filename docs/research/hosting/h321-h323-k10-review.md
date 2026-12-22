# Record: review of the K10 text of tasks H321 to H323 (version 0.13, proposed)

| Item | Value |
| --- | --- |
| Document | The read of the proposed version 0.13 of K10 [work-route.md](../../../contracts/work-route.md) (the subnet of each network, the cancel of an apply and its step line; tasks H321, H322 and H323 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md), HOST-069 to HOST-071) by a reviewer separate from its writer, as item 5 of R-918 and CON-001 ask for a change of K10. It adds no requirement (PLN-010). |
| Version | 3 (version 1, 2026-12-20: the first read; version 2: the re-read of the answers, Section 7; version 3: the confirmation of the changes after the re-read, Section 8) |
| Date | 2026-12-20 |
| Status | Review done, the answers re-read (Section 7), and the changes confirmed (Section 8). Verdict of the confirmation: ready to merge when the gates pass on GitHub; F18 to F22 are closed, and two new minor findings (F23, F24) do not block. The contract and the code are not changed. |
| Reviewed at | Branch `hosted/runtipi-apply` (PR #125) at `86510a052`, the commits `63159f27d` and `86510a052` on `origin/dev` |
| Scope | The diff `origin/dev...HEAD`: the K10 text, the K1 fields and the mutation, the code of the applications program, the daemon, the hub, the `anima` command and the client that the text describes. No Docker command and no machine. Docker and Linux facts come from their source, with the URL of each (Section 3). |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

- **The main line is sound.** The program serializes each apply and each way back with one exclusive lock of the
  store, from the read of the subnets in use to the start of `up`, so two items cannot get the same `/26`. The
  record `subnets.json` is private, small and strictly read. The point of the cancel (the `starting` message just
  before `up`) is clear, the race of a late cancel with the start has one result, and a cancel at that point
  restores the earlier final form. Only a person login can cancel; no API key and no MCP tool can.
- **A newer machine fails each apply on an older hub.** A daemon and a program of version 0.13 write the step
  line `start` with no check of the hub. An older hub refuses the whole report with `MALFORMED`, and the daemon
  ends the item as `orphan` after `up` has started. This is a blocker (F1).
- **Four points of the text do not hold** (F2 to F5): the hub promises "no change" for holders that cannot keep
  it; the stop `operator` now has two meanings, so `stopJob` cannot stop an apply after `start`; Compose does not
  always make a network again when its `ipam` changes; and the check of routes misses each route outside the
  main table, also the routes of the VPN of Anima.
- **Twelve minor points** (F6 to F17) are words that are not exact, an order that changes with task H61, the
  check of Anima OS after `starting`, and version skew of the K1 fields.

## 2. What was read

- K10 [work-route.md](../../../contracts/work-route.md): the header, Sections 6.4.1, 6.4.4 to 6.4.6, 6.4.12, 7
  (the cause list, the stops, the log lines of R-819), 12 to 14, 15.9.
- K1 [schema.graphql](../../../contracts/schema.graphql): `stopJob`, `ApplicationApply`, `cancelApplicationApply`,
  `ApplicationApplyCancel`.
- The program: `crates/anima-applications/src/final_form/subnets.rs`, `final_form.rs`,
  `control/apply.rs`, `control/apply/networks.rs`, `control/apply/link.rs`, `control/apply/records.rs`,
  `control/apply/health.rs`, `control/back.rs`, `control/wire.rs`, `execution.rs`, `execution/version.rs`,
  `execution/hosting.rs`, `execution/files.rs`, `execution/process/capture.rs`, `work/apply.rs`,
  `work/apply/version.rs`, `work/apply/records.rs`; the wire `crates/anima-applications-wire/src/lib.rs`.
- The daemon: `crates/daemon/src/applications/apply.rs`, `runtime/source_work/hosting/apply/cancel.rs`,
  `replies.rs`, `lease.rs`, `outcome.rs`.
- The hub: `crates/hub/src/work/jobs/application_apply/cancel.rs`, `lifecycle.rs`, `reporting.rs`, `results.rs`,
  `graphql.rs`, `jobs.rs`, `containers/graphql/apply/cancel.rs`, `fleet/access/guard.rs`,
  `fleet/access/guard/refused.rs`; `lifecycle.rs` of `origin/dev` for the older hub.
- The command line and the client: `crates/anima-cli/src/containers/applies.graphql`, `apply_status.graphql`,
  `apply/cancel.graphql`, `apply/progress.rs`; `apps/client/src/lib/hosting/compose/api.ts`,
  `apps/client/src/lib/hosting/installs/installs.ts`, `InstallRows.svelte`.
- The ranges of Anima: `deploy/compose.yaml`, [hub-runner.md](../../../contracts/hub-runner.md),
  [vpn-build.md](../../plans/vpn-build.md), [vpn-plan.md](../../plans/vpn-plan.md), the VPN setup procedure
  `docs/procedures/setup/vpn.md`, `crates/anima-jobs/src/network/deny.rs`.
- The rules of version skew: [daemon-push.md](../../../contracts/daemon-push.md),
  [hosting-application-configuration.md](../../../contracts/hosting-application-configuration.md),
  [hosting-application-history.md](../../../contracts/hosting-application-history.md),
  [daemon-and-hub-update-plan.md](../../plans/daemon-and-hub-update-plan.md) (ROL-070, OD-ROL-23),
  [design-spec.md](../../spec/design-spec.md) (UPD-015, R-604), [cli-mcp-plan.md](../../plans/cli-mcp-plan.md).

## 3. Facts that the findings use

| No. | Fact | Source |
| --- | --- | --- |
| X1 | The default address pools of the engine are `172.17.0.0/16` to `172.31.0.0/16` as `/16` and `192.168.0.0/16` as `/20`. | `libnetwork/ipamutils/utils.go` of [moby v28.0.0](https://raw.githubusercontent.com/moby/moby/v28.0.0/libnetwork/ipamutils/utils.go) |
| X2 | Compose 2.30 and earlier reuse an existing network of the project when its labels agree. They do not compare its configuration, so a changed `ipam` has no effect. | `resolveOrCreateNetwork` in [compose v2.30.0 create.go](https://raw.githubusercontent.com/docker/compose/v2.30.0/pkg/compose/create.go) |
| X3 | Compose 2.31 and later compare the label `com.docker.compose.config-hash` of the network with the hash of the file. A network with no such label (made by an earlier Compose) is reused. A network with a different hash is removed: Compose stops the containers of the project that use it, then removes the network. The engine refuses the removal while a container that is not of the project is connected. | `resolveOrCreateNetwork` and `removeDivergedNetwork` in [compose v2.31.0](https://raw.githubusercontent.com/docker/compose/v2.31.0/pkg/compose/create.go) and [v2.33.0](https://raw.githubusercontent.com/docker/compose/v2.33.0/pkg/compose/create.go) |
| X4 | The hash of a network is the hash of its whole configuration, `ipam` included. | `NetworkHash` in [compose v2.33.0 hash.go](https://raw.githubusercontent.com/docker/compose/v2.33.0/pkg/compose/hash.go) |
| X5 | Podman gives its first network `10.88.0.0/16` and each later network a `/24` of `10.89.0.0/16` to `10.255.255.0/24`, which includes `10.231.0.0/16`. | `default_subnet` and `default_subnet_pools` in [containers.conf.5.md](https://raw.githubusercontent.com/containers/common/main/docs/containers.conf.5.md) |
| X6 | Tailscale on Linux puts its routes, and each subnet route that it accepts, in the table 52, with a rule of priority 5270 that the kernel reads before the main table. | [router_linux.go](https://raw.githubusercontent.com/tailscale/tailscale/main/wgengine/router/osrouter/router_linux.go) |
| X7 | `/proc/net/route` lists the routes of the main table only. | `fib_route_seq_start` (`RT_TABLE_MAIN`) in [fib_trie.c](https://raw.githubusercontent.com/torvalds/linux/master/net/ipv4/fib_trie.c) |
| X8 | The engine cancels a download of layers when the last client that waits for it goes away. Layers that the engine already has stay. | [distribution/xfer/transfer.go of moby v28.0.0](https://raw.githubusercontent.com/moby/moby/v28.0.0/distribution/xfer/transfer.go) |

## 4. Findings

### F1 (blocker): a daemon and a program of version 0.13 fail each apply on an older hub

- **Finding.** The daemon sends `start_cancellable_v1` when its program answers `probe_cancel_v1`. It does not
  ask the hub. Then the program sends `starting`, and the daemon writes `application_apply step=start` and
  reports at once. A hub before version 0.13 knows four step codes and refuses each report whose log has a
  different line with `MALFORMED`, as K10 Section 7 says. The daemon reads that refusal as the end of the item,
  `failed` with the cause `orphan`. The program has already started `up`, and it reads nothing on the socket
  during `up`. Thus the new version runs, and the hub records a failed item and keeps the earlier version in its
  binding. This occurs at each apply, with or without a cancel.
- **Evidence.** K10 Section 7, lines 1453 to 1457 ("the hub refuses each other line with `MALFORMED`"), and
  Section 6.4.6, lines 797 to 804. `origin/dev:crates/hub/src/work/jobs/lifecycle.rs`, `APPLY_STEPS` (four codes)
  and `apply_lines`, called from the report check (lines 89 to 97). `crates/daemon/src/applications/apply.rs:48`
  and `:63` (the probe asks only the program). `crates/daemon/src/runtime/source_work/hosting/apply/replies.rs:46`
  to `:48` and `lease.rs:88` (`_ => return Err(End::Failed("orphan"))`). A newer daemon with an older hub is a
  case that the repository supports: K10 line 1507, K8 ("so a newer daemon can talk to an older hub",
  [daemon-push.md](../../../contracts/daemon-push.md) lines 282 and 400), ROL-070 (a hub that goes back to an
  older version), and OD-ROL-23 (stable applications that went out before the hub).
- **Change.** Let the hub say that it knows the cancel, as for `applicationConfigurationV1`
  ([hosting-application-configuration.md](../../../contracts/hosting-application-configuration.md), line 80):
  a hub of version 0.13 marks each `application_apply` that it gives (for example `cancel: "v1"` in the item).
  The daemon sends `start_cancellable_v1`, and writes the step `start`, only for a marked item; for each other
  item it sends `start`, as before. Add the rule to Section 6.4.6 and to the version rules of Section 7, and a
  test of the daemon with an item that has no mark.
- **Serves.** Predictable; Composable (one rule of capability for the hub and the daemon).

### F2 (important): the hub promises "no change" for a holder that cannot keep it

- **Finding.** K1 gives `cancellable` true for each item that waits or pulls, and the mutation says that the
  machine changes nothing. The hub does not know if the holder can cancel. A daemon before version 0.13 reads
  the stop `operator` as the stop of Section 7. A daemon of version 0.13 with a program before version 0.13 does
  the same (the state `Plain`). Each can end the item during `up` and leave the project changed. The second case
  is the usual state after a rollout of the daemon: an update through the hub replaces `anima-daemon` only, and
  only the administrator replaces the program. The operator then sees "Cancel", presses it, and gets a changed
  project and an item `stopped` that the screen shows as "Failed".
- **Evidence.** K10 Section 6.4.1, line 420 (the update through the hub replaces `anima-daemon` only), and
  Section 6.4.6, lines 816 to 818 (the text says this, but K1 does not).
  `crates/hub/src/work/jobs/application_apply/cancel.rs` (`cancellable` reads only the refusal and the stop).
  `crates/daemon/src/runtime/source_work/hosting/apply/cancel.rs:36` to `:52` (`Plain`).
  `apps/client/src/lib/hosting/installs/installs.ts:89`.
- **Change.** The daemon tells the hub in its claim that it and its program can cancel (it probes the program at
  the claim, or keeps the answer of the last probe). The hub gives `cancellable` true for a held item only when
  its holder said so, and refuses the cancel of a different held item with its own code (for example
  `NOT_CANCELLABLE`), with no change. An item that waits stays cancellable. Say in K1 and on the screen that
  "Cancel" can only stop an item that no machine holds when the machine is older.
- **Serves.** Predictable (the field tells the truth).

### F3 (important): the stop `operator` now has two meanings

- **Finding.** `stopJob` records the stop `operator` for each job, also an `application_apply`. A daemon of
  version 0.13 reads that stop as a cancel, and drops each stop `operator` after `starting`. Thus `stopJob` can no
  longer stop the wait for health, which can last until the limit of 1,800 seconds. The hub accepts that
  `stopJob`, records the stop and shows the item as stopping, but nothing stops. The K1 text of `stopJob` and the
  stop rule of Section 7 do not say this. Also, the hub keeps the first stop of an item and sets `expired` only
  when no stop is recorded, so a dropped cancel hides a later stop from the hub.
- **Evidence.** `crates/hub/src/work/jobs/graphql.rs:194` (`stop`, the resolver of `stopJob`) and
  `crates/hub/src/work/jobs.rs:355`. `cancel.rs:50` of the daemon (`(Self::Asked | Self::Sent | Self::Starting, StopReason::Operator)
  => None`). K1 `stopJob` (schema.graphql, line 7241: "tell its live holder to stop on the next report"). K10
  Section 7, lines 1493 to 1496. `crates/hub/src/work/jobs/lifecycle.rs:125` and `:256` to `:266`.
- **Change.** Give the cancel its own stop reason in Section 7, `cancel`, which the hub sends only to a holder
  that said that it can cancel (F2). The stop `operator` keeps the rule of Section 7 for each holder: it ends the
  wait for health with no change of the project. Let `cancelApplicationApply` replace a recorded `cancel` by a
  later stop of a different reason. If the writer keeps one reason, the K1 text of `stopJob` and Section 7 must
  say that `stopJob` of an `application_apply` is a cancel, and the hub must refuse it with `PROJECT_STOPPED`
  after the step `start`.
- **Serves.** Predictable; Unix philosophy (one reason, one purpose).

### F4 (important): Compose does not always make a network again when its `ipam` changes

- **Finding.** The text says that an update of a project whose network has a subnet of the engine gives that
  network a subnet of the range, and that "Compose makes the network again during the start". This is false for
  Compose 2.23.1 to 2.30 (X2), the versions from the lowest that the program accepts, and for each network that
  a Compose before 2.31 made, also under a later Compose (X3). In these cases the network keeps the subnet of
  the engine, and `subnets.json` records a subnet that the engine does not have. The next item takes the record
  as true. Under Compose 2.31 and later with the label, Compose stops the containers itself and removes the
  network (X3, X4). If a container that is not of the project is connected to it (for example a reverse proxy
  that the administrator connected by hand), the removal fails after the stop, `up` fails, and the project stays
  stopped. The order of Section 6.4.6 has no restart of the earlier version for this case.
- **Evidence.** K10 Section 6.4.4, lines 677 to 679. `crates/anima-applications/src/start.rs` (`LOWEST_COMPOSE`
  is 2.23.1). `crates/anima-applications/src/work/apply.rs` (`final_form_of` gives a subnet with no read of the
  existing networks of the project). X2, X3, X4.
- **Change.** Before the plan, read the subnet of each existing network of the project (the program already
  reads each network of the engine). For a network that exists with a different subnet, write no `ipam` for it
  in this item and record no subnet for it, until the network is made again (a removal, or a later item that
  removes it with its own step). Or raise the lowest Compose to 2.31 and check, before the stop, that no
  container outside the project is connected. Write the chosen rule in Section 6.4.4 for each version of Compose.
- **Serves.** Predictable (the record tells the truth).

### F5 (important): the check of routes misses each route outside the main table

- **Finding.** On Linux the program reads `/proc/net/route`, which lists the main table only (X7). Tailscale puts
  each subnet route that it accepts in the table 52, which the kernel reads before the main table (X6). The VPN
  of Anima uses Tailscale clients with `--accept-routes` and approved subnet routes of a site. strongSwan
  (table 220) and WireGuard tools with `Table = auto` also keep routes outside the main table. A subnet of
  `10.231.0.0/16` that a remote network uses is thus not seen. The container network then takes addresses that
  the machine sends to the tunnel, or containers cannot reach that remote network. On a Mac the program reads no
  route, although the engine of Docker Desktop sends the traffic of the containers through the routes of the
  Mac. A recorded subnet that a later route overlaps is kept with no line in any log. The text says "the check
  below does" protect a machine that uses the range: on these machines it does not.
- **Evidence.** K10 Section 6.4.4, lines 650 to 665 and 675 to 676.
  `crates/anima-applications/src/control/apply/networks.rs:60` to `:72`. The VPN setup procedure
  `docs/procedures/setup/vpn.md` (lines 486, 491 and 1030 to 1037: `--accept-routes`) and
  [vpn-plan.md](../../plans/vpn-plan.md) line 415 (the approved routes of a site). X6, X7.
- **Change.** On Linux read the routes of each table (a netlink dump of `RTM_GETROUTE` with each table, or
  `/proc/net/fib_trie`), not only the main table. On a Mac read the routes of the Mac (`NET_RT_DUMP`). When a kept
  subnet overlaps an address or a route, write `subnet=overlap` to the log of the program and show it in the
  readiness of the machine. Change the sentence "the check below does" to say what the check reads.
- **Serves.** Predictable.

### F6 (minor): "reason" where Section 7 says "cause"

- **Finding.** Section 6.4.6 says that a cancelled item that waits is "`stopped` with the reason `cancelled`".
  Section 7 calls `cancelled` a cause. Also, `stopJob` of an item that waits gives the reason `operator`, and the
  cancel gives `cancelled`, so one act has two results in K1.
- **Evidence.** K10 lines 789 to 790 and 1422. `lifecycle.rs:256` to `:264`; `application_apply/cancel.rs`
  (`asked`).
- **Change.** Write "with the cause `cancelled`", and say what `stopJob` of an item that waits gives.

### F7 (minor): who may cancel is not exact

- **Finding.** The text says "a login or a browser session only, as for `stopJob`". The code uses `person_only`,
  which also lets a command-line token of a person cancel (this agrees with the H92 amendment of Section 6.4.12),
  and refuses an API key and a builder. Section 6.4.12 has no row for the cancel.
- **Evidence.** `crates/hub/src/fleet/access/guard.rs:275`; `crates/hub/src/fleet/access/guard/refused.rs:149`;
  K10 lines 786 to 787 and Section 6.4.12.
- **Change.** Write "a person login (a login, a browser session or a command-line token), never an API key, an
  MCP tool or a builder", and add one sentence below the table of Section 6.4.12.

### F8 (minor): the point of the cancel moves when task H61 adds the copy

- **Finding.** The text makes the point of the cancel "the stop of the project: the start of the Compose command
  `up`". The order of Section 6.4.6 has a separate stop before the copy ("stop the project; copy; start"), and a
  stop during the copy is an exception of its own. The copy step is not built (task H61, OD-HOST-75, OD-HOST-76),
  so today the two points are the same. When the copy is built, `starting` must come before the stop of the
  copy step, or a cancel during the copy has two rules.
- **Evidence.** K10 lines 748 to 749, 771 and 782 to 783. `crates/anima-applications/src/work/apply/version.rs`
  (no stop or copy step).
- **Change.** Write "the point of the cancel is the first step that changes the project: today the start of
  `up`; with the copy of this section, the stop before the copy".

### F9 (minor): on Anima OS a check comes after `starting`

- **Finding.** The text says that the program sends `starting` "after each other check of the item". On Anima OS
  the program asks the maintenance lock (`Dispatch::begin`) after `starting`. When the lock is busy the item fails
  `hosting_busy`, with no change, although the hub refused the cancel with `PROJECT_STOPPED`.
- **Evidence.** `crates/anima-applications/src/execution.rs:200` to `:207`;
  `crates/anima-applications/src/execution/hosting.rs:30` to `:36` (Linux only).
- **Change.** Send `starting` after the admission of the dispatch, or write the exception in the text.

### F10 (minor): the sentence "No file of the machine other than the two files of the item is opened"

- **Finding.** Section 6.4.4 ends its steps with this sentence. For version 0.13 the program also reads the
  `subnets.json` of each other application, `/proc/net/route`, the interfaces and the networks of the engine.
- **Evidence.** K10 line 592; `networks.rs:18` to `:31` and `:108` to `:125`.
- **Change.** Write "No file from the hub other than the two files of the item is read; for the subnets the
  program also reads the facts of the machine that the paragraph below names".

### F11 (minor): the reasons for the range

- **Finding.** Podman gives `/24` networks from `10.89.0.0/16` to `10.255.255.0/24`, which includes `10.231`
  (X5); the text names only `10.88`. A Podman network with no running container has no interface, so the program
  does not see it, and Podman can later take the same subnet. Anima OS runs imported Podman applications
  (K10 line 305). The reviewer found no source in the repository for "Runtipi uses `10.128`".
- **Evidence.** K10 lines 650 to 654 and 305. X5.
- **Change.** Name the pools of Podman, and on Anima OS read the networks of Podman too, or say that the check
  does not see them. Give the source of the Runtipi range or remove it.

### F12 (minor): IPv6 is not named

- **Finding.** The program gives an IPv4 subnet only. A file cannot ask for IPv6, but an engine with IPv6 on in
  its default network options gives each network an IPv6 subnet of its own pools.
- **Evidence.** K10 lines 656 to 663; `final_form.rs` (`ipam()` writes one IPv4 entry).
- **Change.** Add one sentence: the program gives no IPv6 subnet; the engine chooses it as before.

### F13 (minor): a cancelled first install leaves a folder that the program lists as installed

- **Finding.** A cancel of a first install after the pull leaves the folder of the application with
  `pulled.json` and `subnets.json`. The program lists an application as installed when it has files or pulled
  images, as after a failed first install. The text says that these records stay, but not that the application
  then is in the list of the machine with no final form. Layers of a cut pull stay in the engine (X8).
- **Evidence.** `crates/anima-applications/src/control/apply/records.rs:35`; K10 lines 810 to 815.
- **Change.** Say what K1 shows for such a folder, or let the cancel of a first install remove the folder of the
  application when it has no final form.

### F14 (minor): one bad record stops each apply of the machine

- **Finding.** The program reads the `subnets.json` of each other application, and one record that it cannot read
  stops the plan of each apply and each way back on the machine. This is safe (no subnet is given two times on a
  guess), but the text gives no cause and no remedy for the administrator.
- **Evidence.** `networks.rs:106` to `:125`; `records.rs:63` to `:73`.
- **Change.** Name the cause (for example `record_unreadable` with the UUID in the log of the machine) and the
  remedy (remove the record of that application, or remove the application).

### F15 (minor): `pull_and_start` "then means the pull only"

- **Finding.** With the step `start`, the step `pull_and_start` also covers the checks after the pull, the read of
  the networks, the writes of the records and the staging of the final form.
- **Evidence.** K10 lines 1455 to 1457; `control/apply.rs` (`execute`).
- **Change.** Write "then means the steps before the start: the pull and the checks after it".

### F16 (minor): the K1 fields that each read selects

- **Finding.** The `anima` command and its MCP tools (`anima_application_apply_status`,
  `anima_application_applies`) always select `queuedAt`, `step`, `cancellable` and `cancel`. The client selects
  them also in `queueApplicationApply` and `queueApplicationApplyFromRepository`. On an older hub each such
  document fails its check before it runs, so a newer desktop application cannot install on an older hub. No rule
  of the repository asks a newer client to work with an older hub (UPD-015 and R-604 are for an older client), but
  K8 and the history contract keep a fallback for reads of each day.
- **Evidence.** `crates/anima-cli/src/containers/applies.graphql`, `apply_status.graphql`;
  `apps/client/src/lib/hosting/compose/api.ts:16` to `:48`. [daemon-push.md](../../../contracts/daemon-push.md)
  line 1350; [hosting-application-history.md](../../../contracts/hosting-application-history.md) line 122.
- **Change.** Keep the new fields out of the two queue mutations and read them with the status query, or retry
  once without them, as the history contract does. This is K1, not K10.

### F17 (minor): no acceptance text for version 0.13

- **Finding.** Section 14 has no entry for version 0.13, and the header says "proposed".
- **Evidence.** K10 line 7 and Section 14 (line 1732).
- **Change.** Add the entry with the ruling that accepts the text, after the changes of this record.

## 5. What holds

| Question | Result |
| --- | --- |
| Two items at the same time | Safe. `Executor::open` takes an exclusive lock of the store with no wait (`execution/files.rs:71`); a second apply or way back gets `busy`. The lock is held from the read of the subnets to the start of `up` and released before the wait for health (`control/apply.rs:74`). |
| The record file | Safe. `files/` is private and no mount can name it. The program reads at most 8 KiB with no link (`openat2` on Linux), refuses an unknown field, more than 32 entries, a subnet that is not a `/26` of the range, and two entries with one name or one subnet (`final_form/subnets.rs:190` to `:220`). It writes with a temporary file and a rename, mode `0600`. |
| Anima ranges | No overlap: the hub networks are `172.30.0.0/24` to `172.30.6.0/24` (`deploy/compose.yaml`, the runner `172.30.6.0/24`), Headscale `172.29.250.0/24`, the VPN `100.64.0.0/10`. The deny lists of private ranges block egress only. |
| Common ranges | `10.231` is not a default of the engine (X1), of common home routers or of Docker Desktop. It is in the pools of Podman (F11). |
| The race of a cancel and `starting` | One result. After `starting` the program drops a late `cancel` (`control/apply/link.rs:82`); the daemon takes `starting` also after it sent `cancel`, and K1 then shows the cancel as refused. |
| "No change" before `starting` | Holds for the project. A cancel at `starting` makes `version::apply` restore the earlier final form, or remove it at a first install (`execution/version.rs:71`). The cut pull leaves complete layers (X8), as the text says. |
| Actors | Only a person can cancel: `person_only` (`guard.rs:275`), the root in `API_KEY_REFUSED_ROOTS` (`refused.rs:149`) with its test, and no MCP tool, as [cli-mcp-plan.md](../../plans/cli-mcp-plan.md) says. |
| Older daemon or program | As the text says (lines 816 to 818), apart from what K1 promises (F2). |
| Linux code | Read by hand: `routes()` (`networks.rs:60`), `subnets::routes` (compiled also in the tests on a Mac), the order of the bytes of `/proc/net/route`, and `execution/hosting.rs`. No fault found apart from F9. The reviewer could not build for Linux on this Mac (no Linux target installed); Clippy for macOS passes (`cargo clippy -p anima-applications --all-targets -- -D warnings`). The Linux jobs of the workflow `gates` are the proof. |

## 6. Verdict

Accept after the listed changes. F1 must change before the K10 text goes to its ruling: with it, each apply of a
machine of version 0.13 on an older hub fails after the start. F2 to F5 change the K10 text and the K1 text, and
F1 to F3 have one remedy: a mark of capability from the hub and from the daemon. F6 to F17 can change in the same
commit or in a later version.

No finding goes to [security-findings.md](../../security-findings.md): none opens a way for an actor that the
contract does not permit. The reviewer approved nothing and changed no contract and no code.

## 7. Re-read (2026-12-20)

The reviewer read the answers ([h321-h323-k10-review-answers.md](h321-h323-k10-review-answers.md)) and the diff
`2f0144092..d4b5c4581`: the commits `eb37843ce`, `7e3ad63af`, `95d429339`, `cc899f5b6`, `3e33430bc` and
`d4b5c4581`. The merge `b1d2f288e` of `origin/dev` changes none of the files of this review.

### 7.1 The findings of version 1

| Finding | State | Note |
| --- | --- | --- |
| F1 | Closed | The daemon starts as cancellable only an item with `applicationApplyCancelV1` (`crates/daemon/src/applications/apply.rs:66`), and an older hub gives no such item. The claim and the mark are in one transaction of the hub (`claiming.rs:28`, `hosting.rs:250`). |
| F2 | Closed | `NOT_CANCELLABLE`, and `cancellable` reads the mark of the attempt (`store/hosting/cancel.rs:24`). A race remains: F20. |
| F3 | Closed | The stop `cancel` goes only to a marked attempt, `operator` keeps Section 7, and a later stop replaces a `cancel` (`lifecycle.rs:279`). An older daemon never gets `cancel`: it sends no mark, so its attempts have none. Its storage: F18. |
| F4 | Closed | A network that the engine has keeps the subnet that it has (`final_form/subnets.rs`, `existing`). One path back to the hazard: F22. |
| F5 | Closed as text | Each table of `/proc/net/fib_trie` is read. The Mac and the readiness are now named limits, which the reviewer accepts. The log line `subnet=overlap` that takes the place of the readiness is wrong at each apply: F21. |
| F6 to F15, F17 | Closed | As the answers say. F13 as text: accepted. |
| F16 | Not taken; the reason holds | The client maps an unknown field to `UNSERVED` ("This hub is older than this application", `apps/client/src/lib/hub/error.ts:115`), which R-790 accepts. The hub checks a document before it runs it, so no install is queued in part. No rule asks `anima` to read again on an older hub. |

### 7.2 New findings

#### F18 (important): the stop `cancel` in `jobs.stop_reason` breaks ROL-034

- **Finding.** Migration 2238 lets `jobs.jobs.stop_reason` hold `cancel`. The hub before it reads that column with
  `read_word::<StopReason>`, which has no `cancel`, and each read of such a row fails with `Unreadable`. Thus the
  previous hub cannot use the database while a cancel is open, against ROL-034 and the way back of ROL-070. 2238
  is not in `NOT_COMPATIBLE`, as 1134 is for the same kind of change. The check `rol-034` of the gate `versions`
  sees this only with such a row in its data.
- **Evidence.** `crates/hub/migrations/2238_application_apply_cancel.sql`; `crates/hub/src/work/jobs/store/job_row.rs:123`
  to `:127` and `store.rs:45`; `crates/hub/src/fleet/rollout/ledger.rs:7` to `:12`; ROL-034 and ROL-070 of
  [daemon-and-hub-update-plan.md](../../plans/daemon-and-hub-update-plan.md).
- **Change.** Keep the cancel out of `stop_reason`: for example a column `asked_at` in
  `application_apply_cancel_offers`, from which the hub writes the stop `cancel` in its answer; `stop_reason` stays
  null. Or name 2238 in `NOT_COMPATIBLE` and in the record of the release (ROL-036).

#### F19 (important): migration 2238 has no row in K2, and its number is taken

- **Finding.** `contracts/database.md` (K2) gives each migration of `jobs` outside its range 0980 to 0999 a row:
  1130 to 1134, 2218, 2219 and 2224. 2238 has none, so it is in the range of Projects (2200 to 2299) with no
  owner, against the rule of the ranges (CON-004). The branch `origin/feat/atlas-resolution` (claim
  `d18-atlas-resolve`) already has `2238_map_reporting.sql`; the second branch to merge gets two migrations with one
  version.
- **Evidence.** `contracts/database.md`, "Rules" and the rows 1130 to 1134, 2218 to 2219 and 2224;
  `git ls-tree origin/feat/atlas-resolution crates/hub/migrations/`.
- **Change.** Move the migration to 1135, after the migrations of `jobs` for hosting (1130 to 1134) and before
  `os_updates` (1140), and add its K2 row: the changed check of `stop_reason` (if F18 keeps it) and the table
  `application_apply_cancel_offers`. Item 5 of R-918 permits this change of K2; name it in the commit.

#### F20 (minor): a marked item can start plain, and the hub then takes a cancel that it cannot keep

- **Finding.** The daemon probes the program at the claim and again at the start. When the second probe fails (the
  program was replaced, or the probe timed out), a marked item starts plain. The daemon writes no step `start` for a
  plain start, so during `up` the hub still gives `cancellable` true and takes the cancel, and the daemon drops it.
  The project changes after the hub answered that it would not.
- **Evidence.** `crates/daemon/src/applications/apply.rs:66`;
  `crates/daemon/src/runtime/source_work/hosting/apply/cancel.rs:52` (`Plain` drops `cancel`); K10 line 841.
- **Change.** For a marked item whose second probe fails, the daemon writes the step `start` before it sends the
  plain start, so that the hub refuses with `PROJECT_STOPPED`; or it ends the item before the start with no
  change. Write the rule in place of "else it sends the start of Section 6.4.1 and drops a stop `cancel`".

#### F21 (minor): the note `subnet=overlap` is written for each network that exists

- **Finding.** The table `Local` of `/proc/net/fib_trie` lists the address of the gateway of each bridge
  (`/32 host LOCAL`) and its broadcast address (`/32 link BROADCAST`). For a network that exists with its recorded
  `/26`, these blocks overlap it and are not equal to it, so `existing` notes `overlap` at each apply of each
  installed project. The test of the trie has a `/32 host LOCAL`; the test of an existing network has no such block.
  The note is the one signal that F5 keeps, and it then says nothing.
- **Evidence.** `crates/anima-applications/src/final_form/subnets/routes.rs:10` to `:31` (only `THROW` is left out);
  `final_form/subnets.rs:227`; `src/tests/subnets.rs:116` and `:211`.
- **Change.** Leave out the routes `LOCAL`, `BROADCAST`, `MULTICAST` and `ANYCAST` in the parser (the program reads
  the addresses from the interfaces), and add a test of an existing network with the entries of its bridge.

#### F22 (minor): the remedy of an unreadable record brings back the hazard of F4

- **Finding.** For an unreadable record, K10 tells the administrator to remove that application or its
  `files/subnets.json`. With no record, each network of that application that exists with a subnet of the range
  takes the branch `engine`: the final form gives no `ipam`. The network was made with that `ipam`, so its
  configuration hash changes, and Compose 2.31 and later stop the project and make the network again (X3, X4).
- **Evidence.** K10 lines 710 to 713; `final_form/subnets.rs:235` (`None => (None, vec![Note::Engine])`).
- **Change.** A network that exists with one IPv4 subnet that is a `/26` of the range and no record gives that
  subnet again and records it. Or name only the removal of the application as the remedy.

### 7.3 The migration and K2

Yes: 2238 needs a row in [database.md](../../../contracts/database.md), as 2218 and 2224 have, and a number that is
free (F19). The row must name the table `application_apply_cancel_offers` and, if F18 keeps it, the change of the
check of `stop_reason`.

### 7.4 Verdict of the re-read

Accept the K10 text after the changes of F20 and F22, which are two sentences of Sections 6.4.6 and 6.4.4. F18
and F19 must change before the branch merges, in the migration and in K2, not in K10. F21 is a change of code only.
The reviewer approved nothing and changed no contract and no code.

## 8. Confirmation after `d0f2d994a` (2026-12-20)

The reviewer read Section 3 of the answers ([h321-h323-k10-review-answers.md](h321-h323-k10-review-answers.md))
and the diff `9503b71c6..d0f2d994a`: the commits `5f392ff41`, `dc610c250`, `35bb06864`, `5e9f33bf6`, `b7088ab22`,
`3c126c9a7` and `d0f2d994a`. The reviewer ran these tests on this Mac, with a throwaway PostgreSQL 17 of
`quality/bin/with-postgres.ts`:

- `cargo test -p anima-hub --test it jobs::application_apply`: 57 passed, the seven tests of `cancel.rs` among them,
  also `host_070_the_hub_before_1135_reads_each_row_while_a_cancel_is_open`;
- `cargo test -p anima-hub --test it listening::way_back`: 4 passed (ROL-070, the names of `NOT_COMPATIBLE`);
- `cargo test -p anima-applications --lib subnets`: 14 passed, the two new tests of F21 and F22 among them.

The daemon code of F20 is in `runtime::source_work`, which compiles on Linux only (`runtime.rs:22`). The reviewer
read it by hand. Its socket test is ignored like its neighbours; the job of `os-checks.yml` runs
`cargo test -p anima-daemon --lib source_work:: -- --include-ignored` in a Linux container, so GitHub runs it.

### 8.1 The findings of the re-read

| Finding | State | Evidence |
| --- | --- | --- |
| F18 | Closed | The cancel of a held apply is `asked_at` of its row in `jobs.application_apply_cancel_offers` (`store/hosting/cancel.rs:56`). `stop_of` gives the stop of Section 7 first, else `cancel` when `asked_at` is set and a machine holds the item (`application_apply/cancel.rs:142`). It is the one source of the stop of each answer (`reporting.rs:179`) and of the release of a file (`application_apply.rs:278`, under the lock of the row). The check of `stop_reason` is that of 0980 (`0980_jobs_schema.sql:44`), and no migration of the branch changes it, so the database refuses `cancel` there. Section 8.2 gives the analysis of the hub before 1135. |
| F19 | Closed | `1135_jobs_application_apply_cancel.sql`; its K2 row after 1134 (`database.md:40`); the commit `5f392ff41` names item 5 of R-918. Section 8.3. |
| F20 | Closed | `plain_though_marked` (`applications/apply.rs:165`) and `confirm_start` (`apply.rs:178`): the report of `pull_and_start`, then `Cancel::started(false)` and the report of `start`, then the plain start. A stop `cancel` in the first answer still meets `BeforeStart` and ends the item `cancelled` with no change; in the second answer it meets `Plain` and is dropped; `StagedApply::start` holds the start only for a stop other than `cancel`. The hub refuses with `PROJECT_STOPPED` after `start` (`PROJECT_STOPPED`, `application_apply/cancel.rs:23`), and its test passes. |
| F21 | Closed | `LEFT_OUT` (`subnets/routes.rs:8`) has `THROW`, `LOCAL`, `BROADCAST`, `MULTICAST` and `ANYCAST`; the test of an existing network with the route, the gateway and the broadcast of its bridge has no note. One limit stays, and the reviewer accepts it: a route `local` of a whole prefix (`ip route add local <prefix> dev lo`) is now left out, and it is not an address of an interface. It is rare on a machine that runs Anima. |
| F22 | Closed | `existing` (`final_form/subnets.rs:228`): with no recorded subnet that the engine has, a network with one IPv4 subnet that is a `/26` of the range gets it again, and the record takes it. Section 8.4. |

### 8.2 F18: the hub before 1135 on a database migrated to 1135

- **The rules.** ROL-034 says that a migration can add, and must not remove or change what the previous hub reads
  ([daemon-and-hub-update-plan.md](../../plans/daemon-and-hub-update-plan.md)). ROL-070 says that an older
  `migrate` keeps a ledger row of a newer release that obeys ROL-034. `NOT_COMPATIBLE`
  (`fleet/rollout/ledger.rs:12`) holds only 1134: each other migration of the program is named, with its checksum,
  in `public.anima_compatible_migrations` (K2 0941), and an older `migrate` keeps an unknown row only when it is
  named so. 1135 is not in the list, so it is named, and the way back keeps it. That is correct only when 1135
  obeys ROL-034. It does: it only makes a table.
- **What the hub before 1135 reads strictly.** `git grep StopReason origin/dev -- crates/hub/src` gives one read
  of a stop from the database: `read_word::<StopReason>` of `stop_reason` (`store/job_row.rs:126` on
  `origin/dev`). The database cannot hold `cancel` there (F18 row). The newer hub writes `reason` `cancelled` and
  a result with the cause `cancelled`: the older hub reads `reason` as text, and its `host_cause` gives `unknown`
  for a cause that is not in its `HOST_CAUSES` (`results.rs` of `origin/dev`). The audit entry of a cancel has the
  action `cancel`, which the older hub knows, and a change `{"stop":"cancel"}` that it does not parse. No read of
  the older hub fails.
- **A job that looks held forever.** No. A host item is never in `ended_leases` (`store.rs:140`,
  `kind <> 'host'`): a held host item ends by its report, or by `over_time` as `orphan` (`reporting.rs:294`), on
  each hub. A daemon of version 0.13 that cancelled reports `stopped` with the cause `cancelled`; the older hub
  accepts it (its `lifecycle::reported` asks no stop for a `stopped` report) and keeps the cause `unknown`.
- **Files after a cancel.** On the newer hub, no: the release of a file asks `stop_of`. On the older hub the
  cancel is not seen: if the daemon did not read the stop `cancel` before the way back, it takes the files and the
  apply goes on with no cancel. That is the loss of a function of the newer release on the way back, not a read
  that fails, and ROL-034 permits it. When the newer hub comes back while the machine holds the same attempt,
  `asked_at` counts again.
- **The test.** It is real for what it claims, and it passes. It reads each `stop_reason` with a copy of the
  stop reasons of the older hub, while the cancel is open and after a later `stopJob`. It does not run the older
  hub: the check `rol-034` of the gate `versions` does, with its own data and no open cancel. The check of 0980
  gives the same guard in the database. The test fails if a later change adds `cancel` to that check and writes
  it.
- **Remark.** The commit `b7088ab22` and the comment in `facts_in` (`application_apply/cancel.rs:220`) speak of
  an apply that "waits again after a lost lease". A host item never waits again: `ended_leases` leaves it out, a
  host refusal ends `failed` (`lifecycle::reported_state`), and a lost answer to its claim ends `orphan`
  (`lifecycle::answer_lost`). The check `is_held` is thus only a guard, and changes nothing.

### 8.3 Migration 1135 and K2

- **Free on each remote branch.** After `git fetch origin` (`origin/dev` at `c94035f0d`), `git ls-tree` of
  `crates/hub/migrations/` on each of the 1,302 refs `origin/*` shows no file `1135_` to `1139_`. In 1130 to
  1149 the refs hold only 1130 to 1134 and 1140. `origin/hosted/runtipi-apply` (`86510a052`) holds neither 2238
  nor 1135: no pushed ref ever held 2238. Only a local database of the writer can hold 2238; such a database must
  be made again.
- **The range.** The range of `work/jobs` in K2 is 0980 to 0999 (`database.md:82`). 1135 is outside it, as 1130
  to 1134 are, and K2 gives it its own row, as it does for them. No range of a different domain holds 1135
  (1100 to 1119 `fleet/bots`, 1140 to 1159 `fleet/os_updates`; 1120 to 1128 are rows of `work/hosting`). The
  range still has free numbers (0986 to 0988, 0994); F19 asked for 1135, and the reviewer accepts it with its
  row. The row names the table, its columns, that the check of `stop_reason` does not change, and "only adds
  (ROL-034)".
- **Rights.** `anima_runtime` gets its rights on the new table from the default privileges of 0001, as for 1130 to
  1134.

### 8.4 F22: can one `/26` go to two applications?

No, for networks that exist. The branch gives the subnet that the engine already holds for that same network
(`<project>_<name>`), and the engine refuses a pool that overlaps a pool that it holds in the same address space
(`allocateSubnetL` returns `ErrPoolOverlap`;
[moby v28.0.0 address_space.go](https://raw.githubusercontent.com/moby/moby/v28.0.0/libnetwork/ipams/defaultipam/address_space.go)).
The program puts each subnet of each network of the engine into what a new subnet must not overlap
(`control/apply/networks.rs:33`), so a network that Compose makes never gets it. The lock of the store serializes
the applies. The name of a managed project is `anima-` and 32 hexadecimal digits (K10 Section 6.4.6), with no
`_`, so the networks of two managed applications cannot have one name. Two records can name one `/26` only after
a person starts a project outside Anima from an old final form while a different application recorded that
`/26`; even then the plan reads both as in use, and no network that exists gets it a second time. The program
reads only the IPv4 subnets of a network (`Block::parse`), so a network with one IPv4 `/26` and an IPv6 subnet
of the engine takes the branch, as the text says ("one IPv4 subnet").

One limit stays: "which only the program gives" is not true on an engine whose `default-address-pools` give `/26`
networks in `10.231.0.0/16`. Such a network, made with no `ipam`, would get one, and Compose 2.31 and later would
make it again (X3, X4). The reviewer accepts this as a limit of a rare setting; no change is needed.

### 8.5 The K10 text and the code

- **Section 4.** The claim member, the mark of the attempt, and the removal of the member before the program agree
  with the code. The sentence "a daemon of version 0.13 on an older hub writes no step `start`" holds for an item
  that the older hub gave; F23 is the case of an item that a newer hub gave.
- **Section 6.4.4.** The list of route types that are left out and the branch of F22 agree with `routes.rs` and
  `existing`. The remedy of an unreadable record agrees with the new test.
- **Section 6.4.6.** The refusals and their order (`ENDED`, `PROJECT_STOPPED`, `NOT_CANCELLABLE`,
  `application_apply/cancel.rs:114`), the cancel of an item that waits, "a later stop of a different reason
  replaces a recorded `cancel`" (`stop_of`, `lifecycle.rs:266`), and the plain start of a marked item (F20) agree
  with the code. The text says that the hub "records the stop `cancel`"; it does not say where, which is correct
  for K10, and K2 names the table.
- **Section 7.** The reason `cancel`, the line of the step `start` with its two cases, and "the hub keeps the first
  stop of an attempt, but a later stop of a different reason replaces a `cancel`" agree with the code.
- **Section 14 and the header.** Both name the read and the re-read; version 0.13 stays proposed and not
  accepted. The ruling that accepts it is for the operator.

### 8.6 New findings

#### F23 (minor): an apply that a newer hub marked ends `orphan` on the way back to an older hub

- **Finding.** On the way back to a hub before version 0.13 (ROL-035 in the first 5 minutes, or ROL-070 with
  `anima-local-hub`), a machine can hold an `application_apply` that the newer hub gave with the member
  `applicationApplyCancelV1`. The daemon then writes the step `start`: at `starting`, or before the plain start
  since F20. The older hub knows four steps only, and refuses each report with `start` as `MALFORMED`; the daemon
  ends the item `orphan`. After `starting` the command `up` has begun: the project changes, and the hub shows the
  apply `failed` with the cause `orphan`. This is the result of F1, in this one case. Section 3 of the answers
  says that on the older hub the item "ends as it would with no cancel": that is true, but that end is `orphan`,
  also with no cancel.
- **Evidence.** `crates/daemon/src/runtime/source_work/hosting/apply/replies.rs:47` and `apply.rs:188` (the step
  `start`), `apply/lease.rs:88` (a refusal gives `orphan`); `APPLY_STEPS` in `lifecycle.rs` of `origin/dev`
  (line 278: `fetch_files`, `stage`, `pull_and_start`, `check_health`).
- **Change.** Name the limit in K10 Section 4 or 6.4.6: on the way back to a hub before version 0.13, an item that
  the newer hub gave with the member and that a machine still holds can end `orphan` at its step `start`. Or the
  daemon sends a report again, once, with no line `start`, when the hub refuses it with `MALFORMED`. It does not
  block the merge: it needs a way back while an apply runs.

#### F24 (minor): no test shows that the files of an apply with an open cancel are not released

- **Finding.** `take_application_file` now asks `stop_of` in place of `job.stop` (F18). No test opens a cancel and
  then asks the file `compose_file`: the seven tests of `cancel.rs` take no file. A later change that removes the
  call passes each test.
- **Evidence.** `crates/hub/src/work/jobs/application_apply.rs:278`; `crates/hub/tests/it/jobs/application_apply/cancel.rs`.
- **Change.** One test in `cancel.rs`: after the answer `ASKED`, a request of `POST /work/v1/secret` for
  `compose_file` of the attempt gets no file.

### 8.7 Verdict of the confirmation

Ready to merge, when the gates pass on GitHub. Reasons:

- F18 to F22 are closed. The hub before 1135 reads each row of a database migrated to 1135, with an open cancel
  too: the database refuses `cancel` in `stop_reason`, and the migration only makes a table. 1135 is free on each
  remote branch and has its row in K2. The branch of F22 cannot give one `/26` to two networks that exist.
- F23 and F24 are minor. F23 is a case of the way back that the text must name; F24 is one test. Both can change
  before the merge or in a later commit.
- The branch is not pushed (37 commits after `origin/hosted/runtipi-apply`), so no run of `gates` or `os-checks`
  proves it yet. The daemon code of F20 and the read of the routes on Linux compile only on Linux; their proof is
  the Linux jobs of GitHub.
- The acceptance of K10 version 0.13 is a ruling of the operator (Section 14). This record gives none.

No finding goes to [security-findings.md](../../security-findings.md). The reviewer approved nothing and changed
no contract and no code.
