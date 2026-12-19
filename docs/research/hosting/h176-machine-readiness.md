# Record: machine readiness evidence for Phase 1A (H176)

Version: 1. Date: 2026-12-18.
Status: Reviewed. The setup guidance of the CLI, MCP and Machines is corrected (G1 to G3, `7390520dc`), and the corrections are proved with synthetic tests only. HT-414 stays open. The comparison covers the Hub, the CLI, the MCP server and the client on `dev` at `ba08c95e1`. A Hub test proves part of the evidence that the corrections use (G4). The other gaps are proposed follow-up tasks and four open decisions of the plan (Sections 8 and 10). No live Hub, real machine, real credential or Anima Nightly build was used.

This document is a record (work plan, Section 9; PLN-010). It adds no requirement. The owners of the requirements are tasks H68, H69, H73, H129, H130, H134 and H135 of the [hosted applications plan](../../plans/hosted-applications-plan.md), K1 ([schema.graphql](../../../contracts/schema.graphql)) and K10 ([work-route.md](../../../contracts/work-route.md)). Task H177 uses this record.

## 1. Purpose

H176 compares the machine readiness evidence of Phase 1A on four surfaces. It asks for each refusal:

- the Hub field and its reason;
- the CLI command and its output (JSON, table and help);
- the MCP tool result or refusal;
- the client display;
- who can correct it;
- the retry rule, the stale-data rule and the behaviour with an older Hub;
- the test that supports it.

The H69 guidance stays inside its limits. It links only to settings that exist. It repairs no credential and grants nothing. A readiness read or a plan reserves nothing and queues nothing. H37 keeps the checks of each recipe on the machine.

## 2. Method

The review read the code of each surface and the tests that exist. It then ran the tests in Section 11. All data is synthetic: the CLI fixture [readiness.json](../../../crates/anima-cli/tests/it/hosting/readiness.json), a loopback fake Hub, jsdom fakes in the client and a disposable PostgreSQL for the Hub.

The surfaces are:

| Surface | Entry points |
| --- | --- |
| Hub (K1) | `device(id)` with `status`, `metricsStale`, `ssh`, `work`; `containers(deviceId)`; `applicationApplyTargets`; `capabilities`; `device.daemonVersion`; `hostingCapabilities`; the recipe and inventory reads of `catalogue plan` |
| CLI | `anima hosting readiness DEVICE`, `anima hosting setup DEVICE`, `anima hosting capabilities`, `anima catalogue plan` (one machine, or `--also` for up to eight) |
| MCP | `anima_hosting_readiness`, `anima_hosting_setup_request`, `anima_hosting_capabilities`, `anima_catalogue_plan` |
| Client | Hosting, Machines: the fleet table, the inspector and the **Hosting readiness** panel of one machine; the Catalogue machine list and Target plan |

The CLI and the MCP tools call the same functions ([readiness.rs](../../../crates/anima-cli/src/hosting/readiness.rs), [setup.rs](../../../crates/anima-cli/src/hosting/readiness/setup.rs), [plan.rs](../../../crates/anima-cli/src/catalogue/plan.rs)). The MCP result of a successful read is the CLI JSON. The tests compare the two as equal JSON values. Thus each row of Section 4 gives one column for both. A refusal of the machine lookup itself is different: the CLI exits with its code, and MCP gives a sentence (Section 5).

## 3. The owners of a correction

| Owner | Who | What they can do now |
| --- | --- | --- |
| Hub operator | The person with operator access to the device settings of the Hub | Change SSH settings, accept a verified host key, run the connection check, set the work switch of the Hub, approve a Hosting request in the browser, give an API key a permission |
| Machine owner | The person at the machine | Install or start Docker, give the SSH user access to Docker, turn on **Manage applications**, start or update the daemon and the applications program |
| Nobody yet | No surface of Phase 1A can correct it | A Hub update, a defect correction or a later task is necessary |

## 4. Comparison by observation

In the tables, "JSON" is the CLI `--json` output and the MCP result. "Table" is the CLI text output. "Panel" is the Machines **Hosting readiness** panel of the client.

### 4.1 Machine lookup

| Refusal | Hub | CLI and MCP | Panel | Owner | Test |
| --- | --- | --- | --- | --- | --- |
| Unknown ID or name | `device` is null; the name does not resolve | CLI exits with `NOT_FOUND`, "No machine matches this target." MCP: "The hub found no such thing (...). Call anima_devices_search ..." | The page says that the device cannot host | Nobody: the caller gives a correct ID | Client `HSE-018: a device that cannot host says why`; no CLI test of its own |
| Hub answers for a different ID | The returned `device.id` is not the asked ID | Same as unknown: the answer is discarded | Not applicable: the panel selects by ID from the inventory | Nobody yet: Hub defect | No test of its own. `h130_wrong_machine_version_is_withheld_without_losing_the_other_observations` tests the same rule for the version read |
| Lookup refused or Hub unreachable | `UNAUTHENTICATED`, `FORBIDDEN`, `UNAVAILABLE`, `INTERNAL` | The whole read fails with the code. No secondary read starts | The page shows the Hub sentence and **Retry** | Hub operator for a token or permission; nobody yet for `INTERNAL` | The shared transport tests of the CLI and MCP; no readiness test of its own |

The lookup is the only read that stops the whole result. Each later observation can be unavailable alone.

### 4.2 Monitored state and stale metrics

| Evidence | Hub | JSON and table | Panel and fleet | Owner | Test |
| --- | --- | --- | --- | --- | --- |
| `DOWN` | `device.status` | `deviceStatus`; table "Device status" | The monitored status of the Devices page | Machine owner, or the Hub operator for a check | `H68 reads Docker once for an explicitly selected down machine` |
| Stale metrics | `metricsStale` is true for a daemon source with no batch in the last 30 s, no batch yet or a revoked token. It is false for SSH and NONE sources | `metricsStale`; table "Metrics: Stale" or "Not marked stale" | "Stale metrics" in the header | Machine owner (daemon) | `H66: a selected machine can be Up and still have stale readings`; `h130_uses_the_version_reads_own_stale_flag` |

Readiness still reads Docker for a `DOWN` machine. The H134 comparison does not: it gives `OFFLINE` and the fit "Offline".

### 4.3 Saved SSH setup

The CLI checks the three flags in this order. The first that fails blocks the Docker read. Docker then has `state: not_checked`.

| Refusal | Hub field | JSON code and step | Table | Panel | Owner | Test |
| --- | --- | --- | --- | --- | --- | --- |
| SSH off | `ssh.enabled` false | `SSH_DISABLED`; step `ssh_disabled`, `hub_operator`, `/devices/ID?tab=settings&section=ssh` | "SSH is turned off for this device." | Same sentence; "Hub operator · Open SSH settings" | Hub operator | `h68_cli_reports_missing_ssh_setup_without_a_docker_probe`; client `H68 describes disabled SSH` |
| No credential | `ssh.credentialStored` false | `SSH_CREDENTIAL_MISSING`; step `ssh_credential_missing`, same path | "Anima holds no SSH credential for this device." | Same | Hub operator. The step only links to the settings. It enters nothing | `h69_cli_and_mcp_point_to_the_same_owner_and_machine_without_writes` |
| No accepted host key | `ssh.hostKey` null | `SSH_HOST_KEY_NOT_ACCEPTED`; step `ssh_host_key_unaccepted`, same path | "Anima has no accepted SSH host key for this device." | Same | Hub operator, after the machine owner confirms the key | No test of its own (only the flag with SSH off). T8 adds one |

### 4.4 Docker read

The Hub field is `containers(deviceId)`. The Hub gives only `extensions.code` and a fixed sentence ([sentences.rs](../../../crates/hub/src/work/containers/graphql/sentences.rs)). JSON keeps both: `docker: {state: unavailable, code, reason}`. The table gives "CODE · sentence". The panel gives "CODE · sentence" and, after H176, "Hub operator · Open device connection check, then ask the machine owner to verify Docker access." The H69 step is `docker_unavailable`, `hub_operator`, `/devices/ID?tab=settings&section=test` for each cause.

| Hub cause | Code | Who can correct it |
| --- | --- | --- |
| No `docker` command in `PATH` for the SSH user | `CONFLICT` | Machine owner |
| `docker` did not succeed (engine stopped, no access for the SSH user, wrong context) | `UNAVAILABLE` | Machine owner |
| The Hub could not read the answer of `docker` | `UNAVAILABLE` | Nobody yet (defect or Docker version) |
| No credential, SSH off, no accepted host key | `CONFLICT` | Hub operator. Readiness usually stops at Section 4.3 first |
| Changed host key | `CONFLICT` | Hub operator, with the machine owner. No credential was sent |
| The host resolves to an address that the Hub may not use | `CONFLICT` | Hub operator |
| The machine refused the stored credential, or the key is unreadable | `CONFLICT` | Hub operator |
| The machine cannot be reached over SSH | `UNAVAILABLE` | Hub operator first (connection check), then the machine owner |
| `docker` did not finish in time | `UNAVAILABLE` | Machine owner |
| Unknown device | `NOT_FOUND` | Nobody: caller error |
| Store failure | `INTERNAL` | Nobody yet |

The code alone does not tell the owner. `CONFLICT` can belong to the machine owner (no Docker) or to the Hub operator (credential refused). The sentence names the correction in words, but no surface can choose the owner from data. See T1 and OD-HOST-83.

Tests: `h68_mcp_retains_a_docker_refusal_separately_from_a_compose_advertisement_and_hold`, `h68_cli_treats_empty_docker_inventory_as_readable_despite_unknown_target_and_probe`, the Hub unit tests of the sentences, and client `H176 names the owner of each step for a failed Docker read and a missing advertisement`.

### 4.5 Compose advertisement

The Hub field is `applicationApplyTargets`. The Hub keeps the container types of a claim only when the claim is from Linux, has `applications` on and has the kind `host` (`can_take` in [hosting.rs](../../../crates/hub/src/work/jobs/hosting.rs), used by `save_said` in [placements.rs](../../../crates/hub/src/work/jobs/store/placements.rs)). K10 says that `kinds` has `host` when `applications` is `on`. A machine is in the list when all of these are true:

- its last claim is at most 30 s old (`placement::FRESH`);
- that claim is from Linux (`os` is `linux`);
- that claim has `applications` on and the kind `host`;
- that claim names the type `application_apply`;
- the work switch of the Hub is on (`NOT off_by_operator`).

The build and runner `switch` of the machine has no effect. The H176 Hub test proves the 30 s window, the Hub switch and the build switch. It sends no claim with `applications` off and no claim from a Mac. Those conditions come from the code and K10 only (T10).

| State | JSON and table | Panel | Owner and step | Test |
| --- | --- | --- | --- | --- |
| In the list | `observed: true`; "Recently advertised · execution is checked by the machine" | "Recently advertised" | None | `h69_*`, H68 gallery |
| Not in the list, Hub switch on or not set | `observed: false`; "No recent advertisement" | Same; "Machine owner · Check Hosting and the applications program on this machine." | Machine owner; step `compose_not_advertised` | `h69_cli_and_mcp_point_to_the_same_owner_and_machine_without_writes` |
| Not in the list, machine not Linux (for example a Mac with **Manage applications** on) | Same | Same; "Machine owner · Check Hosting and the applications program on this machine." | Nobody yet: the Hub takes container work only from Linux until H62. The step names the machine owner, who cannot correct it (gap, T9) | No test |
| Not in the list, Hub switch off | Same | Same; then "The Hub lists no advertisement while its work setting for this device is off." No machine-owner line | Hub operator only; step `work_off_in_hub` (gap G2, corrected) | Hub `h176_the_advertisement_follows_the_hub_switch_and_not_the_build_switch`; CLI and MCP `h176_the_hub_switch_and_not_the_machine_owner_explains_a_missing_advertisement`; client `H176 asks the Hub operator first ...` |
| Read refused or older Hub | `unavailable` with its code; table "CODE · sentence" | "Advertisement unavailable" and "CODE · sentence" | No step | `h68_cli_treats_empty_docker_inventory_as_readable_despite_unknown_target_and_probe` |

A recent advertisement is not permission to run. The machine checks each item again (H37, H60).

### 4.6 Work controls

| Field | Meaning for Hosting | JSON and table | Panel | Owner and step |
| --- | --- | --- | --- | --- |
| `work` null | The machine never claimed and the Hub switch was never set | `work: null`; no table rows | "No work report" | None |
| `onAtMachine` false | The build and runner switch. K10 says that it does not control container work | `work.onAtMachine`; "Work at device: Off" | "Device off · Hub on" | None (gap G1, corrected). The H68 observation stays |
| `onInHub` false | The Hub withholds the advertisement and Hosting changes. The code still gives a container stop; no test proves it (T7) | `work.onInHub`; "Work in Hub: Off" | "Hub operator · Review device work settings" | Hub operator; step `work_off_in_hub`, `/devices/ID?tab=settings#daemon`. That path opens the daemon settings, but the switch is on the **Work** card of the **Overview** tab (T11) |
| `heldOffUntil` set | The hold after failed work (K10 Section 11). Hosting claims do not read it | `work.heldOffUntil`; "Work hold until" | "Hold until TIME" | Nobody: it ends by itself |

Before H176, the CLI, MCP and the panel gave the machine owner the step "Review work settings on the machine" for `onAtMachine` false. That step pointed to a switch that does not control Hosting. The machine-owner control for Hosting is **Manage applications**, which the Compose step already names.

Tests: CLI and MCP `h176_a_build_switch_off_at_the_machine_is_no_hosting_step`; client `H176 gives the machine owner no Hosting step for a build switch that is off on the machine`; Hub `use_004_the_work_state_keeps_the_machine_and_the_hub_apart` and the Hosting claims with `"switch": "off"` in `jobs/application_apply.rs` and `jobs/hosting.rs`.

### 4.7 Daemon tool probe

The Hub field is `capabilities`. The CLI keeps `docker`, `podman` and `proot`.

| State | JSON and table | Panel | Owner |
| --- | --- | --- | --- |
| Reported | `observed` with `foundAt` and each tool, `usable` and `reason` (for example `EXITED`) | Each tool with its reason and the report time | Machine owner for an unusable tool |
| No report | `not_reported`; "No report" | "No tool report" | Machine owner if a daemon is expected; none for an SSH-only machine |
| Read refused | `unavailable` with its code | The code | As the code |

The probe gives no H69 step. The Docker read already gives the step when Docker cannot be used.

### 4.8 Daemon version (H130)

The separate read `HostingDaemonVersion` keeps each result apart from Docker and Compose.

| Code | Cause | Owner |
| --- | --- | --- |
| `DAEMON_STALE` | No fresh daemon report | Machine owner. The Hub field `daemonNeed` (for example `KEYCHAIN`) can name why, but readiness does not show it (T5) |
| `NON_DAEMON_SOURCE` | The machine reports over SSH or has no source | None needed |
| `UNKNOWN_SOURCE` | The source is newer than this program | Nobody yet: update the client or CLI |
| `INVALID_VERSION` | The value fails the K8 form (64 ASCII bytes or fewer, a digit first) | Nobody yet: defect |
| `NOT_FOUND` | The Hub answered for another machine | Nobody yet: defect |
| No value | `not_reported`; "No version reported" | Machine owner (daemon update) |

Tests: `h130_cli_never_offers_a_stale_missing_or_invalid_version_as_current`, `h130_wrong_machine_version_is_withheld_without_losing_the_other_observations`, `h130_uses_the_version_reads_own_stale_flag`, client `version.test.ts`, the Hub test `h130_version_read_needs_a_fleet_reader_and_exposes_stale_evidence`.

### 4.9 Capability of the credential

`hostingCapabilities` is about the credential, not the machine. It is operator-only. An API key needs the permission `HOSTING_REQUEST`. The MCP tool `anima_hosting_capabilities` is not listed without it.

| Result | Meaning | Owner |
| --- | --- | --- |
| `canPrepare` false, or `FORBIDDEN` | The credential may not prepare a request | Hub operator (key permission) |
| Blocker `OPERATOR_APPROVAL_REQUIRED` | The browser approval of the operator is necessary | Hub operator |
| Blocker `HOSTED_APPROVAL_UNAVAILABLE` | A hosted Hub has no approval path yet | Nobody yet: later hosted work |

The client has no capability view. A person in the browser reviews the request directly.

### 4.10 Recipe fit

| Surface | Refusals | Freshness | Owner shown |
| --- | --- | --- | --- |
| H73 `catalogue plan` (one machine) | `RECIPE_SHAPE`, the three SSH codes, Docker codes, `refused` for `FORBIDDEN` and `UNAUTHENTICATED` | `readAt` on each observation | No. The codes match Section 4.3 |
| H134 `catalogue plan --also` | Also `OFFLINE` for `DOWN` and `DEVICE_UNAVAILABLE`; fit "Offline", "Port in use", "Can run" or "Not read" | `readAt`; `metricsStale` in each record | No |
| H135 client machine list and Target plan | "Can run", "Port in use", "Not read" with the Hub sentence, "Offline", "Reading" | The plan gives read times | No |

The single-machine plan does not mark `OFFLINE` and has no `metricsStale`. H134 says to keep the one-machine result, so this record does not change it (T4, OD-HOST-86). An incomplete read never gives "Can run" (H135). The scope sentence says that host sockets, storage, binding paths and machine policy are not checked. H177 owns those checks.

Tests: `h73_catalogue_plan_reads_only_the_selected_machine_and_matches_cli_and_mcp`, `h73_refused_and_unknown_inventory_do_not_report_zero_overlap`, `h134_comparison_matches_across_cli_and_mcp`, `h134_incomplete_docker_inventory_never_recommends_a_machine`, client `runs.test.ts` (H135).

## 5. Retry rules

| Surface | Rule |
| --- | --- |
| CLI | One read for each command. No automatic retry. The setup table ends with "Read setup again after an operator or machine owner acts." |
| MCP | The same read. The setup tool says "Repeat this read after the owner acts." A refused lookup gives a sentence for each code: `UNAVAILABLE` "Try again later"; `INTERNAL` "Retry once at most, then tell the operator"; `FORBIDDEN` for an API key "do not retry"; `CONFLICT` "read the current state again first" |
| Panel | **Refresh readiness** reads the machine again and clears the old Compose, probe and version results first. A counter drops an answer to an earlier read |
| Applications overview (H129) | The Hub notice gives **Retry** for each affected machine, or for the fleet |
| Fleet | A failed Docker read shows "Docker unavailable" in its row. The operator opens the machine to read the cause and refresh |

A retry never changes a setting. The operator or the machine owner acts first, and then the read shows the new state.

## 6. Stale data

- The Compose advertisement uses a 30 s window. An older claim is "No recent advertisement".
- `metricsStale` comes from the Hub. The version read uses its own stale flag, so it never shows a version from a stale report.
- The tool probe gives `foundAt`. The plan observations give `readAt`.
- The readiness JSON gives no read time for Docker, Compose or the version. An MCP result that an agent keeps cannot be dated (T3).
- The panel clears the secondary results at each refresh. It never shows an old Compose result beside a new Docker result.

## 7. Older Hubs

| Read | Behaviour with a Hub that lacks the field | Result |
| --- | --- | --- |
| Daemon version | Separate read; `unavailable` with `INTERNAL` in the CLI. The panel shows "Daemon version unavailable." with `INTERNAL` | Preserved. Gallery `verifyOlderHub` |
| Compose advertisement, tool probe, Docker | Each is a separate read with its own `unavailable` | Preserved |
| Device lookup | It selects `work`, which K1 has since 2026-12-05 (`6a039f0c3`). A Hub older than that refuses the whole read. The CLI exits with `INTERNAL`; MCP says "Retry once at most"; the Machines page shows the Hub sentence of the client for an older Hub. The catalogue plan uses the same lookup | Not preserved for a Hub older than 2026-12-05 (T2) |
| `hostingCapabilities` | K1 has it since 2026-12-11. The CLI and MCP give `INTERNAL` | No "update the Hub" sentence in the CLI or MCP (T2, OD-HOST-84) |

The client maps an older Hub to the error `unserved` with the sentence "This hub is older than this application. Update the hub to use this." Its readiness code is `INTERNAL`. The CLI and MCP also give `INTERNAL`, but without the sentence. Thus the code agrees on all surfaces, and only the client tells the operator to update the Hub.

## 8. Gaps

### 8.1 Corrected in this task

| Gap | Surfaces | Correction |
| --- | --- | --- |
| G1. The machine owner got a step for the build and runner switch, which does not control Hosting (K10) | CLI, MCP, panel | The step `work_off_on_machine` is removed. The observation `onAtMachine` stays |
| G2. The machine owner got the Compose step when the Hub switch was the cause | CLI, MCP, panel | When `onInHub` is false, only the Hub operator step is given. Its action says that the Hub lists no advertisement while the switch is off. The panel says the same under Compose |
| G3. The panel links of the Hub operator had no owner, and the Docker link left out the machine owner | Panel | Each link has "Hub operator ·" before it. The Docker line ends "then ask the machine owner to verify Docker access", as in the CLI |
| G4. No Hub test proved the 30 s window of the Compose advertisement, the Hub switch, or that the build switch has no effect | Hub tests | `h176_the_advertisement_follows_the_hub_switch_and_not_the_build_switch` proves these three. It sends no claim with `applications` off and no claim from a Mac (T10) |

The JSON vocabulary has one value fewer: `work_off_on_machine` is gone. No value was added. HT-414 steps 3 to 7 check the corrected steps.

### 8.2 Proposed follow-up tasks

These are proposals. The coordinator gives them numbers. No task row is added in this task.

| Proposal | Gap | Work | Waits for |
| --- | --- | --- | --- |
| T1 | A Docker refusal gives no owner as data | Add `extensions.reason` to the `containers` errors (Section 9). Then let H69 choose the owner from it, in the order Hub, CLI, MCP, client | OD-HOST-83 and a K1 ruling |
| T2 | A Hub without `DeviceWork` (before 2026-12-05) fails the whole readiness and plan lookup. The CLI and MCP do not say "update the Hub" | Read `work` apart from the lookup, as H130 does for the version. Give the result that the decision selects | OD-HOST-84 |
| T3 | The readiness JSON gives no read time for Docker, Compose and the version | Add a read time to each observation | OD-HOST-85 |
| T4 | The one-machine `catalogue plan` has no `OFFLINE` and no `metricsStale`, but `--also` has both | Align the one-machine plan with H134 | OD-HOST-86 |
| T5 | `daemonNeed` can name the correction for `DAEMON_STALE`, but readiness does not show it | Show `daemonNeed` beside the stale version, with the existing R-364 words for the person at the machine | Nothing new: existing K1 field and words |
| T6 | The catalogue surfaces (H73, H134, H135) give codes and sentences but no owner | Link each catalogue refusal to the H69 setup steps of the same machine, with the catalogue mockup (PLN-019) | Nothing new |
| T7 | The code says that a container stop still goes while the Hub switch is off, but no test proves it | Add the Hub test. Then the `work_off_in_hub` step can say so | Nothing new |
| T8 | No CLI or client test covers a machine with SSH on, a credential, and no accepted host key | Add the case to the readiness and setup tests | Nothing new |
| T9 | The Hub takes container work only from Linux claims. A Mac whose owner turns on **Manage applications** is never advertised, but the panel, CLI and MCP tell the machine owner to "Check Hosting and the applications program on this machine". Nobody can correct it until H62 | Read the existing K1 field `device.os`. For a machine that is not Linux, give no machine-owner Compose step, and say that Hosting takes container work only from Linux machines now. First check that `device.os` agrees with the OS of the claim | Nothing new: an existing K1 field. H62 removes the limit for a Mac |
| T10 | No Hub test sends a claim with `applications` off, or a claim from a Mac, to `applicationApplyTargets` | Hub test: a claim with `applications` off is not advertised. Add a claim from a Mac in the same test | Nothing new |
| T11 | The Hub operator step `work_off_in_hub` links to `/devices/ID?tab=settings#daemon`, which opens the daemon settings in Monitoring. The Hub switch **Takes work** is on the **Work** card of the **Overview** tab. This path is from H69 | Link the step to the **Work** card in the CLI, MCP and the panel, with a test that the target holds the switch | Nothing new |

MCP refusals are sentences only, with no code as data. H65 already holds that gap ([agent-parity.md](agent-parity.md)).

H177 does not wait for these decisions. Its submission checks use the preview that exists now. A later change from T1, T4 or T9 changes what H177 compares, so T1, T4 and T9 name H177 in their review.

## 9. Proposed contract text (not adopted)

CON-001 applies. The text below is a proposal. It is not in the contracts.

K1, the description of `containers(deviceId)`, today:

> The containers of a device, running or not, newest first (HOST-001). CONFLICT when the device has no SSH credential in Anima, SSH is off, no host key is accepted, or it has no docker command. UNAVAILABLE when the device or Docker does not answer. NOT_FOUND for an unknown device.

Proposed addition:

> Each CONFLICT and UNAVAILABLE error also has `extensions.reason`, one of NO_DOCKER, DOCKER_FAILED, DOCKER_UNREADABLE, SSH_OFF, NO_CREDENTIAL, NO_HOST_KEY, HOST_KEY_CHANGED, TARGET_REFUSED, CREDENTIAL_REFUSED, UNREACHABLE, TIMED_OUT. A client must accept a missing or unknown reason.

K1, a description for `applicationApplyTargets` (none today), stating the behaviour of the code. The H176 Hub test proves only the 30 s window and the Hub switch (T10):

> The machines whose last work claim is at most 30 seconds old, is from Linux, has `applications` on with the kind `host`, and names `application_apply`, while the operator's work switch in the hub is on (`setDeviceWork`). The machine checks each item again.

## 10. Questions for the operator

The questions are rows of the Open decisions table of the [hosted applications plan](../../plans/hosted-applications-plan.md#open-decisions), numbered OD-HOST-83 to OD-HOST-86. The generated operator queue lists them.

| Row | Question | Recommendation |
| --- | --- | --- |
| OD-HOST-83 | May K1 add `extensions.reason` to the `CONFLICT` and `UNAVAILABLE` errors of `containers` (Section 9), so that Hosting can name the owner of each Docker refusal? | A, yes. Until it is decided, the H69 step stays "Hub operator first, then the machine owner" |
| OD-HOST-84 | What do the CLI and MCP give for an older Hub? | A, a distinct older-Hub result with "Update the Hub" |
| OD-HOST-85 | Do the readiness observations get a read time? | A, yes |
| OD-HOST-86 | May the one-machine `catalogue plan` add `OFFLINE` and `metricsStale`, as the comparison does? | A, yes |

## 11. Tests and gates

The code commits are `7390520dc`, `148b67efb` and `08e409440`. The second moves the H69 setup test beside the H176 tests and shares their helpers. The third moves two client test helpers into fixture modules, because `148b67efb` put the Machines page test one line over the file limit. All runs used synthetic data on 2026-12-18.

| Command | Result |
| --- | --- |
| `cargo nextest run -p anima-cli -E 'test(/hosting_readiness\|catalogue/)'` | 33 passed, among them the H69 setup test and the two H176 tests. Clippy of the CLI tests (`cargo clippy -p anima-cli --tests -- -D warnings`) passed |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub -E 'test(/h176_\|operator_apply_returns_status\|use_004_the_work_state/)'` | 3 passed, with a disposable PostgreSQL |
| `bunx vitest run src/lib/hosting/machines/page.svelte.test.ts src/lib/hosting/readiness` (in `apps/client`) | 22 passed. With the old panel, the three H176 tests and the changed H68 test fail |
| `bun run check` (in `apps/client`) | 0 errors, 0 warnings |
| `bun run lint` and `bunx vitest run src/lib/hosting src/lib/catalogue` (in `apps/client`), after the gate stopped | Lint clean; 47 files, 262 tests passed |
| `bun run gates:changed` | documents, fmt and Clippy passed. The Rust tests stopped because the disk of this computer was full: PostgreSQL could not write ("No space left on device") and nextest could not write its output. Before the stop, 2075 tests passed and 27 failed. Each failure that nextest could print (five, in check repair and agent threads, which this task does not change) is a database error after the disk filled. The run was not repeated, because the disk stayed almost full. The run of `gates` on GitHub is the gate |
| `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:clones`, `quality:baseline -- --base origin/dev` | The first run was before `148b67efb`: all ok except `quality:clones`, which found the new setup tests too similar to the readiness tests. After `148b67efb`, `quality:limits` failed: `page.svelte.test.ts` had 301 code lines. After `08e409440`, see the next row |
| Review round, after `08e409440` (no cargo command: the Rust tests above were not run again): in `apps/client`, `bunx vitest run src/lib/hosting/machines/page.svelte.test.ts src/lib/hosting/readiness`, `bun run lint`, `bun run check`; at the root, `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:clones`, `quality:register`, `quality:documents` | 22 tests passed; lint clean; 0 errors and 0 warnings; limits, names, imports and clones ok; the register lists OD-HOST-83 to OD-HOST-86 in the operator queue; documents ok |
| `bun run quality:register`, then `bun run quality:documents` | ok |

Assumptions of the tests:

- The CLI and MCP tests run the production code against a synthetic Hub answer from a loopback fake Hub. The answer assumes that a Hub whose work switch is off lists no Compose advertisement for the machine. The Hub test proves that assumption against the Hub code.
- The client tests mount the production panel with fake Hub calls. They use the same assumption.
- The Hub test uses the injected clock of the test Hub and the device fixture `PVE_01`. It assumes no other claim of that machine during the test.
- No test is a model of production code. No test needs to be deleted later.

## 12. What stays unverified

- No real machine, real Docker engine or real daemon was used. HT-414 stays open for Anima Nightly.
- The WebKit gallery of H68 and H69 was not run again. Its assertions still hold for the fixture `cedar`, which has no work report.
- The claim that a container stop still goes while the Hub switch is off comes from the code. No test proves it (T7).
- The Linux, `applications` and `host` conditions of the advertisement come from the code and K10. No test sends a claim that fails one of them (T10). The step for a Mac is wrong (T9).
- The link target of the Hub operator work step was read from the client code, not followed in a browser (T11).
- The owner of each Docker cause in Section 4.4 comes from the Hub sentences. No surface shows it as data (T1).
