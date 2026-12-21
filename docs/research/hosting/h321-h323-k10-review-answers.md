# Record: answers to the review of the K10 text of tasks H321 to H323 (version 0.13, proposed)

| Item | Value |
| --- | --- |
| Document | The answer of the writer to each finding of [the review](h321-h323-k10-review.md) of the proposed version 0.13 of K10 [work-route.md](../../../contracts/work-route.md) (tasks H321, H322 and H323 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md), HOST-069 to HOST-071). It adds no requirement (PLN-010). |
| Version | 3 |
| Date | 2026-12-20 |
| Status | Each finding of the read, the re-read (Section 3) and the confirmation (Section 4) has its change, or the reason why it is not taken. The review record is not changed. Version 0.13 stays proposed until a ruling accepts it (K10 Section 14). |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. The findings and what changed

| Finding | Answer | What changed |
| --- | --- | --- |
| F1 (blocker) | Taken | The hub adds the member `applicationApplyCancelV1: true` to an `application_apply` that it gives to a claim with the same member, and keeps that it did for the attempt (migration 1135 since F19, `jobs.application_apply_cancel_offers`). The daemon sends `start_cancellable_v1`, and can thus write the step `start`, only for an item with the member; it removes the member before the item goes to the program. Tests: the daemon unit test of the member, and the Linux socket test `host_070_an_apply_with_no_mark_starts_plain_and_writes_no_step_start` (a program that can cancel and an item with no member: a plain start, no step `start`). K10 Sections 4 and 6.4.6. |
| F2 | Taken | The daemon sends `applicationApplyCancelV1: true` in its claim when its program answers `cancel_v1_available`. The hub refuses the cancel of an item that a machine holds with an attempt that has no member, with the new K1 refusal `NOT_CANCELLABLE`, and `cancellable` is then false. An item that waits stays cancellable. The `anima` command and Hosting say "update Anima on this machine". Tests: the hub test of an older holder, the command test and the screen test of the refusal. K10 Section 6.4.6; K1 `cancellable`, `cancelApplicationApply` and `ApplicationApplyCancelRefusal`. |
| F3 | Taken | The new stop reason `cancel` (daemon-core `StopReason::Cancel`; since F18 the hub keeps it with the marked attempt, not in `jobs.stop_reason`) goes only to the holder of a marked attempt. The stop `operator` keeps the rules of Section 7 for each type: the daemon reads only `cancel` as a cancel. A later stop of a different reason replaces a recorded `cancel`. K1 `stopJob` now says that it is the stop `operator` of Section 7 and not a cancel. Tests: the hub test of a `stopJob` after a cancel, and the daemon tests of the stop `operator` after the start. K10 Section 7, "Stop". |
| F4 | Taken | The program reads the name and the subnets of each network of the engine. A network that the engine has keeps the subnet that it has: the final form gives its recorded subnet again only when the engine has that subnet, else it gives no `ipam`, the record drops the entry, and the log has `network=<name> subnet=engine`. Thus no Compose version makes a network of an installed project again because of the program, and the project is never left stopped for it. Tests: a network that exists with a subnet of the engine, and one that exists with its recorded subnet. K10 Section 6.4.4. |
| F5 | Taken, but for the readiness | On Linux the program reads each table of `/proc/net/fib_trie` (`Local`, `Main`, each table of a policy rule, the table 52 of Tailscale), with no default route and no `THROW`. A recorded subnet that something now overlaps gets a new subnet, or none, when its network does not exist, and the log has `network=<name> subnet=overlap`; a network that exists keeps its subnet (F4) with the same line. The text names the limits: no route on a Mac. Not taken: the overlap in the readiness of the machine, as it needs a new member of the claim or of K8; the log line names it. Tests: the parse of a trie with the table 52, a policy table and `THROW`, and a recorded subnet that a route now overlaps. |
| F6 | Taken | "the cause `cancelled`"; the text says that `stopJob` of an item that waits gives the cause `operator`. |
| F7 | Taken | "a person login only (a login, a browser session or a command-line token of a person), never an API key, an MCP tool or a builder", and one sentence below the table of Section 6.4.12. |
| F8 | Taken | "The point of the cancel is the first step that changes the project: today the start of `up`; when the copy is built (task H61), the stop of the project before the copy." |
| F9 | Taken | The program sends `starting` after the admission of the maintenance lock of Anima OS (`Dispatch::begin`); a busy lock fails the item `busy` before `starting`, with no change. The text says so. |
| F10 | Taken | "No file from the hub other than the two files of the item is read for this. For the subnets the program also reads the facts of the machine that the paragraph below names." |
| F11 | Taken | The text names the pools of Podman (`10.88.0.0/16`, and `/24` networks of `10.89.0.0` to `10.255.255.0`) and says that the check does not see a network of Podman with no running container. The claim about Runtipi is removed: no source holds it. |
| F12 | Taken | One sentence: the program gives an IPv4 subnet only; the engine chooses an IPv6 subnet as before. |
| F13 | Taken as text | The text says that a cancelled first install leaves the folder with no final form, as a first install that failed before its start: the program counts the application for its pulled images and its subnets, the hub keeps the application bound to the machine with no version, and the next apply or `application_remove` clears it. The cancel does not remove the folder: the record of the pulled images must stay for `docker_prune`, and the same state exists today after a failure. |
| F14 | Taken | The program writes `subnet=record_unreadable application=<UUID>` to its log; the item fails with the cause `step_failed`. The text names the remedy: remove that application, or its `files/subnets.json`. |
| F15 | Taken | "`pull_and_start` then means the steps before the start: the pull and the checks after it." |
| F16 | Not taken | The client keeps the rule for a newer application on an older hub: a read or a queue that the hub does not know ends with "This hub is older than this application. Update the hub to use this." (`UNSERVED`, R-790), and no install is queued in part. R-790 also gives `anima` a nightly channel, and U29 asks some device reads again on an older hub. The two reads `anima containers applies` and `anima containers status` (and their MCP tools) could do the same, but K1 `queuedAt` is not null and an older hub has no value for it, so a second read needs a new shape for each caller. Until a task does that, such a read on an older hub fails with the error of the hub, which names the unknown field. This is K1, not K10. |
| F17 | Taken | Section 14 has the entry of version 0.13: proposed by R-918, item 5, read by a separate reviewer, not accepted. The ruling that accepts it goes there. |

## 2. The changes outside K10

The code is in the commits `95d429339` (F1 to F3: the hub, the daemon, K1, the `anima` command and the client) and
`cc899f5b6` (F4, F5, F9 and F14: the applications program) of the branch `hosted/runtipi-apply`; the text is in the
commit that adds this record.

- Migration `1135_jobs_application_apply_cancel.sql` (2238 before F19) adds the table of the marked attempts, with
  the time of the cancel of each (F18). It does not change `jobs.jobs.stop_reason`.
- The log of the program has one line for each note of a network (`engine`, `overlap`, `none`), with the name of
  the network, in place of one line `subnet=none` for each project.
- The human check HT-NEW-applycontrol has the steps of an older machine, an older hub, a network of an earlier
  apply and a route of Tailscale.

## 3. Answers to the re-read (2026-12-20)

The re-read is Section 7 of [the review](h321-h323-k10-review.md). The code is in the commits `5f392ff41` and `b7088ab22` (F18 and
F19: the hub, the migration and K2), `dc610c250` (F20: the daemon) and `35bb06864` (F21 and F22: the applications
program); the text is in the commit that adds this section.

| Finding | Answer | What changed |
| --- | --- | --- |
| F18 (important) | Taken, the first change | The hub keeps the cancel of a held apply as `asked_at` of its row in `jobs.application_apply_cancel_offers` (one row for each marked attempt), and answers the stop `cancel` from it when the item has no other stop. `jobs.stop_reason` holds only the reasons that the hub before the migration reads; its check is not changed, so the database refuses a row with `cancel`. A later stop of Section 7 is the stop of the row, as before version 0.13, and replaces the cancel in each answer. The previous hub reads each row; it does not read the new table, and thus does not send a cancel that is open (the item ends as it would with no cancel). The migration only adds, so it is not in `NOT_COMPATIBLE`. Test: `host_070_the_hub_before_1135_reads_each_row_while_a_cancel_is_open` reads `stop_reason` of each row with the stop reasons of the hub before the migration, while the cancel is open and after a later `stopJob`. |
| F19 (important) | Taken | The migration is `1135_jobs_application_apply_cancel.sql`. K2 has its row after 1134: the table, its columns, and that the check of `stop_reason` does not change. Item 5 of R-918 permits this change of K2; the commit names it. |
| F20 (minor) | Taken, the first change | When the item has the member but the second probe fails, the daemon reports the step `start` in a report after the one of `pull_and_start`, and only then sends the plain start. The hub then refuses each later cancel (`PROJECT_STOPPED`). The daemon drops a stop `cancel` in the answer to that report, and that stop does not hold the start. A cancel that the hub took before it read `pull_and_start` cancels with no change, as before. Test: the Linux socket test `host_070_a_marked_apply_that_starts_plain_writes_the_step_start_first`. K10 Sections 6.4.6 and 7. |
| F21 (minor) | Taken | The parse of `/proc/net/fib_trie` leaves out the routes `LOCAL`, `BROADCAST`, `MULTICAST` and `ANYCAST`, as `THROW`; the addresses of the interfaces come from the interfaces. Tests: the trie test now has a `LOCAL`, a `BROADCAST` and a `MULTICAST` route, and a new test gives an existing network the entries of its bridge (the route, the gateway and the broadcast address) with no note. K10 Section 6.4.4. HT-NEW-applycontrol step 2 asks for no line `subnet=`. |
| F22 (minor) | Taken, the first change | A network that the engine has with one IPv4 subnet that is a `/26` of the range gets that subnet again and the record takes it, when the record has no subnet that the engine has for it. Only the program gives such a subnet, so the network was made with that `ipam`. Thus the remedy of an unreadable record changes no network. Test: `host_069_a_network_that_exists_with_a_subnet_of_the_range_and_no_record_keeps_its_ipam`. K10 Section 6.4.4; HT-NEW-applycontrol step 10. |

## 4. Answers to the confirmation (2026-12-20)

The confirmation is Section 8 of [the review](h321-h323-k10-review.md).

| Finding | Answer | What changed |
| --- | --- | --- |
| F23 (minor) | Taken, the first change (the simpler one) | K10 Section 4 names the limit: on the way back to a hub before version 0.13, an item that the newer hub gave with the member and that a machine still holds ends `failed` with the cause `orphan` at its step `start`, and after `starting` the project can have changed. The daemon does not send the report again with no line `start`: that needs a second path of the report for one case of the way back. |
| F24 (minor) | Taken | Test `host_070_an_apply_with_an_open_cancel_gets_no_more_files`: the file `compose_file` is released, then the cancel is asked, then the file `environment_file` of the same attempt is refused. The remark of Section 8.2 is taken too: the comment of the check `is_held` in `facts_in` now says that it is a guard. |
