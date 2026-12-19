# Record: the evidence of the model reads of H95, H100 and H102 (H181)

| Item | Value |
| --- | --- |
| Document | A review record. It adds no requirement (PLN-010). |
| Version | 1.1 (corrections of the independent review) |
| Date | 2026-12-18 |
| Status | Review recorded. It waits for the open decisions OD-HOST-114, OD-HOST-115 and OD-HOST-116 (Section 9) and for a review by the compute owner. |
| Task | H181 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) |
| Reviewed | Branch `hosted/h181-model-evidence` from `origin/hosted/h178-delivery-revalidation` at `8ea4e6c44`: the library add of H95 ([library.rs](../../../crates/hub/src/fleet/compute/library.rs), [writes.rs](../../../crates/hub/src/fleet/compute/library/store/writes.rs), [graphql.rs](../../../crates/hub/src/fleet/compute/library/graphql.rs)), the keep and the load of H100 ([loads.rs](../../../crates/hub/src/fleet/compute/copies/loads.rs), [orders.rs](../../../crates/daemon/src/model/load/orders.rs), [steps.rs](../../../crates/daemon/src/model/load/steps.rs), [kept.rs](../../../crates/daemon/src/model/load/kept.rs)), the endpoint of H102 and the route ([catalog.rs](../../../crates/hub/src/fleet/compute/model_address/catalog.rs), [route.rs](../../../crates/hub/src/fleet/compute/model_address/route.rs), [tick.rs](../../../crates/daemon/src/model/load/tick.rs), [supervise.rs](../../../crates/daemon/src/model/supervise.rs)), the CLI and MCP commands and the two screens of Section 3, K11 ([model-work.md](../../../contracts/compute/model-work.md)) and the model request contract ([model-request.md](../../../contracts/compute/model-request.md)) |
| Language | ASD-STE100 Simplified Technical English (STE) |

The session that made this record approved nothing. It changed no contract, no migration, no
product code and no screen. It started no model runtime and downloaded no model. It used the live
`anima` CLI and MCP for nothing. Each test uses synthetic rows, synthetic daemon reports, one
synthetic public GGUF listing with complete hashes, a scripted router and disposable PostgreSQL
databases. The new tests are disposable. Most of them run production code and pin a gap. One part,
[evidence.rs](../../../crates/hub/tests/it/jobs/validation/model_evidence/evidence.rs), is a model of the
proposed evidence rule, not production code. Section 11 gives its assumptions. Delete each test
file when the tests of the follow-up tasks of Section 8 that its header names land: the daemon
file of the keep write with T2, the daemon file of the listener with T4, the CLI file with T3, and
the Hub module with its model when T1, T2, T4 and T5 land.

## 1. Result in short

- **The persisted policy stays unknown, and correctly so.** The Hub keeps no keep policy. The
  daemon writes the policy to its keep file, and no report reads that file back. The CLI, the MCP
  tool and the copy screen say "Persisted policy: Unknown". This agrees with the H100 row.
- **After a failed keep write, the report gives the values that the node did not keep.** The
  daemon sets the new pin and idle time in memory before it writes the file. When the write fails,
  the job fails with `limit_disk`, but the memory keeps the new values. The next model report, and
  thus `ModelCopy.load` of K1, shows them. A restart of the daemon gives the old values of the file
  again. The H100 CLI test has only a load that the Hub read before the failed keep ended; no CLI,
  MCP or screen test has the report after it. K11 does not say what the node holds after a failed
  write (OD-HOST-114).
- **A copy that is "ready" is a listener and a router list, not a served model.** The daemon sets
  a server `ready` when its port listens. A router that answers with errors keeps its copies ready.
  The Hub drops the server state of the report, so a report whose server is `restarting` still
  routes its copy as `loaded`. The catalogue gives the load with no time. Only a correct answer of
  the server (the validation probe, or a record of use) is evidence of serving
  (OD-HOST-116).
- **Three metadata collisions are real.**
  1. A second add under the same name replaces the variant of the same tag, as the accepted K1
     text of `addLibraryModel` says. The copy of the old repository stays, and the catalogue and
     the route join copies to variants by name and tag. So the catalogue gives the size of the new
     variant with the copy of the old files, and the route sends a request for the new variant to
     the old files (OD-HOST-115).
  2. A pulled copy `qwen3:8b` and a found Ollama copy `qwen3:8b` can be on one machine with one
     address. `anima model pin` refuses the address. `anima model remove` takes the first copy with
     no refusal, and the MCP removal cannot name the second copy.
  3. The add checks that its name is not an alias before its transaction, and `setModelAlias`
     checks that its alias is not a model name in a different transaction. An alias set between
     the read and the save of an add splits one word into a model and an alias of a different
     model. The catalogue then offers the word as the alias, and the route refuses it with
     `no_validated_copy`. The test calls the read, `set_alias` and the save one after the other.
     That the window is open to two requests at the same time is code reading only (F10).
- **The replace itself agrees with K1.** The accepted K1 text of `addLibraryModel`
  ([schema.graphql](../../../contracts/schema.graphql), the model library; L1-4, R-343) says "A
  variant of the same tag is replaced" and refuses only a bad name or an alias. The code does that.
  The Models line of the handoff ("a synthetic public GGUF listing, complete hashes and a new name
  only") limits what the H95 review may exercise. It is not a rule of the product. The gap is the
  join by name and tag of collision 1 (F8).

## 2. Terms

| Term | Meaning in this record |
| --- | --- |
| Listener | A process that holds the loopback port of a server. The daemon then sets the server `ready`. |
| Router list | The list of loaded models that the llama-server router gives on its port. |
| Held policy | The pin and the idle time that the daemon holds in memory for a loaded copy, as the model report gives them. |
| Persisted policy | The pin and the idle time in `<model-state>/keep/<copy>.json` of the node. |
| Answer | A correct answer of a server for a copy: a `model_measure` that ended `done` with `copyState: validated`, or a record of use of the model address. |
| Window | 60 seconds, the `MAX_REPORT_AGE` of the route. |
| Known | The Hub has the evidence of Section 5 for the value. |
| Unknown | The Hub does not have that evidence. The read gives the reason, and no value as a fact. |

## 3. What exists

### 3.1 H95: the add of a repository

- `library::read` ([library.rs:167](../../../crates/hub/src/fleet/compute/library.rs)) refuses a
  name that is an alias (line 177), then reads the listing. With complete LFS hashes and no
  `config.json` it reads no file. `library::save` (line 198) writes the model with
  `ON CONFLICT (name) DO UPDATE` ([writes.rs:33](../../../crates/hub/src/fleet/compute/library/store/writes.rs))
  and replaces each variant of the same tag with `DELETE` and `INSERT` (line 68), so the variant gets
  a new identifier (migration 1042).
- `addLibraryModel` ([graphql.rs:107](../../../crates/hub/src/fleet/compute/library/graphql.rs))
  calls `read` with `HuggingFace::public()` (line 121), then opens its transaction (line 130) and
  calls `save`. An agent may call it. The publisher list and the community search are person-only
  (`person_only`, line 29).
- A copy keeps the `variant_id` that it took at the pull, and the model, tag, repository and
  revision of that time.

### 3.2 H100: the keep, the load and the policy

- `keepModelCopy` checks the idle time (60 to 86,400) and queues a `model_keep`. The Hub keeps no
  policy: `Load` comes from the last `model_report` ([loads.rs:22](../../../crates/hub/src/fleet/compute/copies/loads.rs)),
  with `read_at` set to the end of that report job.
- The daemon `keep` ([orders.rs:53](../../../crates/daemon/src/model/load/orders.rs)) sets
  `kept.keep` (line 67) and `on_node.held.keep` (line 72), then calls `self.save(copy)` (line 77).
  The save writes a temporary file and renames it ([kept.rs](../../../crates/daemon/src/model/load/kept.rs));
  a failure gives `limit_disk`. The new values stay in memory. The same order is in `kept_after`
  of `model_load` ([steps.rs:324](../../../crates/daemon/src/model/load/steps.rs)). `keep` also
  makes a new entry before the write (orders.rs:66). A load with the default keep and no entry
  writes no file (`writes` is false, steps.rs:272). Five places ignore a failed write: `end_mark`
  (orders.rs:23), `mark_displaced` (steps.rs:129), the two ends of a return in the tick
  (tick.rs:186 and 197), and the displaced mark at open
  ([kept.rs:48](../../../crates/daemon/src/model/load/kept.rs)).
- The report gives `held.keep` for each copy ([load.rs:310](../../../crates/daemon/src/model/load.rs)).
- CLI: `anima model pin <machine> <address> [--copy-id]` (and `unpin`) selects one copy and refuses a
  second match with exit code 6 ([keep.rs:69](../../../crates/anima-cli/src/model_copies/keep.rs)).
  It prints "Persisted policy: Unknown" (keep.rs:168; `persisted_policy: None`,
  [policy.rs:44](../../../crates/anima-cli/src/model_copies/policy.rs)). MCP `anima_model_keep`
  calls the same request ([memory.rs:95](../../../crates/anima-cli/src/mcp/tools/devices/model/memory.rs)),
  so it selects, refuses and reports the same way.
- Screen: [CopyKeep.svelte](../../../apps/client/src/lib/model-copies/CopyKeep.svelte) shows
  "Persisted policy: Unknown" (line 26). Its idle field starts from `copy.load?.idleSeconds`
  (line 12), so after a failed keep it starts from the value that failed. It warns only when the
  Hub accepted the report before the job ended (line 33).

### 3.3 H102: the endpoint, the catalogue and the route

- The daemon sets a server `ready` when its process tree listens on its port
  ([supervise.rs:152](../../../crates/daemon/src/model/supervise.rs)). `routers()`
  ([load.rs:255](../../../crates/daemon/src/model/load.rs)) gives a router for each ready
  `llama_server`. The tick loses a copy when its router is not in that list
  ([tick.rs:27](../../../crates/daemon/src/model/load/tick.rs)), and when the router lists the copy
  as failed or leaves it out of its list (lines 40 to 43). When the router does not answer its list,
  the tick skips the copy (line 37), so it stays `ready`.
- The wire type `ServerLoads` keeps only `server` and `models`
  ([model.rs:101](../../../crates/daemon-core/src/wire/work/model.rs)). The server `state` of K11
  Section 8 (`starting`, `ready`, `draining`, `restarting`, `failed`, `stopped`) does not reach the Hub.
- The catalogue `modelAddressModels` keys the eligible copies by model and tag
  ([catalog.rs:161](../../../crates/hub/src/fleet/compute/model_address/catalog.rs)) and gives the
  load of the last report with no time and no freshness (line 156). The route takes a copy only
  from a report of the last 60 seconds ([route.rs:25](../../../crates/hub/src/fleet/compute/model_address/route.rs),
  `preferred`, line 162). It resolves a word to the first model whose name or alias is the word
  (line 188), and filters the copies by model name and tag (line 251).
- CLI `anima model endpoint` and MCP `anima_model_endpoint` give "Unavailable off-host · listener
  unverified" on macOS and Linux ([endpoint.rs:47](../../../crates/anima-cli/src/model_library/endpoint.rs)).
  The variant screen ([VariantEndpoint.svelte:80](../../../apps/client/src/lib/model-library/VariantEndpoint.svelte))
  gives the same words and the catalogue load with no read time (line 81).
- The H102 test ([endpoint.rs:57](../../../crates/hub/tests/it/jobs/validation/endpoint.rs)) shows the
  catalogue load `ready` 61 seconds after the report.

## 4. Findings

| ID | Finding | Where | CUPID or requirement |
| --- | --- | --- | --- |
| F1 | After a failed keep write, the report and `ModelCopy.load` give the values of the failed keep. A restart gives the old values. | orders.rs:67-77; steps.rs:324-332 | Predictable (the report must tell the truth of the node); FIT-022, FIT-023 |
| F2 | Five places ignore a failed write of the keep file. The memory and the file then differ, and nothing reports it. After a restart the file wins: a mark that `end_mark` ended comes back, so the copy can return again; a mark, a return time or an interval of `mark_displaced` or of the tick goes back to its value before. The ignored write at open repeats at the next open. | orders.rs:23; steps.rs:129; tick.rs:186, 197; kept.rs:48 | Predictable (never swallow an error) |
| F3 | The H100 CLI test of a `limit_disk` keep has a load read at 18:25, before the job ended at 18:30. No CLI, MCP or screen test has the report after the failed keep, which gives the failed values (F1). | [memory_policy.rs:20](../../../crates/anima-cli/tests/it/mcp/model_library/copy_lifecycle/memory_policy.rs) | Predictable (the tests do not cover the case that the producer gives) |
| F4 | The keep screen fills its idle field from the observed load, which after F1 is the failed value. | CopyKeep.svelte:12 | Predictable; FIT-022 |
| F5 | A listening port is the whole readiness check of a server. A router that gives errors keeps its copies `ready`. | supervise.rs:152; tick.rs:37 | Predictable; CMP-006 |
| F6 | The Hub drops the server state. A copy of a `restarting` server is `ready` in the catalogue and `loaded` in the route. | model.rs:101 of daemon-core; catalog.rs:156 | Predictable; RTR-011, RTR-030 (the model request contract, Section 8.1) |
| F7 | The catalogue load has no read time. A reader cannot tell a load of 61 seconds ago from a load of now. | catalog.rs:156, 171 | Predictable; RTR-011 |
| F8 | A re-add under the same name gives a new variant. The catalogue and the route join the old copy to it by name and tag, not by `variant_id`. | writes.rs:33, 68; catalog.rs:123, 161; route.rs:251 | Predictable; LIBM-002, PULL-005, CMP-006 |
| F9 | A pulled copy and a found copy can have one address on one machine. `anima model remove` takes the first; the MCP removal refuses the second. | [remove.rs:32](../../../crates/anima-cli/src/model_copies/remove.rs); [removal.rs:50](../../../crates/anima-cli/src/mcp/tools/devices/model/removal.rs) | Predictable; PULL-009, PULL-012, LIBM-006 |
| F10 | The check "the name is an alias" is outside the transaction of the save of the add. `set_alias` checks "the alias is a model name" and inserts in its own transaction (library.rs:223; graphql.rs:152-158). At READ COMMITTED neither transaction sees the row that the other has not committed, so both can commit. The test runs the three calls one after the other; the window between two requests at the same time is code reading only. | library.rs:173-178, 223; graphql.rs:127-130, 152-158 | Predictable; LIBM-007, SEL-003 |
| F11 | The check of F10 had no test before this review. | — | Composable (a guard with no test can go away) |
| F12 | Compliant: an add under an existing name replaces the variant of the same tag, as the accepted K1 text of `addLibraryModel` says (L1-4, R-343). The CLI and MCP texts say it too. The handoff line "a new name only" limits the H95 review, not the product. The gap of a replace is the join of F8. | graphql.rs:107; [add.rs:35](../../../crates/anima-cli/src/model_library/add.rs); [sources.rs:34](../../../crates/anima-cli/src/mcp/tools/devices/model/sources.rs) | Domain-based (the code, K1 and the texts agree); LIBM-004 |
| F13 | Compliant: CLI, MCP and screens say "Persisted policy: Unknown" and "listener unverified", and `anima model pin` refuses an ambiguous address. | keep.rs:69, 168; endpoint.rs:47; CopyKeep.svelte:26 | H100, H102 |

## 5. The proposed evidence rule

This is the rule that the model of [evidence.rs](../../../crates/hub/tests/it/jobs/validation/model_evidence/evidence.rs)
applies. A read gives the value as known only when its evidence holds. Else it gives `unknown`
with the first reason of the column, in this order.

| Value | Known when | Unknown reasons, in order |
| --- | --- | --- |
| Served now | The copy is `ready` or `active` in a report of the window, the server of that report is `ready`, and an answer of that same server is in the window. | `not_loaded`, `stale`, `server_not_ready`, `listener_only` |
| Held policy | The copy has a load, and the last keep job of the copy is `done` and ended before the report. With no keep job, the load gives it. | `not_loaded`, `keep_not_done`, `report_before_keep` |
| Persisted policy | Never, in this version: no report reads the keep file. | `no_disk_reading` |
| Variant of a copy | The copy took a variant, and that variant is the variant of the library now. | `found_copy`, `variant_replaced` |

The rule infers nothing from a job that ended `done`: a done `model_keep` gives no held policy
until a later report, and a done `model_measure` gives an answer for one window only.

## 6. Workflows

| Workflow | Command or tool | Permission or refusal | Structured reason | Retry rule | Test |
| --- | --- | --- | --- | --- | --- |
| Add a repository under a new name | `anima model add <repo> --name <n>`; MCP `anima_model_add` | Operator or agent with write; an untrusted organisation needs a person (H95) | `Refused(Untrusted)`; `Validation` for a bad name | Correct the input | existing `h95_trusted_import_matches_and_never_queues_a_machine_download`, `h95_mcp_keeps_write_gating_and_cannot_confirm_untrusted_imports` |
| Add under a name that is an alias | the same | Refused | `Validation`, field `name`: "The name is an alias. Use a different name." | Use a different name | `h181_an_add_under_a_name_that_is_an_alias_is_refused` |
| Add under an existing model name | the same | Accepted; replaces the variant of the same tag, as K1 says (F12); the old copies stay joined by name and tag (F8) | — | — | `h181_a_second_repository_under_the_same_name_serves_the_old_copy_as_the_new_variant` |
| Alias set during an add | `anima model alias`, then the save of the add | Accepted today (F10). The test runs the calls one after the other; two requests at the same time are code reading only | — | — | `h181_an_alias_set_between_the_read_and_the_save_of_an_add_splits_one_word` |
| Pin or unpin | `anima model pin <machine> <address> [--copy-id <id>]` or `anima model unpin …`; MCP `anima_model_keep` | Operator or agent with write; refused for two matches | exit code 6, conflict; idle time out of 60 to 86,400 gives `VALIDATION` | Give `--copy-id` (CLI) or the copy ID (MCP) | existing `h100_cli_and_mcp_require_exact_identity_before_mutating_an_ambiguous_address` |
| Keep whose write fails | the same; daemon `model_keep` | Job `failed` | `limit_disk` | Free disk on the node, then keep again | `h181_a_failed_keep_write_is_refused_but_its_values_stay_in_the_report_until_a_restart`; `h181_after_a_failed_keep_the_load_shows_the_values_that_the_node_did_not_keep` |
| Held policy after a done keep | `anima model copies`; MCP `anima_model_copies` | Read | `report_before_keep` until a later report (Section 5) | Wait for the next report | `h181_after_a_done_keep_only_a_later_report_gives_the_held_policy` |
| Remove at a shared address | `anima model remove <machine> <address> --yes`; MCP `anima_model_remove` with `confirm` | CLI: removes the first copy; MCP: refuses the second copy | MCP: the confirmed ID is not the copy of the address | None today (F9) | `h181_removal_at_a_shared_address_takes_the_first_copy_and_cannot_name_the_second` |
| Endpoint status | `anima model endpoint`; MCP `anima_model_endpoint` | Read | "Unavailable off-host · listener unverified" | — | existing `h102_cli_and_mcp_agree_on_exact_machine_alias_and_off_host_boundary`, `h102_read_key_sees_the_library_alias_and_device_catalogue_without_listener_authority` |
| Route at the model address | `routeModelRequest` through the local address | Credential of the device | `no_validated_copy`, `model_unknown`, `policy_stops`, `wait_refused` | The `retryAfter` of the answer (model request contract, Section 12) | `h181_a_report_whose_server_restarts_still_routes_its_copy_as_loaded`; `h181_a_fresh_report_routes_a_copy_whose_last_answer_is_old` |
| Router that does not answer | daemon tick (no command) | Copy stays `ready` (F5) | — | — | `h181_a_port_that_listens_keeps_a_copy_ready_and_a_server_that_does_not_listen_loses_it` |

## 7. Proposed contract diff (not applied, CON-001)

Each part is a proposal for the decision named. No part is accepted.

### 7.1 K11 (`contracts/compute/model-work.md`, Section 11.1, R-484), for OD-HOST-114

After "then moved into place with `renameat` (Section 10).", add:

> When the write fails, the daemon keeps the `keep` that it held before the order, and the order
> fails with `limit_disk`. A copy that had no entry before the order gets none.

With this text the report never gives the values of a failed write. It still gives values that no
file holds in one case: a copy that loaded with the default keep and has no entry has no file
(`writes` is false, steps.rs:272), and the report gives the defaults. Today `keep` makes the new
entry before the write (orders.rs:66); with option A a failed write removes it again.

F2 (a failed write of a mark, a return time or an interval) needs a sentence of the same kind.
This review proposes no text for it: the compute owner chooses it in T2.

With option B of the decision, the text becomes: "When the write fails, the daemon holds the new
values, the order fails with `limit_disk`, and each entry of `models` of that copy has
`"saved": false` until a write succeeds." This adds a member to the report of Section 11.1.

### 7.2 K1 (`contracts/schema.graphql`), for OD-HOST-116

```graphql
type ModelLoad {
  # … existing fields …
  "The state of the server of the load in the same report (K11 Section 8); null when the report did not give it."
  serverState: ModelServerState
}

enum ModelServerState { STARTING READY DRAINING RESTARTING FAILED STOPPED }

type ModelAddressCopy {
  # … existing fields …
  "When the machine ended the report that gave load; null with no load."
  readAt: DateTime
  "The last correct answer of the server of the load for this copy; null when none is in the window."
  answeredAt: DateTime
}
```

For OD-HOST-115: option A adds a refusal to the text of `addLibraryModel`, "VALIDATION on name while a
copy of a variant that the add replaces is on a machine". Option B adds to that text "The copies of
a replaced variant stay; the model address does not route them", and this member:

```graphql
type ModelCopy {
  # … existing fields …
  "False when the library replaced the variant that this copy took at its pull (H181 F8); null for a found copy."
  variantCurrent: Boolean
}
```

### 7.3 Model request contract (`contracts/compute/model-request.md`, R-466), for OD-HOST-116

In Section 8.1, rule 2 (the candidates; the fixed rule of R-165 and OD-C10), after "whose last report is not older than 60 seconds", add
"and whose server is `ready` in that report". In Section 5, add `readAt` to each copy of
`anima.variants[].copies[]`.

For OD-HOST-115, option B, add to rule 2: "A copy whose variant the library replaced is
not a candidate."

### 7.4 K2 (`contracts/database.md`)

No change for the options A of OD-HOST-114 and OD-HOST-116. Option B of OD-HOST-114 needs none in the Hub. A constraint across names and aliases (T1) needs a migration. The server
state of 7.2 is a member of the stored report and needs no column. If the Hub keeps the last
answer of a copy, the migration takes the next free number at implementation.

## 8. Proposed follow-up tasks

The coordinator gives the numbers.

| Task | Content | Needs |
| --- | --- | --- |
| T1 | Close the race of F10 in both paths. Either lock the word in the add and in `setModelAlias` before each check, in the transaction that inserts it, or keep names and aliases under one unique constraint (a migration, next free number at implementation). Move the check of the add into its save transaction. Keep the refusal test of this record, and add a test with two transactions at the same time. A correction of a defect; no contract change. | compute owner |
| T2 | Daemon: give the keep write the order of OD-HOST-114 in `keep` and `kept_after`, and a rule for the five ignored writes of F2 (`end_mark`, `mark_displaced`, the two ends of a return in the tick, the mark at open); add the report after a failed keep to the H100 CLI, MCP and screen tests, and correct the idle field of the keep screen. Replace `kept_failure.rs` and `policy.rs` of this record. | OD-HOST-114, compute owner |
| T3 | CLI and MCP: `anima model remove` refuses two copies at one address and takes `--copy-id`; `anima_model_remove` takes the copy from `confirm` among the copies of the machine and address. Replace `removal_choice.rs` of this record. | compute owner |
| T4 | Hub: keep the server state of the report, give `serverState`, `readAt` and `answeredAt`, and route only a copy of a `ready` server. CLI, MCP and the variant screen give "served: unknown (reason)" by Section 5. Replace `reach.rs`, `evidence.rs` and `listener.rs` of this record. | OD-HOST-116, compute owner, CMD-030 |
| T5 | Library and route: the replacement rule of OD-HOST-115, and the join of copies to variants by `variant_id` in the catalogue and the route. Replace `collisions.rs` of this record. | OD-HOST-115, compute owner |

No human check is added. The tests of this record run with no real machine, and T1 to T5 can be
proved by the gates.

## 9. Questions for the operator

The rows are in the open decisions of the plan.

- **OD-HOST-114.** When the daemon cannot write the keep file of a copy, what does it hold in
  memory? Each option changes K11 Section 11.1 (R-484). A: the keep before the order (Section 7.1).
  B: the new values, with a new report member `saved: false` until a write succeeds.
  Recommendation: A. It holds T2.
- **OD-HOST-115.** What happens to the copies of a variant that an add under an existing name
  replaces? The accepted K1 text of `addLibraryModel` (L1-4, R-343; the trust of R-751) permits the
  replace. A: refuse the add while a copy of that variant exists; this amends that K1 text. B:
  accept it; the copies stay, the catalogue and the route skip them, and the copy list shows
  `variantCurrent: false`; this amends that K1 text, K1 `ModelCopy` and rule 2 of Section 8.1 of the
  model request contract (R-466). C: keep today's join by name and tag; no text changes.
  Recommendation: B. It holds T5.
- **OD-HOST-116.** What may the Hub call "served", and may the route take a copy of a server that
  is not `ready`? A: only an answer of the same server in the window is "served" (Section 5); the
  route takes only a copy of a `ready` server; the catalogue gives `readAt`. This changes rule 2 of
  Section 8.1 of the model request contract (R-466; the fixed rule of R-165 and OD-C10), its
  Section 5, and K1 (Section 7.2). B: as A, but rule 2 of Section 8.1 does not change.
  Recommendation: A. It holds T4.

## 10. Tests and commands

The tests:

- Daemon, production code:
  [kept_failure.rs](../../../crates/daemon/tests/it/model_work/claim/loads/kept_failure.rs) (the keep
  write) and [listener.rs](../../../crates/daemon/tests/it/model_work/claim/loads/listener.rs) (the
  router that does not answer).
- Hub, production code with synthetic reports:
  [collisions.rs](../../../crates/hub/tests/it/jobs/validation/model_evidence/collisions.rs),
  [policy.rs](../../../crates/hub/tests/it/jobs/validation/model_evidence/policy.rs) and
  [reach.rs](../../../crates/hub/tests/it/jobs/validation/model_evidence/reach.rs), with the synthetic listing
  in [model_evidence.rs](../../../crates/hub/tests/it/jobs/validation/model_evidence.rs).
- Hub, MODEL: [evidence.rs](../../../crates/hub/tests/it/jobs/validation/model_evidence/evidence.rs). The
  calls of `served`, `held_policy`, `persisted_policy` and `variant_of` in the three files above,
  and the one test in this file, test the model, not the Hub.
- CLI and MCP, production code against the fake Hub:
  [removal_choice.rs](../../../crates/anima-cli/tests/it/mcp/model_library/copy_lifecycle/removal_choice.rs).

Version 1.1 renamed the test modules to domain names (the test names keep the prefix `h181_`) and
split the daemon file in two. Its runs are in the last table of this section. The tables below
are of version 1.

The commands of version 1 ran in the worktree of the branch with `DATABASE_URL` unset, on the merge
`e7bcfd98e` (the work commit `ffea23d0f` merged with `origin/hosted/h178-delivery-revalidation` at
`170e964d7`). The wrapper `quality/bin/with-postgres.ts` gives each Hub run its own throwaway
PostgreSQL server. The machine was shared, at a load of 40 to 65 on 28 cores; the free disk was
above 80 GB at each build.

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 cargo nextest run -p anima-daemon --test it -E 'test(/h181/)' --no-fail-fast` | 2 tests run: 2 passed. |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h181/) \| test(/h102_/) \| test(/rtr_030/) \| test(/fit_023/) \| test(/pull_012/)' --no-fail-fast` | 13 tests run: 13 passed (the 9 of H181 and the H102, RTR-030, FIT-023 and PULL-012 neighbours). |
| `CARGO_INCREMENTAL=0 cargo nextest run -p anima-cli --test it -E 'test(/h181/) \| test(/h100_/) \| test(/h97_/) \| test(/h95_/) \| test(/h102_/)' --no-fail-fast` | 12 tests run: 12 passed. |
| `cargo fmt --check -p anima-hub -p anima-daemon -p anima-cli` | Passed. |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-daemon --tests -- -D warnings`, the same for `-p anima-hub` and `-p anima-cli` | Each passed. |
| `bun run quality:limits`, `quality:names`, `quality:imports`, `quality:register`, `quality:documents` | Each passed. The register wrote no change. |

The mutant runs. Each mutant changed one guard in place, ran the tests of the third column, and
restored the file with `git checkout -- <file>`. Each restore left the file equal to the commit.

| Mutant | Change | Tests run | Result |
| --- | --- | --- | --- |
| M1 | daemon `keep` ([orders.rs:77](../../../crates/daemon/src/model/load/orders.rs)): `self.save(copy)` becomes `let _ = self.save(copy); Ok(())` | daemon `h181` | 1 of 2 failed: the failed-write test, at "the job of the keep fails" (`Ok(())` for `Err(LimitDisk)`). |
| M2 | daemon tick ([tick.rs:27](../../../crates/daemon/src/model/load/tick.rs)): delete `lost.push((copy.held.copy, true));` | daemon `h181` | 1 of 2 failed: the reachability test, at "a server that the supervisor no longer lists as ready loses its copies". |
| M3 | Hub `library::read` ([library.rs:174](../../../crates/hub/src/fleet/compute/library.rs)): the alias guard gets `&& false` | Hub `h181` | 1 of 9 failed: `h181_an_add_under_a_name_that_is_an_alias_is_refused` (the read gave `Ok`). |
| M4 | CLI keep ([keep.rs:69](../../../crates/anima-cli/src/model_copies/keep.rs)): the second-match guard gets `&& false` | CLI `h100_cli_and_mcp_require_exact_identity` | 1 of 1 failed: exit code 0 for 6. |
| M5 | MCP removal ([removal.rs:54](../../../crates/anima-cli/src/mcp/tools/devices/model/removal.rs)): the `confirm` guard gets `&& false` | CLI `h181` and `h97_mcp_requires` | 2 of 2 failed: both removed the first copy for a different `confirm`. |
| E1 | model `served`: the server-state guard gets `&& false` | Hub `h181` | 1 of 9 failed: `h181_a_report_whose_server_restarts_still_routes_its_copy_as_loaded` (`Known` for `server_not_ready`). |
| E2 | model `served`: delete the window of the answer | Hub `h181` | 1 of 9 failed: `h181_a_fresh_report_routes_a_copy_whose_last_answer_is_old` (`Known` for `listener_only`). |
| E3 | model `held_policy`: the `DONE` guard gets `&& false` | Hub `h181` | 1 of 9 failed: `h181_after_a_failed_keep_the_load_shows_the_values_that_the_node_did_not_keep` (`Known((true, 60))` for `keep_not_done`). |
| E4 | model `held_policy`: delete the comparison with the read time | Hub `h181` | Did not compile (`read_at` never read). Run again as E4b. |
| E4b | model `held_policy`: compare with the read time plus 365 days | Hub `h181` | 1 of 9 failed: `h181_after_a_done_keep_only_a_later_report_gives_the_held_policy` (`Known((false, 600))` for `report_before_keep`). |
| E5 | model `variant_of`: accept each variant | Hub `h181` | Did not compile (unreachable pattern). Run again as E5b. |
| E5b | model `variant_of`: the guard `took == now` gets `\|\| true` | Hub `h181` | 1 of 9 failed: `h181_a_second_repository_under_the_same_name_serves_the_old_copy_as_the_new_variant` (`Known` for `variant_replaced`). |
| E6 | model `served`: the window of the report gets `&& false` | Hub `h181` | 1 of 9 failed: `h181_the_model_gives_unknown_for_an_old_report_a_copy_not_loaded_and_a_found_copy` (`Known` for `stale`). |

The other cases of that last test (`not_loaded`, `found_copy`) had no mutant of their own. The
assertions that pin a gap (marked "gap:" in the tests) are not guards: a correction of the gap
makes them fail, and the follow-up task then replaces the test.

Version 1.1, on the same tree with the corrections of the independent review (the test bodies
did not change; the mutant runs of version 1 were not repeated):

| Command | Result |
| --- | --- |
| `CARGO_INCREMENTAL=0 cargo nextest run -p anima-daemon --test it -E 'test(/h181/)' --no-fail-fast` | 2 tests run: 2 passed, in `loads::kept_failure` and `loads::listener`. |
| `CARGO_INCREMENTAL=0 bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub --test it -E 'test(/h181/)' --no-fail-fast` | 9 tests run: 9 passed, in `validation::model_evidence`. |
| `CARGO_INCREMENTAL=0 cargo nextest run -p anima-cli --test it -E 'test(/h181/)' --no-fail-fast` | 1 test run: 1 passed, in `copy_lifecycle::removal_choice`. |
| `cargo fmt --check -p anima-hub -p anima-daemon -p anima-cli` | Passed. |
| `CARGO_INCREMENTAL=0 cargo clippy -p anima-daemon --tests -- -D warnings`, the same for `-p anima-hub` and `-p anima-cli` | Each passed. |
| `bun run quality:documents`, `quality:limits`, `quality:names`, `quality:imports`, `quality:register` | Each passed. `docs/operator-queue.md` lists OD-HOST-114 to OD-HOST-116. |

## 11. The model and the limits of this review

- The model is a test device. It is not the proposed implementation. It takes the server state from
  the body that the test sent, because the Hub drops it (F6). It takes the answer from
  `compute.validations` and the end of its `model_measure` job. A record of use would count too; no
  test sends one.
- The window is the 60 seconds of the route. The model does not decide whether a catalogue read
  needs the same window.
- The Hub tests send the report after a failed keep with the new values. The daemon test proves
  that the daemon sends them; the two tests do not run together.
- The daemon test of the failed write sets the keep folder to mode 0500. It assumes that the test
  user is not root and that the file system is Unix.
- The router that does not answer is a port that answers 503. A real llama-server can fail in other
  ways (a hang, a closed socket); this review did not try them.
- The route of the found copy at a shared address was not tested. The CLI test uses the fake Hub:
  it proves the selection of the CLI and the MCP tool, and the Hub test proves that the two copies
  exist.
- Nothing in this review proves that a model is served on a real machine.
