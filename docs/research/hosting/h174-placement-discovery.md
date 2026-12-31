# Record: account discovery and build placement, an offline comparison (task H174)

| Item | Value |
| --- | --- |
| Document | The review of task H174 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) |
| Version | 2 |
| Date | 2026-12-18 |
| Status | Review complete. Disposable model tests only. No ruling, no contract change. Four open decisions wait for the operator. Version 2 corrects the model after the independent review: a reused revision must return the whole page, and the account binding is a gap (G10). |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |
| Tests removed | 2026-12-30, by decision of the operator, before the real checks land: the tests of `rules.rs`, `h174_an_ambiguous_or_unbound_machine_or_hub_is_never_chosen` and `h174_private_source_and_agent_keys_stop_before_any_comparison`. On 2026-12-31 the comparison model went too, by decision of the operator (commit `ef8180b846` holds it). The two tests on the real placement read stay without it: `h174_the_placement_lists_each_source_builder_by_name_with_no_pin` and `h174_the_placement_follows_each_move_of_the_pin`. This record still cites them as the evidence of its review. Commit `ea201dfb4a` holds them. |

## 1. Question

Can the Hub bind one account observation of capacity to one enrolled machine of the Projects
placement, and refuse each changed, old or incomplete observation, with no purchase?

The handoff paragraph "Capacity, later work and verification" of the plan gives the rules. The
inputs are the account-scoped v1 resource discovery (H131 and the account owner), the build
placement and fit preview of A2p ([projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md),
`eee306a9d`) and increment 1C (owned capacity first, synthetic inputs only).

## 2. Short answer

- A model of the offline comparison works when each observation names the Hub and the enrolled
  machine. The disposable model tests show the binding, the refusals and the order: owned
  machines first, then enrolled customer capacity. The model is not production code (Section 5.1).
- The v1 discovery page cannot give this binding. It has no Hub identity and no machine identity.
  The CLI projection removes all unknown fields. The handoff says that the 50 offline checks
  assumed the machine binding. This review confirms that v1 cannot prove it.
- The Hub placement read has no time and no capacity. Only the account observation gives the two
  timestamps.
- A pin can move outside the source build flow (`setProjectWorkMachine`). The model refuses a
  saved choice after the pin moves (`PinMoved`).
- The model binds the account only by the local name of the sign-in. It does not see a different
  account behind the same sign-in (G10).
- Headroom, isolation, transfers and cost stay unproven. Pricing stays deferred.

## 3. The inputs as they are now

| Input | Read | Authority | Fields that the comparison can use |
| --- | --- | --- | --- |
| Account discovery v1 | `POST <cloud>/v1/hub/resources`. CLI `anima cloud resources [filters] --json`. MCP `anima_cloud_resources` | The account sign-in of `anima billing login`. MCP lists the tool only with an explicit `anima mcp --toolsets cloud`. Default sets and `--allow-write` never add it | Page: `version`, `reason`, `can_order`, `revision`, `observed_at`, `expires_at`. Offer: `id`, `model`, `region`, `arch`, `cpu`, `memory_mib`, `disk_gib`, `stock`, `workloads`, `capabilities`, `monthly_usd_cents` |
| Build placement | K1 `projectBuildPlacement(project)`. CLI `anima project build placement <project>` | Operator login or browser session. An API key gets `FORBIDDEN` (D-23 list, `crates/hub/src/fleet/access/guard/refused.rs`) | `pinned` and `candidates`, each `{id, name, target, privateCheckout}`. No time. No capacity |
| Pin | K1 `setProjectBuildPin`. CLI `anima project build pin` and `unpin` | Operator login | Refuses a node that is not a candidate |
| Work machine | K1 `setProjectWorkMachine`. MCP `anima_job_project_machine` | Operator login | Pins each enrolled device. It does no source build check |

Source of the candidates: `crates/hub/src/work/jobs/store/source_placement.rs`. A candidate is a
daemon machine on Linux, x86-64 or AArch64, with the `build` type, the `container` kind and the
`source_image_v1` recipe. A private checkout also needs `source_image_private_checkout_v1`.

## 4. Gaps in the inputs

| Gap | Effect | Evidence |
| --- | --- | --- |
| G1. The v1 page has no Hub identity. An account can have more than one hub (`hubs[]` in [account-usage.md](../../../contracts/account-usage.md)) | The comparison cannot prove that the observation is for this Hub | Test `h174_an_ambiguous_or_unbound_machine_or_hub_is_never_chosen`: no `hub` gives `HubUnbound` |
| G2. The v1 offer has no machine identity | An owned or customer offer cannot bind to an enrolled machine. A match by region, architecture or size is ambiguous | Tests: no `device` gives `MachineUnbound`. The CLI test `h174_discovery_refreshes_future_and_long_lived_pages_and_drops_machine_binding` shows that the projection removes `hub` and `device` |
| G3. The placement read has no time and no capacity | Only the observation gives the timestamps. "Capacity: Checked at assignment" (A2p) stays true | `jobs.machines.last_claim_at` exists. K1 does not return it |
| G4. `setProjectWorkMachine` moves the pin with no source build check | A saved choice can point to a machine that is no longer the pin | Test `h174_a_saved_choice_never_follows_a_moved_pin`: `PinMoved` and `PinUnconfirmed` |
| G5. No workload `build` is defined. The only client workload is `vpn` (desktop `cloud_hub_vpn`) | A workload-specific permission for builds does not exist yet | Tests: workload `vpn` gives `WorkloadNotPermitted`. A `vpn_review` member changes nothing |
| G6. v1 has stock `unknown` | Unknown capacity must stay unknown (Phase 1 acceptance) | Test: `StockUnknown` |
| G7. The CLI does not compare a recheck (`--offer --revision`) with the earlier answer | A changed observation under a reused revision passes the CLI | The model keeps the saved binding with each offer of the page and compares the whole page |
| G8. A refused discovery projection gives the plan message "The figures of the plan are not available just now." and exit 7 | The message names the plan, not the capacity read | `crates/anima-cli/src/billing.rs`, `failure` |
| G9. The 50 offline checks are not in this repository | This review cannot run them again | The plan text came with H170 (`344e2f50a`) |
| G10. Nothing binds an observation to an account. The CLI projection removes account identifiers (`crates/anima-cli/src/cloud/answer.rs`). One hub can be in more than one account (`hubs[]` and `paid_by_another` in [account-usage.md](../../../contracts/account-usage.md)), so `hub` does not identify the account | If `anima billing login` changes to account B under the same local sign-in, the model accepts a saved choice that it made from an observation of account A | The model binds a fixed local sign-in name. `BindingChanged` in `h174_a_stale_choice_is_refreshed_and_chosen_again_before_comparison` compares two such names only. Each choice reports the account as `Unknown`. Part d of OD-HOST-96 |

## 5. Offline comparison design

The design is a pure function. It reads one placement and one observation and returns choices and
exclusions. It writes nothing. It does not pin, queue, order, schedule or keep a ledger.

### 5.1 The model and its assumptions

The tests exercise a model of the design, not production code. The model is in
`comparison.rs` and
`page.rs`. Nothing outside the
tests uses it. The placement read, the pin, the work machine change and the API key
refusals in the tests are real Hub code. Delete the model and its tests when the tests of a real
comparison land (follow-up T3).

The model assumes these conditions:

- Each observation is synthetic. It has the proposed members `hub` and offer `device`. V1
  discovery does not return them.
- The v1 CLI projection is not on the path. It removes `hub` and `device`.
- No live writer changes the placement between two reads. Only the test changes the pin.
- One Hub and one account sign-in. The account sign-in is a fixed name, not an account ID. The
  model does not see a different account behind the same sign-in (G10).
- The clock is fixed. Times are whole seconds.
- The source build target is x86-64 in the Hub tests. The pure tests also use an AArch64 name.
- The headroom, isolation, transfer and cost evidence is not modelled. The model reports it as
  unknown or deferred.

### 5.2 Order of the checks

The comparison does the checks in this order. The first failed page check stops the comparison.
An offer check excludes only that offer.

1. Admit. Refuse private source first (`PrivateSource`). Then refuse each workload other than
   `build` (`WorkloadNotPermitted`).
2. Page. `can_order` must be `false`. `version` must be 1. `reason` must be `observed`. The page
   must have `revision`, `observed_at`, `expires_at` and `offers`.
3. Time. Refuse `observed_at > now`, `expires_at <= now` and `expires_at - observed_at > 300`.
4. Hub. The page must name the Hub of this context.
5. Pin. A pin counts only if the same node, with a target, is in the candidates (as A2p).
6. Each offer. Refuse a duplicate offer ID, a `managed` offer (a purchase), stock `unavailable`
   or `unknown` and an offer without the `build` workload. The offer must name one device. No
   other offer can name the same device. The device must be exactly one candidate. If a pin
   exists, the device must be the pin. The node target and the offer architecture must both be
   the target of the build.
7. Order. Sort the choices by model: `owned`, then `byoc`. The sort is stable: the observation
   order stays inside one model. The price does not change the order.

### 5.3 Recheck before use

The model uses a saved choice again only after a recheck against a new placement read and a new
observation:

1. The reader must be the same: project, account sign-in, Hub and target.
2. A saved choice that expired is stale. The model makes a new comparison. It does not refresh
   the saved choice in place.
3. A new revision means a new observation. Make a new comparison.
4. The same revision must give the same observation of the whole page: the same timestamps and
   the same offers, field for field and in the same order. A changed, added, removed or moved
   offer, also an offer that is not the saved choice, and an added field give `RevisionReused`.
5. The pin is the same: not a different machine, not an unconfirmed node and not removed.

The result always has `can_order: false`. Each choice carries its evidence: binding `Checked`
(the checks of the model passed, which is not a proof for a live account); account, headroom,
isolation and transfers `Unknown`; cost `Deferred`.

## 6. The exact binding

A choice binds all of these values. A recheck must find each one again.

| Value | Source |
| --- | --- |
| Project | The project ID of the placement read |
| Account | The local account sign-in, not an account ID. The CLI query refuses `hub` and account fields. Nothing binds the account that answered (G10) |
| Hub | The proposed page member `hub` |
| Enrolled machine | The proposed offer member `device`. It must be one candidate of the placement |
| Pinned | `true` if the placement had a pin at the time of the choice |
| Target | `LINUX_X86_64` or `LINUX_AARCH64`, equal to the node target and the offer architecture |
| Offer | The complete offer object, with all returned fields |
| Offers | Each offer of the page, in its order. A reused revision must return all of them |
| Revision | The page revision |
| Timestamps | `observed_at` and `expires_at` of the page |

Architecture names: `x86_64` and `amd64` give `LINUX_X86_64`. `aarch64` and `arm64` give
`LINUX_AARCH64`. Each other name gives `TargetUnknown`. This map waits for
[OD-HOST-97](../../plans/hosted-applications-plan.md#open-decisions), part c.

## 7. Refusal matrix

Each row is a structured reason of the comparison. "New read" means a new placement read and a new
observation, then a new comparison.

| Reason | When | Retry rule | Test |
| --- | --- | --- | --- |
| `PrivateSource` | The project source is private | No retry in this exercise. The existing private build path with an operator pin applies | `h174_private_source_and_agent_keys_stop_before_any_comparison` |
| `WorkloadNotPermitted` | The read or the offer is not for `build`. VPN review data grants nothing | Read again with the workload `build` | `h174_stock_workload_target_and_order_authority_grant_nothing` |
| `BindingChanged` | The recheck has a different project, local sign-in name, Hub or target. It does not see a different account behind the same sign-in (G10) | Make a new comparison for the new reader | `h174_a_stale_choice_is_refreshed_and_chosen_again_before_comparison` |
| `CanOrder` | The page says `can_order: true` | No retry. Report a defect of the account service | `h174_stock_workload_target_and_order_authority_grant_nothing` |
| `Incomplete` | A required member is missing or the version is not 1 | Treat as unavailable. New read later | same |
| `NotObserved(reason)` | `reason` is not `observed` | Follow the reason: `no_match` changes the filters; `refresh_required`, `hub_unavailable` and `inventory_unavailable` need a new read later; `capacity_unconfigured` and `plan_ineligible` need the account owner | same |
| `FutureObservation` | `observed_at > now` | New read. If it repeats, check the clock | `h174_future_expired_and_long_lived_observations_are_refused` |
| `Expired` | `expires_at <= now` | New read | same |
| `LifetimeTooLong` | The lifetime is more than 300 seconds | New read. If it repeats, report a defect | same |
| `HubUnbound` | The page has no `hub` | Waits for OD-HOST-96 and follow-up T1 | `h174_an_ambiguous_or_unbound_machine_or_hub_is_never_chosen` |
| `HubMismatch` | The page names a different Hub | Read with the account context of this Hub | same |
| `ChoiceStale` | The saved choice expired, or the revision changed | Make a new comparison. The saved choice is not refreshed in place | `h174_a_stale_choice_is_refreshed_and_chosen_again_before_comparison` |
| `RevisionReused` | Same revision, but a different observation: a changed timestamp, or a changed, added, removed or moved offer anywhere on the page, or an added field | Refuse. New read with a new revision. Report a defect | `h174_a_reused_revision_with_any_changed_field_or_timestamp_is_refused` |
| `OfferAmbiguous` | Two offers have the same ID | New read | `h174_an_ambiguous_or_unbound_machine_or_hub_is_never_chosen` |
| `PurchaseRequired` | The offer is `managed` | No retry. No purchase follows from discovery (handoff) | `h174_owned_machines_rank_before_customer_capacity_with_every_field_bound` |
| `StockUnavailable` | Stock is `unavailable` | New read later | `h174_stock_workload_target_and_order_authority_grant_nothing` |
| `StockUnknown` | Stock is `unknown` | New read later. Unknown stays unknown | same |
| `MachineUnbound` | The offer has no `device` | Waits for OD-HOST-96 and follow-up T1 | `h174_owned_machines_rank_before_customer_capacity_with_every_field_bound` |
| `MachineAmbiguous` | Two offers name the same device | The account owner removes the duplicate. New read | `h174_an_ambiguous_or_unbound_machine_or_hub_is_never_chosen` |
| `MachineNotCandidate` | The device is enrolled but is not a source build candidate | The machine must report a source build claim. New read | `h174_owned_machines_rank_before_customer_capacity_with_every_field_bound` |
| `PinUnconfirmed` | The pin is not a candidate with a target | The operator refreshes the placement or reviews the pin (A2p) | `h174_a_saved_choice_never_follows_a_moved_pin` |
| `PinMismatch` | A pin exists and the offer names a different machine | The operator decides. The comparison does not move the pin | same |
| `PinMoved` | The pin changed after the choice | Make a new comparison | same |
| `TargetUnknown` | The node has no target, or the architecture name is unknown | Wait for the node to report. New read | `h174_stock_workload_target_and_order_authority_grant_nothing` |
| `TargetMismatch` | The node target or the offer architecture is not the build target | Choose a different offer or target | same |

## 8. Command line, MCP and client

The plan order is Hub API, `anima` command, MCP tool, client (CMD-030). This review builds none of
them. It records the current behaviour and a proposal.

| Workflow | Command or tool | Permission now | Refusal now | Proposal |
| --- | --- | --- | --- | --- |
| Read capacity | `anima cloud resources --workload build --json` | Account sign-in | Exit 4 when signed out. Exit 2 for a bad filter. Exit 7 for a refused page (G8). A future, expired or long page gives `refresh_required` | Keep. Add `hub` and `device` to the projection only after the discovery contract has them |
| Recheck one offer | `anima cloud resources --offer <id> --revision <r> --json` | Account sign-in | As above. No comparison with the earlier answer (G7) | The comparison holds the saved binding and compares it |
| Read placement | `anima project build placement <project> --json` | Operator login. An API key gets `FORBIDDEN` | Prints "Cannot confirm the pin. Refresh placement or review the pin." for an unconfirmed pin | Add the time of the last report (K1 proposal) |
| Compare | No command now | — | — | Recommendation (T3): `anima project build compare <project> --target <t> --json`. Read only. It needs the operator login and the account sign-in. It prints the choices, the exclusions with their reasons and `can_order: false`. It does not pin, queue or order. Exit 4 without a sign-in, exit 2 for a bad target, exit 7 when a read is unavailable |
| MCP capacity | `anima_cloud_resources`, `anima_cloud_status` | Read, only with `--toolsets cloud` | Sign-in message, no account call | Keep |
| MCP placement and compare | No tool | — | — | Recommendation: hold an MCP tool until OD-HOST-98 is decided. The placement read is for the operator login only, so an API key cannot use it now |
| Move the pin | `anima_job_project_machine` (MCP), `setProjectWorkMachine` | Login | NotFound for a device that is not enrolled | Keep. The comparison refuses `PinMoved` |
| Client | Desktop VPN exit reads with `{"workload":"vpn"}`. The build fit (`apps/client/src/lib/projects/builds/fit.ts`) shows targets only | As the Hub and the account | As A2p | A read-only panel beside the build placement: owned machines first, each exclusion with its reason, no order control |

The handoff says that VPN review, CLI authority and MCP authority cannot authorize a build. In the
tests, an agent API key with write scope gets `FORBIDDEN` for the placement read, the pin and the
source build queue. This is real Hub code.

## 9. Proposed contract diff

This diff is a proposal only (CON-001). This review does not change `contracts/`. Each part waits
for OD-HOST-96, OD-HOST-97 or OD-HOST-98, and for the agreement of its owner.

```diff
 Account discovery (new contract, owned by the account and private Cloud owners; v1 has no file)
+ version: 2
+ page.hub: the ID of the hub that the account knows, for the hub that made the read
+ offer.device: the Hub device ID of the enrolled machine; only for model "owned" or "byoc"
+ page.account_ref: an opaque reference of the account that answered; compared only, never shown or logged (OD-HOST-96 d = A)
+ workload "build": a workload name for public source builds
+ rule: one revision names one observation of the whole page that does not change (same timestamps, same offers in the same order)
+ rule: observed_at <= now < expires_at, and expires_at - observed_at <= 300
+ rule: can_order is always false for discovery

 contracts/schema.graphql (K1)
 type ProjectBuildNode {
   id: ID!
   name: String!
   target: SourceBuildTarget
   privateCheckout: Boolean!
+  "The time of the last source build report of the node (jobs.machines.last_claim_at)."
+  reportedAt: DateTime
 }
+"The identity of a hosted Hub that the account knows."
+type HostedHub {
+  "The hub ID of the account: the first label of the host <hub id>.hub.anima.ing."
+  id: String!
+}
 type Query {
+  "The hosted identity of this Hub, or null for a Hub that is not hosted. Operator login only."
+  hostedHub: HostedHub
 }
```

No change to K2. No migration. If one is necessary later, it takes the next free number at
implementation. The handoff adds no scheduler and no ledger.

## 10. Evidence proved separately

| Evidence | State after H174 |
| --- | --- |
| Binding | Shown offline only, by a test model with synthetic observations that have the proposed `hub` and `device` members, against the real placement read of a disposable Hub. Not proved for v1 discovery or for a live account |
| Usable headroom | Unknown. The placement read has no capacity. The observation sizes are not checked against a machine |
| Isolation | Unknown |
| Transfers | Unknown |
| Cost | Deferred. In the model, the price does not change the order |

## 11. Proposed follow-up tasks

These are proposals. They have no task number. This review adds no task row. The coordinator adds
numbered plan rows for T1 to T5 after this wave lands, with Needs that name OD-HOST-95 to
OD-HOST-98.

The review of the hosted account owner, a Need of H174, moves to the Needs of T1 and T3. An
operator question does not hold that review: the owner reviews the contract and the command that
use the answers.

| Follow-up | Owner | Waits for |
| --- | --- | --- |
| T1. Discovery v2 contract with `hub`, `device`, the account reference, workload `build` and the revision rule | Account and private Cloud owners | OD-HOST-96, OD-HOST-97, OD-HOST-98, the review of the hosted account owner |
| T2. K1 `ProjectBuildNode.reportedAt` and a read of the hosted Hub ID | Projects and Builds owner | OD-HOST-96 (CON-001) |
| T3. `anima project build compare`, then the MCP decision, then the client panel, in the CMD-030 order. Its tests replace the H174 model tests | Projects and Builds owner | T1, T2, OD-HOST-95, OD-HOST-98, the review of the hosted account owner |
| T4. Usable headroom, isolation and transfers, each in its own task | 1C owners | T1 |
| T5. A discovery message for a refused page in place of the plan message (G8) | Command line owner | Nothing |

Cost stays deferred (handoff).

## 12. Questions for the operator

The questions are rows of the open decisions of
[hosted-applications-plan.md](../../plans/hosted-applications-plan.md#open-decisions). This record
does not decide them.

| Row | Question in short | Recommendation |
| --- | --- | --- |
| OD-HOST-95 | Is the order `owned`, then `byoc`, with `managed` excluded? | A |
| OD-HOST-96 | a: discovery v2 `hub` and offer `device`. b: the source of the Hub identity. c: K1 `ProjectBuildNode.reportedAt`. d: the account identity (G10) | a = A, b = B, c = A, d = A |
| OD-HOST-97 | a: one revision names one observation. b: stock `unknown` is excluded. c: the architecture map | a = A, b = A, c = B, and A until version 2 |
| OD-HOST-98 | a: the workload name `build`. b: the permissions. c: an MCP tool | a = A, b = A, c = B |

## 13. Tests and gates

Disposable model tests only. No provider, billing or account call. No live `anima` CLI or MCP call.
`DATABASE_URL` was not set, so each test had its own PostgreSQL database. The Hub tests run on Unix
only, because the synthetic builders claim through a Hub with an artifact store. A Hub with no
artifact store answers `UNAVAILABLE` to a claim with the source image recipe and applications
off (`restrict_source_image` in `crates/hub/src/fleet/metrics/ingest/work/threads.rs`).

| Test | Kind | File |
| --- | --- | --- |
| `h174_owned_machines_rank_before_customer_capacity_with_every_field_bound` | Model and disposable Hub | [discovery.rs](../../../crates/hub/tests/it/projects/builds/discovery.rs) |
| `h174_an_ambiguous_or_unbound_machine_or_hub_is_never_chosen` | Model and disposable Hub | same |
| `h174_a_saved_choice_never_follows_a_moved_pin` | Model and disposable Hub | same |
| `h174_private_source_and_agent_keys_stop_before_any_comparison` | Model and disposable Hub | same |
| `h174_future_expired_and_long_lived_observations_are_refused` | Model only | `rules.rs` |
| `h174_a_reused_revision_with_any_changed_field_or_timestamp_is_refused` | Model only | same |
| `h174_a_stale_choice_is_refreshed_and_chosen_again_before_comparison` | Model only | same |
| `h174_stock_workload_target_and_order_authority_grant_nothing` | Model only | same |
| `h174_discovery_refreshes_future_and_long_lived_pages_and_drops_machine_binding` | Production CLI projection | `crates/anima-cli/src/cloud/answer.rs` |

Commands and results. `DATABASE_URL` was unset and `CARGO_INCREMENTAL=0` was set for each cargo
command.

Version 2, at `3b2253eee`:

| Command | Result |
| --- | --- |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h174/)'` | 8 passed |
| Mutation: remove `\|\| *observation.offers != *saved.offers` from `unchanged` in `page.rs`, then `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h174_a_reused_revision/)'` | 1 failed at case `other` (`None`, expected `RevisionReused`): the test kills the mutation. `page.rs` was restored with `git checkout --` |
| `cargo nextest run -p anima-cli --lib cloud::answer` | 3 passed, with the H174 test |
| `cargo clippy -p anima-hub --test it -- -D warnings` | Pass |
| `cargo fmt --check -p anima-hub` | Pass |
| `bun run quality:limits`, `quality:names`, `quality:documents` | All ok |
| `bun run quality:register` | Wrote `docs/operator-queue.md`: it now lists OD-HOST-95 to OD-HOST-98 (147 open decisions in place of 143). `docs/plan/register.md` did not change |

Version 1, at `ae909584a`:

| Command | Result |
| --- | --- |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it h174` | 8 passed (at `ae909584a`) |
| `cargo nextest run -p anima-cli --lib cloud::answer` | 3 passed, with the new H174 test |
| `cargo clippy -p anima-hub --all-targets -- -D warnings` | Pass after `ae909584a`. The first run found `needless_pass_by_value` in `observation.rs` |
| `bun run gates:changed` | Run 1 stopped at Clippy (fixed in `ae909584a`). Run 2: the shared disk was full during the test build. Run 3: documents, fmt and Clippy (anima-cli, anima-hub, anima-daemon, anima-app) passed. The tests of anima-cli and anima-hub stopped after 3,545 passes and 2 failures, at a machine load above 120: `d_10_shutdown_during_the_opening_is_hub_shutdown` and `mv_003_a_client_that_leaves_during_the_opening_is_operator` (terminal session timeouts). This change does not touch them. Run alone, the 4 tests of `terminal::tests::wire::interruptions` passed. The remaining 2,975 tests did not run. The run on GitHub is the gate |
| `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:documents`, `quality:baseline -- --base origin/dev` | All ok |
| `bun run quality:register` | No change. The generated queue lists only numbered decisions, so it did not list the open decisions before they had numbers |

## 14. What stays unproven

- The comparison as production code. The tests exercise a model.
- The binding with a real account observation. Live discovery is not approved.
- The account binding. The model binds a fixed local sign-in name, so a saved choice from an
  observation of account A passes after `anima billing login` changes to account B under the same
  local sign-in (G10, OD-HOST-96 part d).
- The discovery v2 members. They are proposals.
- Usable headroom, isolation, transfers and cost.
- The 50 offline checks of the handoff. They are not in this repository.
- No human check is added. Nothing in this task runs outside a test.
