# K10 — Work route: claim, report, log, stop and a secret for one job

Application channel amendment: **accepted**, R-NEW-channeltext (operator, 2027-01-01, CON-001), with R-NEW-appidentity. It is the text of task H205 of [hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md): the switch "The hub may open applications" at the machine, and the proof of the exact container before a byte of the hub reaches an application. It is in the new Section 6.4.16 and in Sections 2, 4, 6.4.1, 6.4.2, 6.4.5, 6.4.6, 6.4.8, 6.4.9, 6.4.11 and 6.4.15. A reviewer separate from its writer read it ([h205-contract-review.md](../docs/research/hosting/h205-contract-review.md)). [h205-contract-text.md](../docs/research/hosting/h205-contract-text.md) gives the reasons. Nothing of it is built. It is an amendment, as the Sessions amendment, and takes no number of a version.

Storage places amendment: **accepted**, R-926 (operator, 2026-12-22, CON-001). It is the text of step H327 a of [hosting-storage-places.md](../docs/proposals/hosting-storage-places.md) (HOST-074, its Section 10), with OD-HOST-129 to OD-HOST-133 of [hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md) as R-924 decides them. It adds storage places and the media place for the volumes of applications, in Sections 4, 5, 6.4.2, 6.4.4, 6.4.5, 6.4.6, 6.4.8, 6.4.9, 6.4.15 and 7; each part has the mark "accepted by R-926 (H327 a)". A reviewer separate from its writer read it before the ruling ([h327a-contract-review.md](../docs/research/hosting/h327a-contract-review.md)). Nothing of it is built. It changes no actor of Section 6.4.12, no rule of Section 6.4.3 and no rule of Section 8. A file from the hub still names no path, no `driver`, no `driver_opts` and no `subpath`. [h327a-contract-text.md](../docs/research/hosting/h327a-contract-text.md) lists each change and each difference from the design. It is an amendment, as the Sessions amendment, and takes no number of a version.

Tools of a lead amendment: **accepted**, R-985 (operator, 2026-12-29, CON-001), Section 6.5 E: the route `POST /work/v1/thread-tools` and the optional member `tools` of an `agent_thread` item (task WK4 of [workstreams.md](../docs/proposals/workstreams.md)).
Wake of a lead amendment: **accepted**, R-989 (operator, 2026-12-30, CON-001), Section 6.5 E: the optional member `leadTools` of a claim, and the seventh tool, `anima_workstream_start_piece` (task WK5 of [workstreams.md](../docs/proposals/workstreams.md)).
Standing stop amendment: **accepted**, R-999 (operator, 2026-12-30, CON-001), Section 6.5 C: a stop of a launch that the hub keeps with no end time, and its end of each thread below: the optional member `treeStops` of a claim and the command `stop_tree` (task WK9 of [workstreams.md](../docs/proposals/workstreams.md)). No route changes.

TH30 amendment: **accepted**, R-460 (2026-11-25), Section 6.5.

Sessions amendment: **accepted**, R-770 (2026-12-08, CON-001), Section 6.5 (the members `session` and `unattended`, the cause `session_unknown`, and the account of the Write tier). The draft text was Section 6.16.1 of [agent-threads.md](../docs/proposals/agent-threads.md) and [agent-sessions.graphql](agent-sessions.graphql); task TH208 moved it here.

Version 0.12 as amended by R-920 (operator, 2026-12-19, CON-001): the setup sets "Graphics processors" on when it finds a graphics processor that a container can use, and says so (OD-HOST-125, task H285), in Section 6.4.2.

Version 0.12: **accepted**, R-916 (operator, 2026-12-19, CON-001), which approves task H281 of [hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md), whose row names this claim member; the text of R-916 names version 0.11 only, and its words "if you need to update the schema, update the schema" cover this addition: the claim member `graphicsProcessors`, in Section 4. A reviewer separate from the writer read this text on 2026-12-19 (the H281 review), and it has the corrections of that read.

Version 0.11: **accepted**, R-916 (operator, 2026-12-19, CON-001): the setting "Graphics processors" at the machine and the keys `gpus`, `devices` and `shm_size` of a service (task H279 of [hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md); `shm_size` as OD-HOST-51 decided, R-803), in Sections 6.4.2 and 6.4.4.

Version 0.10: **accepted**, R-822 (operator, 2026-12-10, CON-001; R-795): the terminal in a running container (HOST-024, task H12), in a new Section 6.4.14 and in Sections 2, 3, 6.4.2, 6.4.13, 11, 12 and 15.9. The text is Section 20 of [hosted-applications-stage-2.md](../docs/proposals/hosted-applications-stage-2.md). It reverses the answer of 2026-12-05 that Section 15.9 recorded: each opening of a container terminal needs the signature of the key of the hub. The number 0.10 follows 0.8 and 0.9, which other branches take (the setting "Public ports" and the adopted list); it may change at the merge. Nothing of it is built yet. A reviewer separate from the writer read it in this file on 2026-12-10 ("Read of the contract text (2026-12-10)" in [security-findings.md](../docs/security-findings.md)); this text has the corrections of that read, which the addendum to R-822 records as within the approved intent, and the change of K-E5 Section 3a of R-821. A re-read of the corrections (2026-12-10, "Re-read of the corrections (2026-12-10)") found that the list of the rights did not read the masked and read-only paths (SF-489) and was wider than Section 6.4.4 (SF-477); this text has those corrections too, which the second addendum to R-822 records. A second re-read (2026-12-10, "Second re-read (2026-12-10)") found no High finding; this text has its corrections (the inspect of a volume, the limits, the networks, the forms of root), which the third addendum records. The build comes next.

Version 0.9: **accepted**, R-823 (operator, 2026-12-10, CON-001): the list of adopted projects that a machine reports in a claim (task H16, HOST-031, R-211), in Section 7, "The adopted list", and in one sentence of Sections 2 and 4. It changes no rule of `adopted_apply`, no actor of Section 6.4.12 and no setting of Section 6.4.2. A reviewer separate from the writer read it (R-251).

A2 amendment: **accepted**, R-809 (operator, 2026-12-06, CON-001), the paragraph "The recipe `desktop_release` (A2 amendment)" of Section 6.1 and the change of the default of `buildRecipes` in the source-build placement amendment. The text is Sections A2.2 and A2.3 of [projects-and-builds-plan.md](../docs/plans/projects-and-builds-plan.md), after two reads by reviewers separate from the writer (its Section A2.8).

Version 0.8 as amended by R-827 (operator, 2026-12-05, CON-001): a claim with no `publicPorts` changes no consent, and the daemon sends the member at each poll while paired.

Version 0.8: **accepted**, R-828 (operator, 2026-12-05, CON-001): the setting "Public ports" at the machine and the claim member `publicPorts`, from which the hub sets the consent at the machine of each public route (OD-HOST-43, R-390, SF-391, task H21), in Sections 4 and 6.4.2. The text is Section 19 of [hosted-applications-stage-2.md](../docs/proposals/hosted-applications-stage-2.md), after a read by a reviewer separate from the writer (its Section 19.6). It is built on the branch `hosted/routes-machine-consent`.

Version 0.7: **accepted**, R-750 (operator, 2026-12-05, CON-001; OD-W55): the key of a device (task W7; R-186, SF-006), in the new Section 15 and in sentences of Sections 2, 6.4.1, 6.4.2, 6.4.8, 6.4.9, 6.5, 8, 11 and 13, with the changes of K8 in its Section 12. The text is the section "The key of a device" of [projects-and-builds-plan.md](../docs/plans/projects-and-builds-plan.md), version 2.17, after a read by a reviewer separate from the writer (Section 15.12), with the options that the operator chose. Nothing of it is built yet.

Version 0.6: **accepted**, R-689 (operator, 2026-12-05, CON-001): the copy of the data before an update and the way back with data (HOST-054, task H61), in Sections 6.4.5, 6.4.6, 6.4.8, 6.4.9, 6.4.12 and 7. The text is Section 17 of [hosted-applications-stage-2.md](../docs/proposals/hosted-applications-stage-2.md), after a read by a reviewer separate from the writer (its Section 17.8). Nothing of it is built yet.

The first item of Section 6.4.13 (the use of each container is read by the daemon from the control groups) was changed by R-820 (operator, 2026-12-05; HOST-018, task H10; CON-001).

Status: **accepted** (R-209, operator, 2026-11-19: "I accept the work route contract K10, version 0.3, as written in `contracts/work-route.md`, and for each open finding of its security review I accept the state that `docs/security-findings.md` gives."; task W1 of [projects-and-builds-plan.md](../docs/plans/projects-and-builds-plan.md); version 0.3, 2026-11-18; version 0.4 and version 0.5, 2026-11-19). It changes only by a ruling (CON-001), with the one exception that R-251 gives for corrections of the text. Version 0.4 adds the container work types (Section 6.4, and the paragraphs "Container types (version 0.4)" in Sections 1 to 9 and 13, and sentences in Sections 11 and 12). It is the second part of R-209: "I approve Section 4 of `docs/proposals/hosted-applications-stage-2.md` as the text of the container work types for a security review. It becomes version 0.4 of the contract when that review has no finding that I have not decided." Three separate reviewers read the text (SF-015 to SF-069 of [security-findings.md](../docs/security-findings.md)); the operator decided each point that needed him (R-226 to R-238, R-246); the third reviewer wrote: "No finding remains that the owner has not decided; the open points are changes of the text." Those changes are in this text; no reviewer of the security review read the text after them. A fourth separate reviewer then read version 0.4 as it is in this file (SF-070 to SF-089) and wrote the same last line: no finding remains that the owner has not decided; the open points are changes of the text. Version 0.5 has those changes and no other: more exact forms, eleven sentences that contradicted each other, and one sentence that was wider than R-211. It decides nothing new, but it adds rules that bind the hub and the daemon (the limits of items, the end of an item that no machine claims, the check of `result` by the hub, more causes of a refusal, the maximum time of a command). Version 0.5 is the text in force by R-251 (operator, 2026-11-19, relayed). By the same ruling a later correction of this text needs no ruling only when a reviewer separate from the writer has written that it needs no decision of the operator and the owner of this file has agreed; such a correction is recorded here with both names and changes the version number. That rule never covers a change of what a machine may do, of which actor may ask, of the default of a setting, or of a risk that the operator accepted. Version 0.4 changes no rule of `build` and `runner`, apart from the sentences that say so. Version 0.3 has the answers of the operator to three findings (R-185: SF-003, a machine with no list of repositories refuses each item; R-186: SF-006, the device list now and the device key later; R-187: SF-013, accepted). Version 0.1 was the text that the security review read; version 0.2 has the changes that the review asked for, and each is marked with its finding (SF-003 to SF-014). R-160 (operator, 2026-11-18) confirmed the work route and its default. The security review of this text is in [security-findings.md](../docs/security-findings.md), entries SF-003 to SF-014; the acceptance closes none of them: each keeps the state that the document gives, and each that is Open stays Open until code exists.

Requirements: USE-001 to USE-009 and JOB-010, JOB-011 of [jobs.md](../docs/proposals/jobs.md); PRO-006, PRO-022 to PRO-024, PRO-029, PRO-030, PRO-034, PRO-039 to PRO-043, PRO-050 of the plan above; MET-013, MET-020, LOG-005, LOG-007, LOG-012 of the design specification. The number K9 is reserved for the link ([s6-spec-delta.md](../docs/plans/one-click/s6-spec-delta.md)).

This contract is the interface by which the hub gives an item of work to `anima-daemon` on a machine. It is a new contract, not a change to K8 ([daemon-push.md](daemon-push.md)), as [jobs.md](../docs/proposals/jobs.md), "Needs", says. K8 has one sentence that the ruling for K10 must change: "The daemon makes no other request." With K10 the daemon makes the requests of K8 and of K10 and no other.

What this contract does not hold: the placement of work (PRO-051), the isolation on the machine (task W2), the files that a build gives back to the hub (task A3; a `desktop_release` of task A2 gives back none, Section 6.1; the old path is BLD-060 to BLD-066), the calls to GitHub for a runner (task B2, K-E1), and one contract for results that the model work shares ([jobs.md](../docs/proposals/jobs.md), "Needs").

## 1. Terms

| Term | Meaning |
| --- | --- |
| Item | One unit of work that the hub keeps in its queue (PRO-050). |
| Work type | What an item is. The list is fixed: `build` and `runner` (JOB-011). |
| Kind | How the machine isolates the item: `container`, or `native` on a Mac (PRO-011). |
| Attempt | One try of an item on one machine. It has a number, from 1. |
| Lease | The time until which the hub lets one machine hold an item. |
| Holder | The device that holds the lease of the current attempt. |
| Job | What runs inside the isolation. Its code is not trusted (PRO-029). |

**Container types (version 0.4).** *Terms.* "Work type": "What an item is. The list is fixed: `build`, `runner`
(JOB-011), and the container types." "Kind" gains `host`: "the applications program of the machine
does the steps with the engine of the machine. No job code runs. Only the container types have
this kind." In the text of the container types, "the administrator" is the user with the identifier 0. "An administrator account" is an account that can become that user: on a Mac, a member of the group `admin`.

## 2. Transport

For the agent thread work type, apply the [Section 6.5 amendments](#65-agent-threads-th30).

- The transport, the times and the form of a body are those of K8 Section 1: HTTPS to the origin of the hub, or the local port of the link; UTF-8 JSON; camelCase; RFC 3339 UTC. The daemon sends no cookie, follows no redirect, ignores proxy variables and listens on no port (MET-020, USE-005).
- The credential of each route is the daemon token of K8 Section 2, `Authorization: Bearer`. The token proves the device. There is no second token for work.
- Each request also carries the signature of the key of the device (Section 15.5, version 0.7). The hub checks the token first, then the signature.
- The daemon asks. The hub never opens a connection to a machine. A machine gets work only as the answer to its own request.
- A machine whose daemon reaches the hub through the local port of the link (K8 Section 1) takes no item: it sends no claim with the switch on. K8 says that a program of a local user that listens on that port when the link does not would receive the daemon token, and a job is such a program. This rule goes when K8 has its correction, a Unix socket between the daemon and the link. R-172 (operator, 2026-11-18) rules that correction; task W0 builds it (SF-004).
- The hub ignores a member that it does not know. The daemon does not: Section 5 says what a daemon does with an item that it does not fully know.
- A breaking change adds `/work/v2/`. The hub keeps `v1` while one enrolled machine last used it (as ROL-042).

| Route | Body limit | Success |
| --- | --- | --- |
| `POST /work/v1/claim` | 8 KiB; 72 KiB for a claim with the member `adopted` (version 0.9, Section 7); 24 KiB for a claim with the member `applicationChannels` (application channel, R-NEW-channeltext), and 88 KiB with both members | 204, empty; or 200, `Item` |
| `POST /work/v1/report` | 96 KiB | 200, `Reported` |
| `POST /work/v1/secret` | 4 KiB | 200, `Secret` |
| `POST /work/v1/terminals` (version 0.10) | 8 KiB | 200, `TerminalOpenings`; or 204, empty |
| `GET /work/v1/terminals/<terminal>` (version 0.10) | — | 101, the WebSocket of the daemon leg |

The limits on requests in progress of K8 Section 6 apply to these routes: each address, each device, the database. A device has at most one claim in progress.

A hub that does not have this contract answers 404 to each route. The daemon then asks again one time in each hour. A daemon that does not have this contract never asks; the hub shows that machine as "Needs an update" for work (USE-008).

**Container terminal (version 0.10).** The two routes `/work/v1/terminals` are those of Section 6.4.14. They are not the routes of an item: a device holds the long request in a slot of its own, beside its claim.

**Container types (version 0.4).** The limit of a request to `POST /work/v1/secret` stays 4 KiB. Its answer is at most
1 MiB, and stays `Cache-Control: no-store`.

## 3. What the machine decides, and what the hub decides

For the agent thread work type, apply the [Section 6.5 amendments](#65-agent-threads-th30).

| Subject | Who decides | Rule |
| --- | --- | --- |
| If the machine takes work | The machine | The switch at the machine (USE-004). The hub cannot set it on. A machine whose switch is off sends `"switch": "off"`. If the hub answers such a claim with an `Item`, the daemon drops the answer and starts nothing; the same when the device policy does not permit work. The machine keeps the switch where no job and no other user can write it, and an update of the daemon does not change it (SF-007). (for a container type: the paragraph at the end of this section) |
| If a Mac takes a `native` item | The machine | The setting of PRO-024, made at the Mac. The hub cannot set it on. The rules of the switch apply to it (SF-007). |
| Which repositories the machine works for | The owner of the machine | The machine holds a list of the owners and the repositories of GitHub that it builds. The owner of the machine sets it at the machine; the hub cannot write it, and the rules of the switch apply to it (SF-007). The daemon refuses an item of a repository that is not in the list (`repository_not_permitted`). A machine with no list refuses each item that names a repository. The work route stays on by default (R-160); the list is the control of R-185 (SF-003). |
| Which machines get a secret of a project | The operator | An item that names a secret goes only to a device that the operator named for that project. The placement and the secret route each check it (SF-006). |
| The work types | The daemon program | The fixed list of Section 6. The hub cannot add a type. |
| The steps of an item | The daemon program, or the workflow file | The hub names no program, no command, no argument, no path, no address, no image and no environment variable. |
| The isolation | The machine | The design of task W2. An item cannot ask for less isolation. |
| The limits of an item | Both | The machine uses the lower of the limit that the hub gives and its own limit. |
| Which machine gets an item | The hub | The placement function (PRO-051). |
| When work runs on a machine | The machine | The device policy (USE-009): mains power, quiet hours, an active operator. |

What the fixed list does and does not give (SF-003). The hub names no command. But the hub names the repository and the commit of a `build`, and for a `runner` it gives a JIT configuration that the machine cannot read into its parts with certainty. The code of that repository, or the steps of a workflow, then run on the machine. Thus a person who controls the hub can run code of their choice on each machine that takes work, inside the isolation of task W2 and not outside it. The isolation is the limit, not the list. The operator accepted this cost with OD-W10 and R-160 ([jobs.md](../docs/proposals/jobs.md), "Decision"); the list of the row above is the one control that the owner of a machine has against it, and R-185 (operator, 2026-11-18: "A: allow-list at machine") makes it a condition: no list, no work for a repository.

**Container types (version 0.4).** *The row of the switch.* Added: "This row is for `build` and `runner`. For a
container type the setting is 'Manage applications' and the member of the claim is `applications`."

*The row "Which repositories the machine works for".* Added: "The list does not apply
to a container type, which names no repository. For a container type the controls of the machine
are the settings, the adoption and the rules of a file."

*The row "The steps of an item".* "The daemon program, or the workflow file, or, for
`application_apply`, the Compose file of the application. For `build` and `runner` the hub names
no program, no command, no argument, no path, no address, no image and no environment variable.
For `application_apply` the hub names, through the Compose file, the image, the command, the
health check and the environment of each container."

*A new row.* "If the machine takes container work | The administrator of the machine
| The settings at the machine. The hub cannot set one."

*The paragraph "What the fixed list does and does not give".* Added: "For the
container types there is no isolation. On a machine whose setting 'Manage applications' is on, a
person who controls the hub can: start, stop and restart the containers that the types reach, and
read their logs; start the containers of a Compose file of their choice that passes the rules of a
file, with a command of their choice in each, and with the volumes of that application, so that
they can read and empty its data, and fill the disk with them; make the engine get an image from
each address that such a file names, also an address of the local network; bring an application
back to its earlier version; remove an application with its kept files; remove stopped containers
and images that Section 6.4.10 names; make an adopted project start its files as they are at that
moment, and get its images again. An adopted project has no rule of a file: it runs the file of
the owner (R-232, R-235). The containers of an application can reach each address that the machine
can reach, on the local network and on the network of Anima (R-229). Each setting of the machine
that is on adds what its row says. Each program of the user of the daemon can ask for the same
with no hub (R-236)."

*Container terminal (version 0.10).* Added to the same paragraph: "With 'Container terminal' on, a person who
controls the hub can open a shell, as the user of the container, in each container that the setting permits, and read
the secrets of its application." Its last sentence becomes: "Each program of the user of the daemon can ask for the
same with no hub (R-236), apart from a container terminal, which needs the signature of the hub (Section 15.9). Such a
program can still take an opening that the hub signed for a person, in the 30 seconds of the opening and the 120
seconds of tolerance of Section 15.9 (up to 150 seconds when the clocks agree, more when the clock of the machine is
late; SF-491), because it can use the daemon
token and the key of the device (Section 15.1); it then has that shell, and the log of the machine names the
operator." (SF-482)

## 4. Claim

For the agent thread work type, apply the [Section 6.5 amendments](#65-agent-threads-th30).

The daemon asks for work each 10 seconds while its switch is on and it has a free slot (for a container type: the paragraph at the end of this section). A machine has one slot (BLD-029); a later version of the daemon can have more. While its switch is off, it sends one claim at its start and then one in each hour, so that the hub knows the state.

`Claim`:

```json
{
  "device": "0192f5c4-…",
  "switch": "on",
  "types": ["build", "runner"],
  "kinds": ["container"],
  "os": "linux",
  "architecture": "x86_64",
  "free": { "slots": 1, "memoryBytes": 17179869184, "diskBytes": 85899345920 },
  "holds": [ { "id": "0192f6aa-…", "attempt": 1 } ],
  "unclean": false
}
```

- `device` must be the device of the token (`WRONG_DEVICE`).
- `types` and `kinds` are what this daemon can do now. `native` is in `kinds` only on a Mac that is set on for native jobs and has its build user (PRO-022, PRO-024).
- `holds` names each item that the machine runs now. When the hub has a lease of this device for an item that `holds` does not name, the answer to the claim was lost: the hub ends that attempt and does not add to the attempts of the item (SF-011).
- `unclean` is true when the last clean-up of this machine did not delete each thing (Section 9). The hub gives no item to such a machine, and shows it (for a container type: the paragraph at the end of this section).
- The hub answers 204 when it has no item for this machine. It always answers 204 to a claim whose `switch` is `off` (for a container type: the paragraph at the end of this section).
- A claim is atomic: two machines never get one attempt (BLD-004). The claim that gets an item starts its lease.
- The first claim of a device with the switch on makes one event in the hub (USE-008).

`Item`:

```json
{
  "id": "0192f6aa-…",
  "type": "runner",
  "kind": "container",
  "attempt": 1,
  "lease": { "until": "2026-11-18T10:01:30Z" },
  "limits": { "seconds": 21600, "idleSeconds": 3600, "memoryBytes": 8589934592, "diskBytes": 42949672960, "orphanSeconds": 600 },
  "project": "0192f000-…",
  "repository": { "forge": "github", "owner": "example", "name": "app" },
  "secrets": ["jit_config"],
  "parameters": { }
}
```

- `id` is a UUID that the hub makes. `attempt` starts at 1.
- `repository` names a repository of a project of this hub (PRO-008, PRO-028). `forge` is from a fixed list in the daemon; today the list is `github`. The daemon makes each address from the forge and the two names with a fixed pattern. `owner` and `name` have the characters that the forge permits and no other; a value that breaks the rule makes the daemon refuse the item.
- `secrets` names the secrets that the item needs, by purpose (Section 8). It never holds a value.
- `parameters` is the object of the work type (Section 6).
- An `Item` never holds a command, an argument, a path, an address, an image name or an environment variable.

**Container types (version 0.4).** *Claim.* - `Claim` gains the member `applications`: `on` or `off`. A claim with no such member is read as
  `off`.
- The hub gives a `build` or a `runner` item only when `switch` is `on`. It gives a container item
  only when `applications` is `on`. When the two are `off`, apply the mixed-claim rules of Section 6.5.
- The event of the first claim (USE-008) stays with `switch`.
- The daemon asks each 10 seconds while `switch` is `on` or `applications` is `on`. It also asks
  when it has no free slot and `applications` is `on`; the hub gives no job to a claim whose
  `free.slots` is 0.
- A machine that is `unclean` still claims while `applications` is `on`.
- The hub gives container items to a claim whose `os` is `linux` or `macos` (H62). It keeps no container type of a
  claim from a different system.
- A daemon can send the claim for container work, the model claim and the runner claim from separate tasks (R-937).
  Each speaks only for its own work:
  - A claim whose `types` are only model types or only `runner` has `applications` `off` and says nothing of
    container work. It does not end a container item that its `holds` does not name, does not delete the adopted list, and
    leaves the container types that the machine offered in the last 2 minutes. The lease of the item ends lost work.
  - A claim whose `kinds` has nothing but `host`, or is empty, says nothing of jobs. It does not end a job that its `holds`
    does not name. While its `switch` is `on`, it also leaves the job types, `free` and `buildRecipes` of the machine.
  - Each other claim whose `applications` is `off` withdraws the container work of the machine at once.
- `types` names the container types when `applications` is `on`; `kinds` then has `host`.
- `free.slots` counts jobs only. For container items the hub counts its own leases: it gives one
  machine at most one item that changes Docker and at most two `container_follow` items at a time.

**Public ports (version 0.8, R-828).** *Claim.*

- `Claim` gains the member `publicPorts`, a list of `{ "application", "port" }`; the example of the
  claim shows it. A claim with no such member changes no consent (R-827); the consent of a route is lost 10 minutes after the last claim that carried the member and named it. While the pair is recorded, the daemon sends the member at each poll, so a withdrawal reaches the hub at the next poll. The daemon sends what the
  applications program answered on its socket in the same answer that makes `applications` `on`;
  with `applications` `off` the list is empty. The daemon sends the member in each claim, also the
  claim of each hour with `switch` and `applications` off, and the hub reads it also when it answers
  204.
- At each claim the hub sets `machine_consent` of each public route of the device of the token to
  true when its application and port are in the list, and to false when they are not; it never
  changes a route of a different device. When the consent of a route becomes false, the route waits
  for `MACHINE_CONSENT` again, serves no new connection, and the proxy closes its open connections
  and streams. The hub writes an audit entry each time the consent of a route changes, with the
  route, the device and the new value (the action `route.machine_consent`; it is added to the list
  of audit actions where that list is kept).
- A device that has not claimed for 10 minutes loses the consent of each of its routes, with an
  audit entry for each; the next claim sets it again (fail closed).
- The list is never a reason to add a route, to change the target of a route or to make a private
  route public. A consent with no route does nothing.
  One claim gets at most one item. The hub gives, in this order: `container_action` with `stop`;
  each other container item, the oldest first; a job. The state `finishing` of a container item is
  its wait for health; the hub counts an item that changes Docker only in the states `claimed`,
  `preparing` and `running`. While an item of an application or of a project is not final, the hub
  gives no other item of that application or project, apart from `container_action` with `stop`.
  `container_action` with `stop` is not counted and does not wait for the place of the item that
  changes Docker. In one class of the order, an item of a login is before an item of an API key.
  The hub makes at most 6 container items in a minute, and holds at most 12 that are not final,
  for one API key and one machine. The hub makes no second item that is equal to one that waits.
- `unclean` is of jobs: the hub gives a container item to a machine that is `unclean`.
- An item of a container type has no member `repository`, `project` is null, and `secrets` names
  only the two purposes of Section 8. The machine refuses one that breaks this
  (`member_unknown`).

**The adopted list (version 0.9).** A claim whose `applications` is `on` can have the member
`adopted`. Section 7, "The adopted list", gives its form and its rules.

**Graphics processors (version 0.12, R-916).** *Claim.*

- `Claim` gains the member `graphicsProcessors`: `on` or `off`, the setting "Graphics processors" of
  Section 6.4.2, as the applications program answers on its socket in the same poll whose answer makes
  `applications` `on`. The program answers only a request with the recorded pair while "Manage
  applications" is on and its settings file is the one that it read at its start. The daemon sends
  the member only in a claim whose `applications` is `on`. When the program gives no such answer, as
  an older program does, the claim has no member, and the hub reads the setting as `off`.
- A claim whose `applications` is `off` changes nothing, as a claim with no `publicPorts` changes no
  consent (R-827): the model claim and the runner claim of the same daemon do not change what the
  hub reads. The hub reads the member of the newest claim of the device whose `applications` is
  `on`, for 30 seconds, the age after which the hub no longer counts a claim as an advertisement of
  `application_apply`. Only a claim that the hub committed counts. A device with no such claim of
  the last 30 seconds is read as `off`, as is a device that has sent none since the hub started.
- The hub uses the member only to choose which form of a recipe of the catalogue it queues: the GPU
  form of the backend that `capabilities.hardware` (K8) names usable, `cuda` before `rocm`, when the
  member is `on` and the recipe has that form, and `compose.yaml` in each other case. An install of
  an approved hosting request (K1 `approveHostingRequest`) queues the `compose.yaml` that the person
  reviewed, whatever the member says. The member never gives the machine a right: the machine still
  refuses a file that uses `gpus` or `devices` while its own setting is off (`not_at_machine`,
  Section 6.4.4). Fail closed: `off` gives `compose.yaml`, which is always permitted.

**Application channels.** *Claim.*

- `Claim` gains the member `applicationChannels`, an object `{ "machine", "complete", "channels" }`, as the applications program
  answers on its socket in the same poll whose answer makes `applications` `on`.
- `machine` is null, or the one reason why no application of this machine can have a channel. Each route of the machine then
  has this reason, and `channels` is empty.
- `channels` has one object `{ "application", "port", "state", "reason" }` for each application that the hub of the recorded pair
  installed here, in the order of the identifier, at most 64. `state` is `ready` or `waiting`. `reason` is null for `ready`, and
  else one code of Section 6.4.16. `port` is null when no one port is chosen, and then `state` is `waiting`.
- `complete` is `false` when the machine has more than 64 such applications. The others then have no channel.
- The body limit of a claim with this member is 24 KiB, or 88 KiB when it also has `adopted`. When the hub refuses such a
  claim as too large, the daemon leaves the member out for one hour.
- The hub reads the member as absent when it has more than 64 entries, an application two times, a port out of range, an
  unknown `state`, an entry together with a `machine` reason, or a `reason` that is null for `waiting` or not null for `ready`.
- The member shows a state. It is not a proof: the link checks the proof of Section 6.4.16 for each stream, whatever
  the claim says.
- The hub reads the member of the newest committed claim of the device whose `applications` is `on`. It keeps the state in memory
  for 2 minutes after that claim, and not in the database. A claim whose `applications` is `off` changes nothing. After
  a start of the hub, each route waits until the next claim.
- The hub writes an audit entry when the switch of a device changes (`machine` becomes `off` or stops to be `off`), and when a route first
  reaches an application after that (SF-453).

**Storage places (the storage places amendment, accepted by R-926 (H327 a)).** *Claim.*

- `Claim` gains the member `storagePlaces`: a list of at most 17 objects, one for each storage place
  and one for the media place of Section 6.4.2:

  ```json
  "storagePlaces": [
    { "name": "hdd", "state": "ok", "freeBytes": 1990000000000, "totalBytes": 4000000000000, "network": false },
    { "name": "media", "state": "ok", "freeBytes": 1990000000000, "totalBytes": 4000000000000, "network": false,
      "owner": { "user": 1000, "group": 1000 } },
    { "name": "usb", "state": "missing" }
  ]
  ```

- Each object has `name`, and `state` `ok` or `missing`. An object with `ok` also has `freeBytes`,
  `totalBytes` and `network`. An object with `missing` has no other member.
- `freeBytes` is the space that the file system gives to a user that is not the identifier 0
  (`f_bavail` of `statvfs`). `totalBytes` is the size of the file system. Each is a whole number from
  0 to 2^53. `network` is true for a file system of the type `nfs`, `nfs4`, `cifs` or `smb3`, the
  network types that the media place can have (Section 6.4.2).
- The media place has the name `media` and, with `ok`, the member `owner`:
  `{ "user": <whole number>, "group": <whole number> }`, the media owner of Section 6.4.2. No other
  object has `owner`.
- The daemon sends what the applications program answered on its socket in the same poll whose answer
  makes `applications` `on`, as for `graphicsProcessors`. The program answers only a request with the
  recorded pair while "Manage applications" is on. The daemon sends the member only in a claim whose
  `applications` is `on`. An older program refuses the message, and the daemon then sends no member.
- The hub reads the member of the newest committed claim of the device whose `applications` is `on`,
  for 30 seconds, as for `graphicsProcessors`. A device with no such claim has no storage place for
  the hub. A claim whose `applications` is `off` changes nothing.
- The hub checks the member: at most 16 objects that are not `media` and at most one `media`; each
  `name` of a storage place has the form of Section 6.4.2; no name is there two times; the members and
  the numbers have the forms above, and `owner.user` and `owner.group` are from 1 to 2^31 − 1. When the
  member breaks a rule, the hub reads the claim as a claim with no member `storagePlaces`.
- The member holds no path, no device name and no mount point. It never gives the machine a right:
  the machine checks each place again for each item (Section 6.4.6).

## 5. What the daemon does with an item

For the agent thread work type, apply the [Section 6.5 amendments](#65-agent-threads-th30).

Before it starts an item, the daemon checks it. It refuses the item when one of these is true. A refusal is a report with the state `refused` and a fixed cause (Section 7). It is not an attempt (for a container type: the paragraph at the end of this section): the hub gives the item to a different machine and adds nothing to its attempts.

| Cause | When |
| --- | --- |
| `type_unknown` | `type` is not in the list of this daemon (USE-006) |
| `kind_not_permitted` | `kind` is not permitted at this machine (PRO-024) |
| `member_unknown` | The item, its `parameters` or its `limits` has a member that this daemon does not know, or a value that breaks a rule of this contract |
| `secret_unknown` | `secrets` names a purpose that this daemon does not know for this type |
| `switch_off` | The switch went off after the claim |
| `policy` | The device policy does not permit work now (USE-009) |
| `no_isolation` | The machine cannot make the isolation now: no container runtime, no build user |
| `unclean` | The machine is not clean (Section 9) |
| `repository_not_permitted` | The repository of the item is not in the list of the machine, or the machine has no list (Section 3; R-185) |
| `runner_too_old` | `runnerVersion` is lower than the lowest version that this daemon accepts (Section 6.2) |
| `session_unknown` | An `agent_thread` item that continues a session names a session that the program does not list, or whose folder is not `folder` (Section 6.5 A; R-770) |

A daemon refuses a member that it does not know because a newer hub can send a member that makes an item more narrow. A daemon that ignored it would run the item with less limit than the hub asked.

**Container types (version 0.4).** *New causes of refusal.* | Cause | When |
| --- | --- |
| `applications_off` | The item is of a container type and "Manage applications" is off |
| `file_not_permitted` | The Compose file or the environment file breaks a rule of Section 6.4.4. The report names the rule by a fixed code and, for a rule of a service, the position of the service in the file as a number; never text of a file |
| `not_adopted` | The item names a container or a project that Section 6.4.3 does not let it reach |
| `not_at_machine` | The item needs a setting that is off at the machine |

The daemon reports a refusal that it finds before the state `preparing` with the state `refused`,
as for a job. A cause that the machine finds after `preparing`, when it has the two files
(`file_not_permitted`, `program_mismatch`, `limit_disk`), is reported with the state `failed` and
that cause; the diagram of Section 7 does not change. The hub does not put a container item back
in the queue: the item is final, with the state `failed` and the cause as its reason. An
application has one machine, and a container identifier has meaning on one machine. `container_action` with `stop` is never refused for `policy`. No container item is refused for `unclean`.

More causes of a refusal of a container item, each a fixed code: `busy` (the machine runs an item that changes Docker); `nothing_kept` (`application_back` with no kept version, or a second one); `no_digest` (`pull` false for a service with no digest of an earlier apply); `name_taken` (a project of that name exists with a different folder); `protected` (the item names something of the list "Protected"); `start_not_permitted` (a `start` that Section 6.4.6 does not permit); `no_container` (an identifier that the engine does not have); `copy_not_possible` (version 0.6: the engine gives no size for a volume of the copy of Section 6.4.6). The cause `busy` is final as each refusal of a container item is: when the count of the hub and the state of the machine differ for a moment, the item fails, and neither the hub nor the machine tries it again by itself. The person or the caller asks again, which makes a new item.

(Storage places, the storage places amendment, accepted by R-926 (H327 a).) Three more causes of a
refusal of a container item, each a fixed code:

- `place_missing`: a storage place or the media place that the item or the records of the application
  name is not set, fails a rule of Section 6.4.2, or has a recorded folder that is gone or changed.
- `place_changed`: the item gives a recorded volume a different place, or gives a first place to a
  volume outside `catalogue_override_apply` (Section 6.4.6).
- `limit_count`: the count of the bytes of the volumes in storage places of the item took more than
  300 seconds in all (Section 6.4.6).

A cause of these three, or `name_taken`, that the program finds after `preparing` is reported with
the state `failed`, as `limit_disk` is.

On AnimaOS, `migration_held` means a start or apply for an imported Podman application requires local cutover authorization and a fresh match to the stopped source containers. The machine can also use this cause if the source check fails after the application or container action was prepared. The operator resolves the local hold before requesting a new item.

## 6. Work types

The list is fixed in the daemon program. There is no type that runs a command which the hub names (USE-006, JOB-015) (for a container type: the paragraph at the end of this section).

### 6.1 `build`

A `build` runs a recipe of Anima on one commit of a repository of a project (PRO-031, PRO-032).

```json
{ "recipe": "desktop_release", "commit": "0123456789abcdef0123456789abcdef01234567", "target": "linux-x86_64", "version": "0.3.0", "trigger": "operator", "origin": "default_branch" }
```

- `recipe` is from a fixed list in the daemon. The steps of a recipe are code of the daemon program. Validation recognizes `desktop_release` and `source_image_v1` (see the source-image amendment below); runtime capability advertisement remains separate.
- `commit` is 40 hexadecimal characters. The job makes a new checkout of that commit (PRO-023, PRO-035). A recipe that publishes checks that the commit is an ancestor of the default branch (BLD-041).
- `target` and `version` have the rules of the release (BLD-002, BLD-003). `trigger` is `operator` or `push`.
- `origin` is `default_branch` or `other`. The hub writes `default_branch` only when it has verified that `commit` is an ancestor of the default branch of the repository. A pull request from a fork, a scratch ref (JOB-020) and each commit that the hub did not verify are `other` (SF-009).
- Secrets that a `build` can name: `repository_token`, `project_secret`. An item whose `origin` is `other` names no `project_secret`, unless the operator set the exception of PRO-030 for the project. The daemon refuses an item that breaks this rule (`member_unknown`). A `build` of a private repository gets the `repository_token` with each `origin`: the token reads that one repository only.
- The files that a build gives back to the hub are not in this contract (task A3).

#### The recipe `desktop_release` (A2 amendment)

R-809 adds these rules. A person puts the item in the queue with `queueProjectBuild` of K1; no other function of the hub makes one.

- `target` is `linux-x86_64` (kind `container`, Linux, x86_64) or `darwin-universal` (kind `native`, macOS, aarch64) (BLD-003, PRO-022). The hub refuses each other target. `version` is a semantic version; the hub checks only its form, and the item reserves no version (BLD-002 applies when A3 or A4 publishes). `trigger` is `operator`. `origin` is `default_branch`: the hub puts the item in the queue only when GitHub says that the commit is an ancestor of the default branch of the repository (BLD-041); else it refuses the request.
- The repository is public. The item names no secret: no `repository_token` and no `project_secret`.
- The steps are code of the daemon program and follow the release builder (PRO-032, BLD-040 to BLD-044): a new clone in the job folder with the whole history of the default branch of the remote and no submodule or LFS; `git merge-base --is-ancestor` of the commit and that branch before the checkout; a check of the tools of the recipe; `bun run gates` (BLD-042); `bun install --frozen-lockfile`, the `anima` program with `ANIMA_VERSION`, and the Tauri build and bundle of the target with the version of the item (BLD-043); then the file `SHA256SUMS` of the bundle. A failed ancestry check, a missing tool and a failed step end the item `failed` with the cause `step_failed` and the reason in the log. No secret is in the environment of a step (BLD-044). The daemon gives the commit, the target and the version to the steps only as variables of the environment, never in the text of a step.
- The item gives back no file. It ends with its log, and the log ends with the lines of `SHA256SUMS`. The files go with the job folder (Section 9). A `desktop_release` item is not a release: it publishes nothing, so each hub runs it (PRO-037 and OD-W20 do not apply).
- On Linux the steps run in the container of the job, in a second image that the daemon program names by digest, for `desktop_release` only, with the flags of each container job: no device, capability or privilege is added. The image is made from a file of the Anima repository that names its base image by digest and checks each tool that it downloads by version and SHA-256; a workflow of that repository builds and pushes it to the public registry of GitHub, for a push to `main` or `dev` only. The daemon pulls only `name@sha256:`; the log of the job records the digest. The AppImage tools run with extract-and-run, and the PostgreSQL of the gates listens on the loopback of the container only (PRO-064, PRO-065, PRO-067).
- On a Mac the steps run as the build user of the native job. The tools of the recipe are in folders that the build user cannot write, the daemon sets `PATH`, and the check of the tools fails when the build user can write a part of the path of a tool (PRO-035, PRO-068). The bundle is not signed (PRO-069, A3).
- A daemon puts `desktop_release` in `buildRecipes` only when it has these steps and its jobs switch is on. A claim with no `buildRecipes` can do no recipe (the change of the source-build placement amendment below).
- The limits that the hub writes: 7,200 seconds, 8 GiB of memory, 40 GiB of disk, 90 seconds for an orphan, and 300 idle seconds (which has no meaning for a build). The hub refuses (`CONFLICT`) a second `desktop_release` of the same project, commit and target while one is queued or runs, and a fifth queued or running `desktop_release` of one project.

### 6.2 `runner`

A `runner` runs the runner program of GitHub Actions for one job of a workflow (PRO-027, PRO-039). GitHub selects the job and holds its log and its secrets (PRO-047). The workflow file of the repository names the steps. Thus the hub cannot name a command in a `runner` item, and the machine must treat each `runner` item as code that it does not trust (JOB-011, PRO-029).

```json
{ "runnerVersion": "2.330.0", "runnerSha256": "9f0c…64 hexadecimal characters", "labels": ["self-hosted", "anima", "linux", "x64"] }
```

- `runnerVersion` and `runnerSha256` name the runner program for the operating system and the architecture of this machine (PRO-043). The file comes from the releases of `actions/runner`, at an address that the daemon makes from a fixed pattern and the version. The request is made inside the isolation, with the network of the job; the part of the daemon that speaks to the hub makes no request to GitHub (MET-020, W1-P1). The machine refuses a file whose SHA-256 is different. Each item starts from a clean copy of the program. The daemon holds the lowest version that it accepts and refuses an older one (`runner_too_old`), so that the hub cannot name an old program with a known fault (SF-014).
- If task B1 shows that a JIT configuration can be read into its parts, the daemon reads it before the start and refuses the item when its addresses are not addresses of GitHub from a fixed list, or when it is for a different repository than `repository` (SF-003).
- `labels` are the labels that the hub registered (PRO-041). They are for the log of the machine only: the JIT configuration holds the registration.
- The one secret of a `runner` item is `jit_config` (PRO-040). The hub gives a `runner` item no project secret and no signing key (PRO-030).
- The runner does one job at most. Then the machine deletes the runner, its work folder and its configuration (PRO-039). The machine never starts the same JIT configuration a second time.
- The hub makes the JIT configuration at GitHub when the holder asks for the secret, not before (Section 8). Thus no JIT configuration waits in the database.
- When the attempt of a `runner` item ends, in each final state and when its lease ends, and its `jit_config` was given, the hub removes that registration at GitHub. It does not trust the report that the runner is deleted (SF-008).
- A `runner` item that waits for a job holds its lease by its reports. `limits.idleSeconds` is the longest time that it waits; then the machine stops it and reports `done` with the result `idle`.

### 6.3 Data that is held about the operator (PRO-006)

A job reads the local copy that Anima holds. It does not call the service.

- No purpose in the list of Section 8 is a credential of a service that holds data about the operator (a read-only source of Remember). The hub must never give such a credential to a machine for a job.
- A later work type that needs such data gets it as a named local copy. The item will then name the copy, and the machine will give it to the job to read only. This version has no such member: `build` and `runner` read no data that is held about the operator.
- A job gets no token of Anima: no daemon token, no hub token, no API key. A job has no way to ask the hub for data.

**Container types (version 0.4).** *The first lines.* "The list is fixed in the daemon program and, for the container
types, in the applications program. There is no type that takes a command line from the hub. For
`application_apply` the hub names the command of a container in the Compose file."

### 6.4 Container work types (version 0.4)

The container types change the Docker of a machine. Each has the kind `host`. They are for hosted applications ([hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md), stage 2). Three reads by separate reviewers are in [security-findings.md](../docs/security-findings.md), entries SF-015 to SF-069; the rulings R-226 to R-238 and R-246 decide the points that needed the operator.

#### 6.4.1 The applications program

Container work needs the right to use Docker. A machine has one program of Anima that talks to
Docker: the applications program, `anima-applications`. The daemon, `anima-daemon`, talks to the
hub and gives each container item to the applications program. The applications program makes no
connection to a network and never talks to the hub.

(application channel, R-NEW-channeltext) One process of it has an exception: the forwarder of Section 6.4.16 connects to one
loopback port in the network namespace of the container of one application. It is a separate process with no right of the
administrator.

**Two kinds of engine (R-226, R-246).**

| Kind of engine | How the program knows | The applications program runs as | What the Docker right is there |
| --- | --- | --- | --- |
| A system engine | The real socket of the engine, after each link is resolved, belongs to the identifier 0 | The administrator of the machine. The daemon has no right to use Docker and is in no group that has it (R-226) | The right of the administrator of the machine |
| An engine of a user (Docker Desktop on a Mac, a rootless Docker) | The real socket of the engine, after each link is resolved, belongs to a different identifier | That user, as a second unit beside the daemon. It never runs as the administrator there (R-246) | The right of that user over the engine and over what the engine can reach. Each program of that user holds it with no Anima |

- On a machine with an engine of a user, the daemon can reach Docker, because it runs as that
  user. The rules of this text there protect against the hub, an API key and an AI agent, whose
  requests reach Docker only through the applications program. They do not protect against a
  different program of that user, to which Anima gives nothing that it did not have (R-246). A
  fault of the daemon that the hub can reach is not limited there by the settings.
- The administrator records the kind of the engine when he sets "Manage applications" on, with the
  path of its socket and the paths of the `docker` program and of the Compose program. The socket
  is a Unix socket of the machine; an address of a different machine is refused.
- At each start the applications program resolves each link of the socket path and of the two
  program paths. It refuses to start when the owner of the real socket is not the user that it
  runs as, or when the kind is different from the recorded one. It also refuses to start when a
  link, a real program file or a folder above one of them can be written by a user who is neither
  the identifier 0, nor an administrator account, nor the user that it runs as (SF-035). For the
  socket this rule is for each link and each folder above it, not for the right to connect.
  "Can be written" is decided from the owner, the mode bits and the access list of each one; a
  group write bit counts unless each member of the group is permitted.
- On a system engine it refuses to start when the accepted user of the daemon can connect to the
  socket of the engine.
- It refuses to start when the engine is older than the lowest version that it knows: a port on
  `127.0.0.1` must be closed to a different host of the local network.
- It gives each command the real paths that it resolved at the start. It reads the owner of the
  real socket again before each item; a different owner ends the program.
- The rules of the environment and of the configuration folder are the same for the Compose
  program. The configuration folder can be written only by the user that the program runs as; its
  `config.json` has the member `auths` only, else the program refuses to start. The working folder
  of Compose is `files/` of the application, which holds no file named `.env`.
- It runs one item that changes Docker at a time, apart from `container_action` with `stop`, and
  refuses a second one (`busy`) until the first command has ended. It ends a command when
  `limits.seconds` have passed since it took the item, and reports `failed` with `limit_seconds`.
- It gives the socket path to each command as an argument. It starts the Compose program directly
  at its recorded path, not through `docker`, and refuses to start when the Compose program is
  older than the lowest version that it knows.
- On each kind of engine the administrator installs the program file and the unit of the
  applications program, and the user cannot write them. An update through the hub (K8 Section 8)
  replaces `anima-daemon` only: it does not replace the applications program and changes no
  setting.
- It starts `docker` with a list of arguments, never through a shell. It gives `docker` an
  environment that holds only what the program sets, and a configuration folder of its own that
  holds no login of a registry (SF-041, SF-042). Each path that `docker` needs is an argument.

**The socket between the two programs.**

- The applications program makes a Unix socket in a folder that only the user that it runs as can
  write. It accepts a connection only from one user: the user that the administrator named when he
  set "Manage applications" on. A computer can have a daemon for each of two accounts (R-206,
  R-208); only the named one is accepted. It reads the user of the peer from the operating system.
  On an engine of a user the accepted user is the owner of the socket of the engine; the
  applications program refuses to start when the two are different, so that Anima gives no account
  the engine of a different account.
- The daemon checks that the socket belongs to the user that the applications program runs as,
  before it sends a file.
- No request on the socket changes a setting of Section 6.4.2.
- The applications program does not trust the daemon. It checks each member of each request by the
  rules of this text.
- Each program that runs as the user of the daemon can send a request on the socket with no hub.
  It gets what the rules of the machine permit. The rules for actors (Section 6.4.12) are rules of
  the hub and do not limit such a request. The operator accepts this (R-236). With step 3 of
  Section 15.11, the applications program checks the signature of the key of the hub on each
  request that runs an item, and the signature of the key of the operator where Section 15.9 asks
  for it. The requests that stay with no signature are in Section 15.9.

#### 6.4.2 The settings at the machine

Only the administrator of the machine can set them, on each kind of engine. They are in one file
that the identifier 0 owns, with no write right for a group or for others; the applications program reads it. (application channel, R-NEW-channeltext) One setting, "The hub may open applications" with its ports, is in a second file with the same owner and mode (below). The program that writes the file runs as the administrator; it starts no program of Docker and opens no socket of an engine. For an adoption, the applications program, as the user that it runs as, makes the form and the comparison and shows the result; the administrator then writes the record. The hub cannot set one,
the daemon cannot, and a request on the socket cannot (SF-007, SF-018).

On a fresh AnimaOS node, `sudo anima-enable-hosting --enable` creates the
initial settings for system Docker with the defaults below and asks systemd
to start the applications service. The settings writer accepts local root
authority and requires the settings file and pairing record to be absent.
[Installed Hosting setup](../os/README.md)

| Setting | After the install | Meaning |
| --- | --- | --- |
| Manage applications | Off | The machine takes container work (R-210). With it go: the user of the daemon that is accepted, the socket of the engine, and the paths of the Docker programs |
| All containers | Off | The types also reach containers that Anima did not install and that are not of an adopted project (R-227) |
| Open to the network | Off | A file may publish a port on each address of the machine, not only on the machine itself (R-229) |
| Graphics processors (version 0.11) | Off; on when the setup finds a graphics processor that a container can use (an NVIDIA driver with the NVIDIA container toolkit, or `/dev/kfd` of AMD), and it says so (OD-HOST-125, R-920) | A file may give a service the graphics processors of the machine: `gpus` and `devices` of Section 6.4.4. The administrator sets it with `anima-hosting-settings --graphics-processors on` or `off`. A settings file with no member `graphicsProcessors` is read as Off (OD-HOST-125) |
| The hub may delete volumes | Off | A request of the hub can remove the volumes of an application (R-230) |
| Adopted projects | None | The Compose projects that Anima did not install and may manage (R-211), each with its recorded paths |
| Protected | None | Names of containers and of Compose projects that no item can change |
| Registries with a login | None | The registries for which a pull may use a login, which the owner puts in the configuration folder of the applications program. A person who controls the hub can then get and read each image that this login can read |
| Limits of a service | A quarter of the memory of the machine, 512 processes, the processors of the machine, 30 seconds to stop; 10 GiB of free disk before a pull | The limits that Section 6.4.4 calls "its own limit". The owner can set each |
| Label prefixes | None | The prefixes of the labels that a file from the hub may set (SF-043) |
| Public ports | None | The ports of applications that may be on the internet through a public route of the hub (OD-HOST-43, R-390). Each entry names one application and one port that its record publishes. An entry says "the internet may reach this port through the hub"; it is not needed for a private route | (version 0.8, R-828)
| The hub may open applications | Off. The setup asks one time | The hub may open, through the link, each application that it installed on this machine (Section 6.4.16). It is needed for a private route and for a public route. A public route also needs an entry in "Public ports" |
| Ports for the hub | None | For an application that publishes more than one TCP port: the one port that the hub may open |
| Container terminal (version 0.10) | Off | A person who signed in to the hub can open a shell in a container (HOST-024, Section 6.4.14). The value is Off, "All reached containers", or a list of names of containers and of Compose projects. A container is in the list when its name or its project is named. Only a container that Section 6.4.3 reaches can be in it |
| Terminal with more rights (version 0.10) | None | Names of containers in which a terminal may open although the check of Section 6.4.14 finds that the container has more rights than a file from the hub may give. The screen of the setting shows, for each name, why the check refuses it |
| Storage places (the storage places amendment, accepted by R-926 (H327 a)) | None | Folders of the machine, each with a name, in which a named volume of an application can be (Section 6.4.5). The administrator sets one with `anima-hosting-settings --storage-place <name> <folder>` and removes one with `--not-storage-place <name>` (with `--data-gone` for a disk that does not come back). The hub gets the names and the bytes only (Section 4) |
| Media place (the storage places amendment, accepted by R-926 (H327 a)) | None | One folder whose folder `data`, with the fixed layout of Section 6.4.5, applications share at `/data`. The administrator sets it with `anima-hosting-settings --media-place <folder> [--media-owner <user>:<group>]` and removes it with `--not-media-place`. No item deletes a folder or a file in it |

- There is one profile for a file from the hub, `contained` (Section 6.4.4). There is no profile
  `full` (R-228). A file that needs more is started by the owner at the machine and adopted.
- "The hub may delete volumes", off, stops the removal of a volume. It does not protect the data
  of an application: an install or an update from the hub can run a command with the volume of its
  own application and empty it. The protection of data is a copy (HOST-042). The screen that shows
  the setting says both (R-238).
- The screen that sets "Manage applications" on says which kind of engine the machine has and,
  for an engine of a user, the sentence of Section 6.4.1.
- To set "Manage applications" off does not stop a container. The applications program then shows
  each application that Anima installed and asks if it stops them (SF-030).
- (version 0.10) The screen that sets "Container terminal" on says: "A person who controls the hub can open a shell in
  these containers, as the user of each container. The shell shows the secrets of the application." On an engine of a
  user, it also shows the sentence of Section 6.4.1 (R-246). The setting cannot be set on for an engine whose
  processes the applications program cannot signal (an engine in a virtual machine: Docker Desktop on a Mac, in this
  version); the program that writes the settings says why. When the administrator sets the setting off, or takes a
  container out of its list, the applications program ends each terminal that the setting no longer permits within
  15 seconds (cause `terminal_off`).
- The settings are made for one hub. The daemon sends the hub identity and its device identifier
  with each request. An HTTPS enrollment uses the scheme, host in lower case and explicit
  port. AnimaOS's installed private-link enrollment uses `link:sha256:` followed by 64 lowercase
  hexadecimal characters for the authenticated hub's transport public key. The daemon obtains
  the fingerprint from the local link owner and checks it again before starting work. A missing
  or changed identity holds new dispatches. The record of the pair is deleted when the administrator sets "Manage
  applications" on again. The daemon sends `applications` `on` in a claim only when the
  applications program answered on the socket that the setting is on and that the pair is the
  recorded one. The applications program records the first pair in a file of its
  own. When a request has a different pair, it refuses each container item (`applications_off`)
  until the administrator sets "Manage applications" on again. This protects an owner who moves a
  machine to a different hub and forgets the settings. It does not limit a program of the user of
  the daemon, which can send the old pair (R-236). The key of the hub (Section 15.9) is the
  correction (SF-039).

**Public ports (version 0.8, R-828).**

- The member is `publicPorts`, a list of `{ "application": "<identifier>", "port": <1 to 65535> }`,
  empty after the install. `application` is the identifier that the hub gave the application at its
  install and that the hub and the applications program both record (K10 Section 6.4.6); an adopted
  project has no such identifier and cannot have a public port until the hub records it as an
  application. An application that is installed again gets a new identifier, so an old entry does
  not count for it.
- `port` is the port that the record of the application publishes on the machine, not the address
  of the target of a route.
- Refused, by the settings writer when it writes and by the applications program each time it reads
  the file (an entry so refused is not reported, and the program logs the reason): the ports 22,
  5900, 3389; the ports of Anima 4822, 8443, 41641 and 3478; the port of the daemon and each port of
  the link that the program finds in their configuration; and an application that holds the socket
  of the engine (Section 6.4.4), checked at each read, so an application that gains the socket
  later loses its entry from what is reported. Two entries with the same pair are one entry.
- The administrator sets and removes an entry with the settings writer (`anima-hosting-settings
  --public <application> <port>`, `--not-public <application> <port>`), which runs as the
  administrator, as for each setting of this table. The hub cannot set one, the daemon cannot, and
  a request on the socket cannot. After a removal the writer asks the daemon to claim at once.
- The applications program does not report an entry whose application is removed, or whose port the
  record of the application no longer publishes; the file keeps it until the administrator removes
  it, and it counts again only if the same application publishes the same port again.
- "Manage applications" off reports no public port.

*What this does not protect.*

- The daemon runs as the same user as any program of that user, and the hub cannot tell the list
  of the applications program from a list that such a program writes into a claim. Until the key of
  the device (task W7, SF-039) each program that runs as the user of the daemon can make each public
  route of that machine serve. This is the limit that K10 Section 6.4.2 already records for
  `applications` `on` (R-236). Against a holder of a hub token, an API key, a builder token or a
  tool of `anima mcp` the consent is a guard; SF-391 stays open until W7.
- A person who controls the hub can make a route serve by writing `machine_consent` in its
  database; such a person reaches each open port already (Section 11.3).
- With a consent for each port, a login token can later add a new public name for a port that has
  the consent and the machine is not asked again; that is the threat of R-384 for each later name.

**The hub may open applications (R-796 as R-NEW-channeltext amends it).**

- The switch and the ports are in a file of their own, `hub-may-open.json`, beside the settings file, with the same owner and
  mode: `{ "version": 1, "setOnAt": <seconds>, "mayOpen": true, "ports": [] }`. `setOnAt` is the time of "Manage applications"
  that the answer was given for. A file that is absent, that the program cannot read, or that has a different `setOnAt` counts as
  off, and it stops no container work. An older program does not read the file, and then no application has a channel.
- The hub, the daemon and a request on the socket cannot write it. The writer holds a lock on the file from its read to its write.
- It covers only the applications that the hub of the recorded pair installed on this machine, before and after the answer. It
  never covers an adopted project, a container that a person started, or an application that a different hub installed.
- The question is: "May your hub open the applications that it installed or will install on this machine? A person who controls
  the hub can then open each of them, also one with no name. Some applications ask for no sign-in on such a request." The
  answer with no text is no.
- Each setup of Hosting for a system engine that a person answers asks it one time: in the terminal after the question of
  "Manage applications" (on AnimaOS, `sudo anima-enable-hosting --enable` with a terminal), and in the Anima app before the
  password. A setup with no person (the first start of AnimaOS, a server that root sets up) does not ask it and writes no
  file, so the switch is off there until the administrator sets it.
- A machine whose Hosting was set up before this version: the program tells the accepted user on its socket if the question was
  answered. When it does not say so, as an older program does, the update of the programs asks. The writer takes this answer only
  when there is no answer for the `setOnAt` of now.
- The administrator sets it on or off at each time: `anima-daemon applications hub-may-open on` or `off` on ordinary Linux, and
  `sudo anima-enable-hosting --hub-may-open on` or `off` on AnimaOS. Each runs
  `anima-hosting-settings --hub-may-open on|off <application-root>` as the administrator. The writer refuses `on` for an
  engine of a user.
- **Off closes each path.** The program reads the file again at least each 5 seconds, on its own: also while a step runs or the
  engine does not answer. It then withdraws all channels at the same time (Section 6.4.16), and each open stream ends within 10
  seconds after the change. The command waits for this. When the record has an entry or a process of `anima-channel` is there
  after 15 seconds, for example because the program hangs, the command empties the folder of the channels and ends each process of
  that user itself, as the administrator. No other program runs as that user. Only when the record is empty and no such process
  is left, it says "The hub can open no application through this switch now". Else it says that it could not confirm it, and
  fails. The applications continue to run, and their names stay in Anima with the reason that the switch is off.
- "Manage applications" off also closes each path. To set it on again makes a new `setOnAt`, so the question comes again. A setup of Hosting and
  "Manage applications" off also delete `hub-may-open.json`, before they write or delete the settings file. Thus a machine that
  moves to a different hub does not keep the answer.
- A change of it needs no start of the program and does not stop container work. After a change the writer asks the daemon to
  claim at once. It writes one line in the log of the machine: who, and on or off (SF-453).
- *What this does not protect.* A program that runs as the person can prepare the command, but the person must give the password.
  The log of the machine and the Anima app show the switch. The list of open ports of the link (HMD-049) is a different path, and
  this switch does not change it.

**Ports for the hub.**

- `ports` is a list of at most 64 `{ "application": "<identifier>", "port": <1024 to 65535> }`, with at most one entry for an
  application.
- An application that publishes exactly one TCP port needs no entry; an entry for it must name that port. For one that publishes
  more, the administrator names the port with `anima-hosting-settings --hub-port <application-root> <application> <port>`, and
  removes it with `--not-hub-port <application-root> <application>`. Without an entry, the hub can open no port of that
  application. An entry has no effect while the switch is off. `--hub-port` is refused when there is no
  answer for the `setOnAt` of now, so it cannot make an answer.
- The ports that "Public ports" refuses are refused here too, and also 2375, 2376 and 10250.

R-390 stays: only a public route needs the consent to be public.

**Storage places and the media place (the storage places amendment, accepted by R-926 (H327 a)).**

- The name of a storage place has 1 to 32 characters of `a-z`, `0-9` and `-`, and starts with a
  letter. `default` and `media` are not names of a storage place. A machine has at most 16 storage
  places and at most one media place. The name of the media place in the claim is `media`.
- The settings writer refuses a folder that does not exist, and makes none. It records the real path
  of the folder and the mount that holds it. It opens the real path with no link and finds the mount
  by the mount identifier of the opened folder (`statx` with `STATX_MNT_ID`), which is the first
  field of one line of `/proc/self/mountinfo`. From that line it records the mount point, the type
  of the file system and the field `root`. It also records the identity of the file system:
  - for `xfs`, the UUID that `XFS_IOC_FSGEOMETRY` gives on the opened folder;
  - for `btrfs`, the UUID that `BTRFS_IOC_FS_INFO` gives on the opened folder;
  - for `ext4`, the UUID in the superblock of the device that the field `major:minor` of the line of
    `mountinfo` names (not the source field, which can be `/dev/root`);
  - for `zfs`, the name of the dataset (the source of the mount) and its property `guid`, because a
    different pool can have a dataset of the same name;
  - for a network file system of the media place, the source of the mount (the server and the
    export, or the share).

  It records no device number and no `f_fsid` of `statfs`: XFS gives `f_fsid` from the device
  number, which can change at a boot. The program reads the identity again at each item that names
  the place, and when the mount identifier or the field `major:minor` of the mount of the place
  changes. For the answer about the places between two items (Section 4), it can use its last read
  for the same mount identifier and the same `major:minor`. Task H327 c verifies each of these reads
  on a real machine.
- The writer refuses a place that breaks a rule below. The applications program applies each rule
  each time it reads the settings file, and again for each answer about the places to the daemon
  (Section 4), so that a disk that goes away is `missing` at the next claim.
  1. The real path is a folder.
  2. The real path is not `/`. It is not at or below `/proc`, `/sys`, `/dev`, `/run`, `/boot`,
     `/etc`, `/usr`, `/bin`, `/sbin`, `/lib`, `/lib64`, `/root`, `/var/lib/docker` or
     `/var/lib/containerd`. The program also refuses a place at or below the data folder of the
     engine, as the engine gives it. The writer starts no program of Docker, so it cannot.
  3. The real path is not at or below the folder of the applications (Section 6.4.5), the folder of
     the settings, the folder of the socket of the program or the home folder of the accepted user of
     the daemon. It is not at, below or above a different place.
  4. The owner of the real path is the user that the applications program runs as.
  5. Neither the real path nor a folder above it can be written by a user who is not the identifier
     0, an administrator account or the user that the program runs as. "Can be written" is decided as
     in Section 6.4.1 (SF-035).
  6. The real path gives no right to its group or to others, by its mode bits or by its access list.
     The media place has one exception (below).
  7. The real path is not a mount point.
  8. The mount of the opened real path, found by its mount identifier, has the recorded mount point,
     type, field `root` and identity. Thus a place that was recorded on a file system that is not the
     root file system breaks this rule when the root file system holds its path.
  9. The engine is a system engine on Linux (Section 6.4.1), and `statx` of the opened place sets
     `STATX_MNT_ID` in `stx_mask` (Linux 5.8 and later have it). A place on an engine of a user is
     refused.
  10. SELinux is not enforcing on the host: the file `/sys/fs/selinux/enforce` is absent or holds
      `0`. The writer says: "Storage places do not work with SELinux enforcing in this version."
  11. The type of the file system is `ext4`, `xfs`, `btrfs` or `zfs`. Each of these keeps a Unix
      owner and mode for each file, and an inode number that does not change at a mount. The writer
      refuses each other type and says: "A storage place must be on ext4, XFS, Btrfs or ZFS." For
      example, FAT and exFAT keep no owner on the disk and give new inode numbers at each mount. The
      media place can also be on NFS or SMB (OD-HOST-132 B), in the cases below. A pool of FUSE, for
      example `fuse.mergerfs`, is not a storage place and not a media place in this version.
- The program applies rules 1 to 8 again after `up --no-start`, and before each item that names the
  place (Section 6.4.6). A place that breaks one gives `place_missing`.
- The writer refuses `--not-storage-place` and `--not-media-place` while a record of the applications
  program (`storage.json`, Section 6.4.5) names the place, and it names those applications. A change
  of the folder of a name is a removal and an add, and the writer refuses it for the same reason. It
  also refuses a change of `--media-owner` while a record names the media place. `--not-media-place`
  removes the setting only. It never deletes a folder or a file.
- A storage place whose disk does not come back. `--not-storage-place <name> --data-gone` tells Anima
  that the data of that place is gone, for example after a disk broke or its file system was made
  again. The writer accepts it only for a place that is `missing`: the place breaks rule 1 or rule 8.
  It says: "Anima forgets the data of <applications> in <name>. It deletes nothing there." It then
  removes the place from each `storage.json` that names it: each volume in that place and each
  recorded folder in it. It deletes no folder and no file, and it removes the setting of the name.
  It changes `storage.json` as the program does, with a new file and a rename, while it holds the lock
  that each item of the program holds; while an item runs, it refuses and says so. After this, an
  apply of such an application is refused with `place_changed` (the hub still gives the volume its
  place, and no record has it), and a removal with `volumes` true checks and deletes only the places
  that stay. A copy whose folders are in that place is not of the kept version (Section 6.4.5).

*The media place.*

- The folder that the administrator names obeys rules 1 to 10. It holds one folder, `data`, with the
  layout of Section 6.4.5.
- The exception to rule 6 (OD-HOST-133 B): that folder may give its group the rights to read and to
  enter (the mode `0750`, and no other entry in its access list). This is permitted only when the
  mount that holds it has the options `nosuid` and `nodev`. The program reads the options of that
  mount each time it applies the rules. A folder with `0750` on a mount without both options breaks
  rule 6.
- `--media-owner` names the user and the group that own `data` and its layout (OD-HOST-130 B).
  Without it, the writer takes the owner and the group of `data` when `data` exists. Else it refuses
  and asks for `--media-owner`. The writer refuses the identifier 0 as the user or the group. When
  the user is an account that can sign in (its shell is not `nologin` or `false`), the writer says:
  "The files of the library will belong to <name>."
- The writer makes `data` and each folder of the layout that is absent, with the media owner and the
  mode `2775`. It keeps each folder that exists, with its files, and sets no owner on a file. It then
  reads the owner and the mode of each such folder again. When they are not the ones that it set, it
  refuses the place.
- Rule 11 for the media place: the type is one of the four types of rule 11, or one of these network
  types, each only in this case:
  - NFS (`nfs`, `nfs4`): the export maps the identifier 0 of the machine to the identifier 0 on the
    server (`no_root_squash`). With `root_squash`, the default of an NFS export, rule 4 fails and the
    writer cannot set the owner. The writer then says: "A media place on NFS needs an export with
    no_root_squash."
  - SMB (`cifs`, `smb3`): the mount has the Unix or POSIX extensions, so that each file has its own
    owner and mode. Without them, each file gets the owner and the mode of the mount options, and the
    owner and the mode of `data` cannot be set. The writer then says: "A media place on SMB needs a
    mount with the POSIX extensions."

  The writer also gives the sentence of its type when an open or a set in a network media place is
  refused with `EACCES` or `EPERM`, also when `data` and its layout exist and it sets nothing. The
  writer refuses each other network type. Task H327 c tries NFS with and without `root_squash`,
  and SMB with and without the POSIX extensions (test D6 of the design). Until D6 passes, the writer
  refuses a media place on a network file system.
- The program checks `data` as a folder with no link that it opens from the checked named folder. It
  checks no owner and no mode below the named folder.

*What this does not protect.*

- An application that mounts the media place can read, change and delete each file in it, and can
  make links in it. No program of Anima follows a link below `data`.
- A media place on NFS needs `no_root_squash`. The identifier 0 of each client of that export then
  has the rights of root on each file of the export.
- A person who controls the hub can put the volume of an application of their choice in a storage
  place, through a reviewed override, and fill that file system. Each program of the user of the
  daemon can ask for the same with no hub (R-236).
- During `up --no-start`, before the check of the places (Section 6.4.6), the engine copies the
  content of the image into an empty volume. When a volume of the same name was there before with a
  different `device` that is an empty folder, the engine writes the content of the image into that
  folder before the program refuses the item with `name_taken`. Only a holder of the Docker right
  can make such a volume; an adopted project that holds the socket of the engine is one (R-232). No
  container of the item starts.
- Linux can give a freed mount identifier to a new mount. When a different file system is mounted at
  the same point with the same `major:minor` (for example a disk made again on a different computer
  and plugged in again), the claim can show the place `ok` from the last read until the next item
  that names the place. That item, the probe and the worker read the identity again, so none of them
  uses the wrong disk.
- At a boot with the disk of a place not mounted, a container that mounts the place does not start
  (fact D5 of the design). Anima does not start it when the disk comes later: the person starts the
  application. Test D5 records what the engine does then.
- The hub never names a path, and the claim gives it names and bytes only. The hub can still learn a
  path in other ways. The drives of a machine give their mount points (MET-029). The detail of a
  container (HOST-017), which the hub reads itself with `docker container inspect` over its SSH login
  to the machine, gives as the source of each mount: for a volume in a storage place, the folder
  `_data` of the volume in the engine; for the media place, the real path of `data`. An SSH login of
  the hub that can use Docker can also read each `device` with `docker volume inspect`; on a system
  engine that login has the rights of root. This text does not change those reads.

#### 6.4.3 Which containers and projects a type reaches

- A container is reached only when the applications program finds, from its own records and the
  project label of the container, that it is of an application that Anima installed or of an
  adopted project. With "All containers" on, each container is reached. Each other container is
  refused (`not_adopted`).
- Each type refuses an item that names, or would stop, start, make again or remove, a container or
  a project of the list "Protected". The list holds names of containers and names of projects.
- A project whose name starts with `anima-` cannot be adopted.

#### 6.4.4 What a Compose file from the hub may have

**How the file is read (SF-034, SF-036, SF-042).** The applications program reads the file with
its own code, not with the reader of Compose.

1. It refuses a file of more than 256 KiB, a YAML alias or anchor, a tag, the merge key, a second
   document, a key that is not a string, a key that is there two times, a depth of more than 32,
   more than 32 services, more than 16 networks and more than 64 volumes. A name of a service, a
   volume, a network or a config has 1 to 63 characters of `a-z`, `0-9`, `-` and `_`, and
   starts with a letter or a digit.
   A scalar is read as its text, with or without quotes; a plain scalar that YAML reads as "no
   value" is no value. Where a rule asks for a number or a truth value, the text has that form
   (`8080`, `true`), and the writer of step 5 writes it with its type.
2. It applies the list of keys below to the file as it came. A key that is not in the list is
   refused at any level: thus `include`, `extends`, `env_file`, `profiles`, `build` and `name` are
   refused before a variable is filled.
3. It fills the variables itself, in a scalar value after the YAML is read, never in a key. A
   variable is `${NAME}` or `${NAME:-text}`. The result is one scalar of text: it is never read
   again as YAML, and it is not filled a second time. `$$` is one `$`. Each other `$` is refused. The `text` of `${NAME:-text}` has no `$` and no `}`.
   A name that the environment file does not have, and that has no `:-text`, is refused. The one
   source is the environment file of the item, which holds lines `NAME=value`: a name has the
   characters `A-Z`, `0-9` and `_`, the value is the text after the first `=` with no rule for
   quotes, and a name that is there two times is refused. An empty line and a line that starts with `#` are
   ignored; each other line with no `=`, and a line with a carriage return or a NUL, is refused.
   The expanded scalar values share a 4 MiB UTF-8 budget (`too_large`).
4. It applies the list of keys and the rules of values to the result.
5. It writes the final form itself, as JSON, which Compose reads as a Compose file: each string in
   quotes, with each character below U+0020, U+007F to U+009F, U+2028, U+2029 and U+FEFF escaped as
   `\uXXXX` and no pair of surrogates (a NUL in a value is refused), each number and each truth value from its own typed
   value, `mode` as a string of octal digits, each service with the image by the digest that it
   pulled, each `$` written `$$`, the top-level `name` equal to the project name, and each path of
   the machine as the real path. Compose reads only this file.
6. It starts the project from the final form only, with the project name and the path of the file
   as arguments. It never gives the environment file to Compose, and the file has a name that
   Compose does not read. Thus the check and the start read one input (SF-017).

(Storage places, the storage places amendment, accepted by R-926 (H327 a).) Step 5 also writes
the places that the member `storage` of the item gives (Section 6.4.6):

- For a volume in a storage place, the top-level volume of the final form has `driver: local` and
  `driver_opts` with exactly `type: none`, `o: bind` and `device:` the real path of its folder
  `volumes/<volume>` (Section 6.4.5).
- For the volume in the media place, the final form has no top-level volume. Each mount of that
  volume becomes `type: bind`, with `source` the real path of `<media place>/data`, the target
  `/data`, the same `read_only`, and `bind.create_host_path: false`, so that an absent source stops
  the start.
- The final form never has `x-disposable`, and the program never gives `--yes` to Compose. The
  program gives each command of Compose `/dev/null` as stdin. With no terminal, Compose reads the
  answer to a question from stdin, so it reads no answer and keeps an existing volume whose
  definition differs, with no change.
- Only the final form has these members. The Compose file of the hub still has none of them: a
  top-level volume has no member, and a mount of a service has no other type and no other member
  than the table below permits.
- For these members the program also reads its settings file and `storage.json` (Section 6.4.5).
- This text rests on the Docker facts D1, D3, D4 and D5 of the design (its Section 13): the local
  driver mounts `device` and nothing else, and makes no folder for it; the engine keeps the folder
  when it removes the volume; Compose with no answer keeps an existing volume; and a container that
  mounts a place does not start, also after a restart of the engine, when the disk is not mounted.
  `type: none` with `o: bind` is not in the documentation of Docker. Task H327 c tries each fact on
  a real engine, and again for each new major version of the engine. Until each passes on the
  supported machine profile, the applications program refuses each item that names a place with
  `not_at_machine`. It also refuses with `not_at_machine` an item that names a place on an engine
  whose major version is not in the list of the versions that passed D1, D3, D4 and D5.

No file of the machine other than the two files of the item is opened for this.

**The keys that are permitted.** A key, at any level, that is not here is refused
(`file_not_permitted`). The names below `services`, `volumes`, `networks`, `configs`, `environment`, `labels` and
`depends_on` are names, not keys of this list. A name of `environment` has no `=`, and its value is
never "no value".

The forms of the values: a time is whole seconds, written as a number or with `h`, `m` and `s`
(`90`, `1m30s`); a size is a whole number of bytes, or one with `k`, `m` or `g`; `cpus` is a
decimal number; `mode` is a text of 3 or 4 octal digits; a truth value is `true` or `false`.

| Where | Keys, and the rule of each |
| --- | --- |
| The top level | `services`; `volumes`; `networks`; `configs`. There is no `secrets`: a secret of an application is a variable of the environment file |
| A top-level volume | No member |
| A top-level network | `driver` with the value `bridge`; `internal` |
| A top-level config | `content` only |
| A service | `image`; `command`; `entrypoint`; `environment`; `restart`; `depends_on`; `healthcheck`; `user`; `working_dir`; `hostname`; `stop_signal`; `stop_grace_period`; `read_only`; `tmpfs`; `init`; `cap_drop`; `expose`; `mem_limit`; `cpus`; `pids_limit`; `labels`; `logging`; `security_opt`; `ports`; `volumes`; `networks`; `configs`; (version 0.11) `shm_size`; `gpus`; `devices` |
| `image` | A reference that starts with `a-z` or `0-9`: a name with the characters that a registry permits, and a tag or a digest. The program gives it to a command after `--`. The applications program starts only an image that it pulled for this application, by the digest of that pull. It never starts an image that was on the machine for a different reason (SF-041) |
| `healthcheck` | `test`, `interval`, `timeout`, `retries`, `start_period`, `start_interval`, `disable`. `interval` is at least 5 seconds, `timeout` and `start_interval` at least 1 second; `retries` is a whole number; `disable` is a truth value |
| `depends_on` | Names of services of this file; or, for each, `condition`, `restart`, `required` |
| `environment` | Each entry has a name and a value; the form with a name only is refused |
| `user`, `working_dir`, `hostname`, `stop_signal`, `restart`, `expose`, `cap_drop`, `command`, `entrypoint` | A text or a list of texts in the form that Compose gives each; `restart` is `no`, `always`, `unless-stopped` or `on-failure` with a count; `expose` is whole numbers from 1 to 65535; `hostname` and an alias have the form of a name; `cap_drop` is names in capital letters; each other is one line of text with no control character |
| `tmpfs` | An absolute path in the container with no `:` and no `,`. The program sets each option |
| `labels` | A key whose prefix is in "Label prefixes" of the machine. After the install no prefix is named, so no label is permitted (SF-043). A prefix that starts with `com.docker.` cannot be named |
| `logging` | `driver` with the value `json-file` or `local`. The program sets the size and the count of the files |
| `security_opt` | Only `no-new-privileges:true` |
| `ports` | Only the long form: `target`, `published`, `host_ip`, `protocol`. `published` and `target` are always present and are one whole number each, not a range; `protocol` is `tcp` or `udp`. `published` is a port from 1024 to 65535. With "Open to the network" off, `host_ip` is `127.0.0.1`; a different address, or none, is refused (`not_at_machine`) |
| `volumes` of a service | Only the long form: `type`, `source`, `target`, `read_only`. `source` is always present. The type `volume` with a volume of this file; or the type `bind` whose source is exactly `binds/<name>` of the application (Section 6.4.5). No other type and no other member. A `target` is an absolute path with no `..`; it is not `/`; two mounts of one service have different targets |
| `networks` of a service | Names of networks of this file; or, for each, `aliases` |
| `configs` of a service | Only the long form: `source`, `target`, `mode`, with a source of this file and the rule of a `target` above |
| `gpus` (version 0.11) | Only the text `all`: each NVIDIA graphics processor that the engine can give. With "Graphics processors" off, the file is refused (`not_at_machine`). The program writes it as the device request `deploy.resources.reservations.devices` with the driver `nvidia`, the count `all` and the capability `gpu`, which each version of Compose reads |
| `devices` (version 0.11) | `/dev/dri` (the render nodes of a graphics processor) and `/dev/kfd` (the compute interface of AMD), each one time, as one text or a list. No other path and no `:`. With "Graphics processors" off, the file is refused (`not_at_machine`). The program writes each at the same path in the container. It also writes `group_add` with the group of each file of the device on the machine, other than the group root, so that a user of the container that is not root can open it. A file never gives `group_add` |
| `shm_size` (version 0.11) | A size above zero. The program writes the lower of it and the memory limit of the service (OD-HOST-51, R-803) |

**What the program adds, and the limits (SF-029, SF-044).** It adds to each service
`cap_drop: [NET_RAW]`. For `mem_limit`, `pids_limit`, `cpus` and `stop_grace_period` it uses the
lower of the value of the file and its own limit, and its own value when the file has none. A
value of one of them that is zero or below is refused. `healthcheck.interval` is at least 5
seconds. Before a pull
it refuses the item when the free disk is below its own limit (`limit_disk`). Each "own limit" is the setting "Limits of a service" of
Section 6.4.2. It starts an application with `up -d --remove-orphans --pull never --no-build`.

*What "Graphics processors" does not protect (version 0.11).* A container with a graphics processor reaches the
kernel driver of that device, and shares the device with each other container that has it. "Limits of a service"
does not limit the memory of the graphics processor. The setting gives no other right: the container keeps each rule
of this section.

**The check of the hub.** The hub applies the same list to the text of the file before it makes an
item, so that the operator sees a refusal early. It opens no file and no address, and shows no
text of an error of a reader (SF-023). The check of the machine is the control.

#### 6.4.5 Where the files are

The applications program keeps the applications that Anima installed below one folder that only
the user that it runs as can reach. Each application has one folder, named by its UUID.

- `files/` holds the Compose file as it came, the final form and the environment file; and, when
  `keep` is 1, the Compose file as it came, the environment file and the image digests of the
  earlier version.
  The final form holds values of the environment file, so only the user that the program runs as
  can read `files/`. No mount can name `files/`.
- (application channel, R-NEW-channeltext) `files/deployment.json` holds 32 random bytes that name this deployment, and the SHA-256 of the pair of the hub
  that installed the application (Section 6.4.16).
- `binds/` holds one folder for each bind mount. A bind mount names exactly `binds/<name>`, where
  `<name>` is 1 to 64 characters of `a-z`, `0-9`, `-` and `_`. The program makes that folder
  itself. Directly before the start it checks, without following a link, that it is a real folder
  below a real `binds/` (SF-016).
- On an engine in a virtual machine, the folder must be below a folder that the engine shares.
- `copies/` holds the one copy of the data of the application (HOST-054, version 0.6): one folder for each named
  volume of the project and one for each `binds/<name>`, and a file `copies.json` with, for each
  folder, its source, the count of its entries and the bytes of its regular files. Only the user that
  the applications program runs as can reach `copies/`. No mount can name `copies/`, and the rules of
  a bind mount refuse a source below it.
- The copy belongs to the kept version. Each apply that changes or deletes the kept version (also an
  apply with `keep` 0, and an apply whose project has no volume and no bind mount) deletes `copies/`
  unless it makes a new copy in the same apply. `copies/` never holds the data of a version that
  `keep` does not hold.

(Storage places, the storage places amendment, accepted by R-926 (H327 a).)

- Each copy is in a folder of its generation (OD-HOST-129 C). `<generation>` is a whole number, 1
  more than the generation that `copies.json` names, or 1. `copies/<generation>/` of the folder of
  the application holds the copy of each named volume that is not in a storage place and of each
  `binds/<name>`. `<place>/<application>/copies/<generation>/<volume>` holds the copy of each volume
  in a storage place, on the file system of its data. `copies.json` stays in `copies/` and names the
  generation, the folder of each copy, and the SHA-256 of each of the three kept files below.
- The kept version stays in `files/`, as in version 0.5: `kept-compose-as-it-came.yaml`,
  `kept-environment-of-the-application` and `kept-digests.json`. A copy belongs to the kept version
  only when the three kept files have the SHA-256 that `copies.json` names, and each place of its
  folders is in `storage.json`. Else
  `application_back` with `data` true is refused with `nothing_kept`, and the next copy deletes it.
  An application with no `copies.json`, which each application has before this version, keeps its
  kept version in `files/` with no copy, as before. A `copies.json` of version 0.6 names no
  generation and no SHA-256, so its copy is not of the kept version: `application_back` with `data`
  true is refused with `nothing_kept`, and the next copy deletes it and each folder that it names, as
  the next copy of version 0.6 does.
- The deletion of the copy that the point above asks for deletes the folders of each generation: in
  `copies/`, with `copies.json`, and in `<place>/<application>/copies/` of each storage place of the
  application. It never deletes `<place>/<application>/copies/` itself, which only
  `application_remove` with `volumes` true deletes (Section 6.4.8).
- `storage.json` in the folder of the application is the record of its places: for each volume in a
  place, the place and the kind of the volume; the inode of each recorded folder; and the state
  `first` or `done` of the first apply (Section 6.4.6). Only the program writes it, apart from
  `--data-gone` of the settings writer (Section 6.4.2), each time as a
  new file that it renames over the old one. It is not in `files/`, so `application_remove` with
  `volumes` false keeps it (Section 6.4.8). No mount can name it.
- A storage place holds, for each application that `storage.json` names it for, the folder
  `<place>/<application>`, with `volumes/<volume>` for each volume of that application in that place,
  and `copies/`, which holds the folders of the generations of its copies. `<application>` is the
  UUID of the application, and `<volume>` is the name of the volume in the file.
- The recorded folders are `<place>/<application>`, `volumes/`, `copies/` and each
  `volumes/<volume>`. The first apply makes them (Section 6.4.6), and the program never makes a
  recorded folder again. A folder of a generation is not recorded: the program makes it for a copy
  and deletes it.
- The program makes each folder in a place with `mkdirat` from its opened parent, with the owner that
  it runs as. It sets the mode `0700` itself with `fchmod`, not through the umask. It then opens the
  folder with `O_NOFOLLOW | O_DIRECTORY` and, for a recorded folder, records the inode of the opened
  folder. Only an item of that application uses these folders.
- The walk of a place. Each deletion in a place (the removal of Section 6.4.8, the deletion of a
  folder of a generation, and the clean of a first apply that failed) and the count of the bytes of
  Section 6.4.6 use this walk:
  - It goes from opened folders with `openat` and `unlinkat`. It follows no link, and removes a link as
    a link.
  - It does not enter a folder whose mount identifier (`statx` with `STATX_MNT_ID`) is not the one of
    `<place>/<application>`, or, for `copies/` of the folder of the application, the one of the
    folder of the application. Thus it does not enter a bind mount below that folder, also a bind
    mount of a folder of the same file system, and it does enter a subvolume of Btrfs, which is in the
    same mount.
  - It deletes a recorded folder only when its inode is the recorded one. A recorded folder that has
    no recorded inode, because a stop of the machine came between its creation and its record, is
    checked by rule 8 of its place only.
  - It keeps each folder that it does not enter or does not delete, and the log of the machine names
    each.
- The media place holds the folder `data` with this layout: `downloads/complete`,
  `downloads/incomplete`, `downloads/watch`, `library/movies`, `library/tv`, `library/music`,
  `library/books`, `library/audiobooks`, `library/podcasts`, `library/photos`. The layout is fixed in
  this text; a new folder of it is a change of K10. An application mounts `data` at `/data`, and
  nothing else of the media place. No program of Anima follows a link below `data`.

#### 6.4.6 `container_action` and `application_apply`

`container_action` starts, stops or restarts one container.

```json
{ "container": "4f5c1d2e3a4b…64 hexadecimal characters", "action": "restart" }
```

- `container` is 64 lower-case hexadecimal characters: the full identifier. A shorter value, a name
  and an identifier that the engine does not have are refused.
- `action` is `start`, `stop` or `restart`. There is no `kill`, no `pause` and no `remove`.
- `start` is permitted only for a container of an application that Anima installed, or whose
  restart policy is not `no`.
- A `stop` does not wait for an `application_apply` that waits for health: the wait for health
  does not hold the place of the item that changes Docker.

`application_apply` installs or updates one application that Anima installed.

```json
{ "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e", "fileSha256": "…64 hexadecimal characters", "environmentSha256": "…or null", "pull": true, "keep": 1 }
```

- `application` is a UUID in the form of 36 lower-case characters; each other value is refused.
  The project name is `anima-` and the 32 hexadecimal digits of that UUID. The item is refused when
  a project of that name exists with a different folder (SF-028).
- The machine gets the two files with the purposes of Section 8 and refuses a file whose SHA-256
  is different (`program_mismatch`). The rules of Section 6.4.4 are applied at each apply.
- `pull` true gets the image of each service again. `pull` false uses the digests of the last
  apply of this application, and is refused for a service that has none. A pull uses no login,
  unless the owner named the registry at the machine.
- The start removes the containers of the project that the new file no longer names.
- `keep` is 0 or 1: with 1, the machine keeps the Compose file as it came, the environment file and
  the image digests of the version before this apply.
- (Storage places, the storage places amendment, accepted by R-926 (H327 a).) The item can have
  the member `storage`, the place of each volume:

  ```json
  { "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e", "fileSha256": "…", "environmentSha256": "…", "pull": true, "keep": 1,
    "storage": { "library": { "place": "hdd", "kind": "files" }, "media": { "media": "all" } } }
  ```

  - `storage` is an object of at most 64 members. Each key is the name of a top-level volume of the
    file. Each value is `{ "place": "<name>", "kind": "<kind>" }` or `{ "media": "all" }`. `<name>`
    is the name of a storage place. `<kind>` is the kind of copy of the volume in the recipe:
    `files`, `sqlite`, `postgresql`, `stopped`, `cache` or `media`. `{ "media": "all" }` puts the volume in the
    media place. A missing member is `{}`. The member names no path, no device and no mount point.
  - The word "media" has two meanings. The kind `media` is a kind of copy of a volume (OD-HOST-129
    C). The media place is a folder of the machine (Section 6.4.2), and the volume in it,
    `{ "media": "all" }`, has no kind.
  - The hub sets the member; no actor of Section 6.4.12 gives it. The first places of an application
    come only from `catalogue_override_apply` (Section 6.4.15), and the hub records them with its
    receipt. Each later `application_apply` of that application carries the recorded place of each
    top-level volume of its file, and no other key. The kind is the kind of the recipe of that
    version. The hub keeps the recorded places until an `application_remove` with `volumes` true
    that keeps no folder (Section 6.4.8).
  - The places are fixed at the first apply, and the program records them in `storage.json`
    (Section 6.4.5). An `application_apply` must give each recorded volume that its file has the
    recorded place, and no place to a volume that has no record. Else the program refuses it with
    `place_changed`. The program uses the kind of the item for the copy, and records it again in
    `storage.json`. A recorded volume that the file no longer has keeps its folders and its record
    until `application_remove` with `volumes` true. A volume that a later version adds has no record,
    and stays on the disk of the engine (OD-HOST-131 A).
  - The program refuses the item with `file_not_permitted` and the rule `storage_volume` when a key is
    not a top-level volume of the file. It refuses with `place_missing` when a place is not set at the
    machine or breaks a rule of Section 6.4.2, and when a value is `{ "media": "all" }` and the media
    place is not set or breaks a rule. It refuses with `file_not_permitted` and the rule
    `media_target` when a mount of the volume in the media place has a target that is not `/data`.
  - The first apply. A first apply is an item with places for an application whose folder has no
    `storage.json`; only `catalogue_override_apply` gives one (above).
    - Each `<place>/<application>` must be absent (`name_taken`).
    - Before it makes the first folder in a place, the program writes `storage.json` with the places,
      the kinds and the state `first`. It then makes the recorded folders of Section 6.4.5, and
      records the inode of each directly after it makes it.
    - Directly before the start, the program sets the state `done`.
    - When a first apply fails or is stopped before the state `done`, the program cleans it: it
      removes the containers of the project and each volume of the project in a storage place whose
      definition is the one that it wrote; it deletes each folder that `storage.json` names, with the
      walk of a place (Section 6.4.5); then it deletes `storage.json`. It removes no volume that it did
      not make. For a place that breaks one of rules 1 to 8 (for example a boot with the disk not
      mounted), and for a folder that the walk keeps, the clean deletes nothing: `storage.json`
      stays with the state `first` and names only those places, and a later clean tries again. A
      record that stays with the state `first` is a first apply that a stop of the machine or of the
      program cut, or a clean that kept a place. The program cleans each such record when it starts,
      before it answers the daemon, when no item runs; and an item that finds one cleans it before it
      does the item. Thus a first apply that failed leaves no folder in a place, unless the clean kept
      one.
    - After the state `done`, a failure keeps the folders and `storage.json`, as it keeps each volume:
      the application is installed.
    - An apply after `application_remove` with `volumes` false is not a first apply. `storage.json`
      stays, and the apply uses the recorded folders, as it uses a named volume that such a removal
      keeps.
  - When the member or `storage.json` names a place, the order of the apply is: get the two files and
    check them; pull; check the disk; stop the project; at the first apply, write `storage.json` and
    make the folders; copy; create the new version with no start
    (`up --no-start --remove-orphans --pull never --no-build`); check the places; start the
    containers that this made with the Compose command `start`, which makes no container and no
    volume; wait for health. A step that does not apply is left out: for example, at the first apply
    there is no project to stop and no copy.
  - The check of the places, directly after `up --no-start` and before the start:
    - For each volume in a storage place, the engine gives the driver `local` and exactly the options
      `type` `none`, `o` `bind` and `device` equal to the path that the program wrote, with no other
      option. Else `name_taken`: a volume of that name was there before.
    - Each place passes rules 1 to 8 of Section 6.4.2.
    - `<place>`, `<place>/<application>`, `volumes/` and `copies/` have the owner that the program
      runs as and the mode `0700`, and each recorded folder has its recorded inode. The folder of the
      media place has the rights of Section 6.4.2.
    - Each `volumes/<volume>`, and `data` of the media place, is a folder that the program opens from
      its checked parent with `O_NOFOLLOW | O_DIRECTORY`. `volumes/<volume>` has the recorded inode
      and the mount identifier of its place. The program does not check the owner or the mode of
      `volumes/<volume>`: the engine copies those of the folder of the image into an empty volume,
      and many images change them at each start.
    - A check that fails gives `place_missing` (or `name_taken`, above). The program never makes a
      recorded folder again: a folder that is gone is data that is gone, and the person must see it.
    - When a check fails at an apply that is not the first, the program starts no version. The
      containers stay stopped, and the item ends `failed`. Thus no container writes to a place that
      failed its check. At the first apply, the program cleans the apply (above).
  - The check of the disk, for a volume in a storage place: the program uses the free bytes of the
    file system of that place and the bytes of the regular files of `volumes/<volume>`. It counts them
    itself, with the walk of a place (Section 6.4.5), from `volumes/<volume>`. It counts no volume of
    the kinds `cache` and `media`. When the count of all the volumes of the item takes more than 300
    seconds in all, the item ends with `limit_count`. The engine gives no size for such a volume, so
    the rule `copy_not_possible` does not apply to it. The program refuses the item with `limit_disk`
    when, on one file system, the free bytes minus the bytes to copy there are below its own limit.
  - The copy of a volume in a storage place goes into its place, in the folder of a new generation
    (Section 6.4.5). The copy before an update never copies a folder of the media place.
  - With the cancel of an `application_apply` (HOST-070, version 0.13, which the branch
    `hosted/runtipi-apply` proposes), an item that names a place keeps these rules:
    - The point of the cancel is the first step that changes the project: the stop of the project,
      or `up --no-start` when no project runs. The program sends `starting` directly before that
      step, after the check of the disk and the count and, on Anima OS, after the admission of the
      maintenance lock, as version 0.13 says. The check of the places after
      `up --no-start` is a check after that point: when it fails, the item ends `failed`, as each
      failure after `starting` does.
    - A cancel before that point also ends the count of the bytes, as it ends the pull: the program
      ends the count, starts no later step and answers `cancelled`.
    - "No change" also holds for `storage.json` and the folders in each place: a cancel leaves them
      as they were.
    - The step `pull_and_start` holds the pull, the check of the disk and the count. The step
      `start` holds each step from `starting`: the stop, the copy, `up --no-start`, the check of the
      places and the start.
    - `catalogue_override_apply`, the one first apply with places, has no cancel.
- With `keep` 1, when the application has a version before this apply and its project has a named
  volume or a bind mount, the applications program makes one copy of the data. An apply with `keep`
  0, the first install of an application and an `adopted_apply` make no copy.
- The order is: get the two files and check them; pull; check the disk; stop the project; copy; start
  the new version; wait for health.
- The check of the disk: the program adds the size of each named volume, as the engine gives it
  (HOST-020), and of each `binds/<name>`. It refuses the item with `limit_disk`, before the stop, when
  the free disk of the folder of the application minus that sum is below its own limit (Section
  6.4.4, the setting "Limits of a service"). When the engine gives no size for a volume (a driver
  that is not `local`, or a size below 0), the program refuses the item with `copy_not_possible`
  before the stop. The item is then `failed`, and the application keeps running as it was.
- The copy uses only the engine and the images of the application, never a different image
  (SF-041): for each mount of the stopped containers, `docker container cp` from the container into a
  new folder below `copies/`, in archive mode, so that owner, mode and times stay. The program
  follows no link out of the mount and copies a link as a link. When it writes the archive into
  `copies/`, it refuses an absolute path, a path with `..` and a device file, and it follows no link
  that is already at the destination (the check of SF-016).
- A volume whose kind is `cache` in the recipe (Section 13.4 of [hosted-applications-stage-2.md](../docs/proposals/hosted-applications-stage-2.md)) is not copied. A file
  of the operator has no kinds, so each of its volumes is copied.
- (Storage places, the storage places amendment, accepted by R-926 (H327 a).) A volume whose kind
  is `media` (OD-HOST-129 C) is not copied either: it holds large files that an update does not
  change. The scheduled copies of HOST-042 still copy it.
- The program writes the new copy beside the old one and checks, for each folder, that the count of
  the entries and the bytes of the regular files agree with the source. Only then it replaces, in one
  rename, the old copy, `copies.json` and the kept Compose file, environment file and digests. Until
  then the old copy and the old kept version stay as they were.
- (Storage places, the storage places amendment, accepted by R-926 (H327 a).) This point replaces
  the one rename of the point above, for each application.
  - The program writes the new copy in the folders of a new generation (Section 6.4.5) and checks
    each folder as above.
  - It writes the three new kept files in `files/` beside the old ones, with names that end in
    `.next`, and a new `copies.json`, which names the new generation and the SHA-256 of the three
    `.next` files, beside the old one in `copies/`.
  - It renames the new `copies.json` over the old one. That one rename commits the copy and the kept
    version. A rename cannot cross file systems, so the commit is never a rename of a folder of a
    place.
  - It then renames each `.next` file over its kept file, and deletes the folders of each older
    generation, in `copies/` and in each place, with the walk of a place.
  - When the copy or its check fails, the program deletes the folders of the new generation and the
    `.next` files.
  - Before each item of the application, the program ends a commit that a stop of the machine cut: it
    renames each `.next` file whose SHA-256 is the one that `copies.json` names, and deletes each
    other `.next` file. Before it makes a copy, it deletes each folder of a generation that
    `copies.json` does not name.
  - When the application has a place, the program starts the version that ran before (the point
    below) with `up --no-start`, the check of the places and the Compose command `start`, as it starts
    a new version.
- When the copy fails, or its check fails, the program deletes the new copy, starts the version that
  ran before (with its digests and no pull), and ends the item `failed` with the cause `step_failed`.
  The update did not happen, and the kept version does not change.
- A stop of the item, or the end of `limits.seconds`, during the copy is an exception to the rule of
  Section 7 that the program starts no later step after a stop: the program still deletes the new
  copy and starts the version that ran before, then ends the item `stopped` (or `failed` with
  `limit_seconds`) with `copied` false.
- The result of `application_apply` adds `copied`: a truth value, true only when a new copy replaced
  the old one in this apply.
- The result has `health`: `healthy`, `unhealthy`, `no_check` or `not_waited`.
- A recipe of the catalogue of Anima names each image by a digest (R-233). A file of the operator
  can name a tag.

(application channel, R-NEW-channeltext) Before the program stops, starts again, replaces or removes a container of an
application, or puts back its data, it withdraws the channel of that application (Section 6.4.16).

#### 6.4.7 `adopted_apply`

Brings to its files a Compose project that Anima did not install and that the owner adopted.

```json
{ "project": "tracks", "action": "up", "pull": false }
```

- The owner adopts a project at the machine. At the adoption the applications program records the
  real path of each Compose file of the project and of its folder, as the labels of its containers
  give them at that time, and shows them to the owner with these sentences: "Anima can start, stop
  and update this stack. Anima starts this file as it is at that moment, and does not check if it
  changed. An update gets the newest images that the stack names and starts them. Anima does not
  check what those images do, and this stack runs with the rights that its file gives it."
- `adopted_apply` uses the recorded paths, never the labels at the time of the item. It gives each
  recorded file, the recorded folder as the project folder and the project name as arguments, with
  the environment and the configuration folder of Section 6.4.1. Compose reads the `.env` file of
  the recorded folder. A variable that the owner had in his shell is not there. It runs as the
  user that the applications program runs as.
- At the adoption the applications program makes the form of the project in this way, and refuses
  the adoption when the configuration hash that Compose computes for a service is different from
  the label `com.docker.compose.config-hash` of its container; where that cannot be compared, when
  the image, a port, a mount, the network mode, `privileged`, a capability, a device, the user, the
  command or the environment is different. A service with no container is shown and is not
  compared. The adoption screen also says: "Anima starts this stack with no variable of your
  shell and with no registry login of yours."
- `up` is `up -d --no-build`, with `--pull always` when `pull` is true.
- `action` is `up`, `stop` or `restart`. There is no `down`. `pull` true is permitted only with
  `up`.
- The applications program never changes a file of an adopted project (R-211).
- Anima does not check if a file of the project changed after the adoption: `up` starts the files
  as they are at that moment. A user who is not the administrator and who can write a file of the
  project, a file that it names (its `.env`, an `env_file`, a file of `include` or `extends`) or
  its folder, can thus become the administrator of the machine through Anima on a system engine,
  and get the rights of the owner of the engine on an engine of a user. The operator accepts this
  (R-235).
- The rules of Section 6.4.4 do not apply to an adopted project. The hub can make it get and start
  new images, and for a project that holds the socket of the engine the publisher of such an image
  then controls the machine. The operator accepts this (R-232).
- The screen and the command show the sentences above again before each `adopted_apply` with `up`.

#### 6.4.8 `application_remove`

```json
{ "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e", "volumes": false, "images": false }
```

- It stops and removes the containers and the networks of one application that Anima installed,
  from the kept final form; if the folder is gone, by the project label.
- It deletes `files/` of the application in each case.
- `volumes` true also removes the named volumes of the project and `binds/`. The applications
  program refuses it unless "The hub may delete volumes" is on (`not_at_machine`). With step 3 of
  Section 15.11, the applications program also checks the signature of the key of the operator on
  such an item (R-230, Section 15.9). `volumes` true also deletes `copies/`. With `volumes` false, `copies/`
  stays with the volumes until a later `application_remove` with `volumes` true (version 0.6).
- (Storage places, the storage places amendment, accepted by R-926 (H327 a).) `volumes` true also
  deletes, after the removal of the volumes, the folder `<place>/<application>` of each storage place
  that `storage.json` names, with each file in it, and then `storage.json`.
  - Before its first change, before it stops a container, the program checks each storage place that
    `storage.json` names (rules 1 to 8 of Section 6.4.2) and the inode of each recorded folder. It
    does not check the media place, because it deletes nothing there; it removes the media place
    from `storage.json` with the record. A storage place that is `missing`, or a recorded folder with
    a different inode, gives `place_missing`: the item changes nothing, and `storage.json` keeps the
    place. A recorded folder that is gone is not a fault of the removal. The person mounts the disk
    again; or, when the disk does not come back, the administrator gives `--not-storage-place <name>
    --data-gone` (Section 6.4.2) and the person asks again. For a folder with a different inode, the
    administrator can also delete `<place>/<application>` and ask again.
  - The delete uses the walk of a place (Section 6.4.5). When the walk keeps a folder (a folder on a
    different mount, or a recorded folder with a different inode), `storage.json` stays and names
    only the places of the kept folders, and the result counts the kept folders in `removed`
    (Section 7). A later `application_remove` with `volumes` true tries again.
  - The hub keeps an application with places bound to the machine, with its places, after each end
    that can leave `storage.json` at the machine: a removal with `volumes` false; a removal with `volumes`
    true whose `removed.keptFolders` is above 0; and a `catalogue_override_apply` with places that
    fails. For such an application, K1 `queueApplicationRemove` with `volumes` true stays permitted.
    This changes the built hub, which deletes the binding after a removal with `volumes` false and
    refuses a later removal with `CONFLICT`; for an application with no places that rule stays.
    Thus the administrator removes a place that such an application still names in this way: mount
    the disk again, remove the mount below `<place>/<application>`, or give `--data-gone` for a disk
    that does not come back, then ask a removal with `volumes` true. When it ends `done` with
    `removed.keptFolders` 0 or absent, the program has no `storage.json` for the application, the hub
    drops its places and its binding, and the writer accepts `--not-storage-place` for the place.
  - `volumes` false keeps the folders in the places and `storage.json`, as it keeps each volume. It
    deletes `files/`, and with it the kept version: no environment file of the application stays on
    the machine. `copies/` and the places then hold copies of the data only.
  - No item deletes a folder or a file of the media place. The media place is not a volume of the
    project and not a `binds/<name>`.
- `images` true also removes the images that the applications program pulled for this application
  and that no container uses.

(application channel, R-NEW-channeltext) Before the program stops, starts again, replaces or removes a container of an
application, or puts back its data, it withdraws the channel of that application (Section 6.4.16).

#### 6.4.9 `application_back`

The item:

```json
{ "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e", "data": false }
```

- `data` is a truth value; a missing `data` is false. With `data` false the item is as in version 0.5: the
  earlier images only, and `dataNotRestored` true when the project has a volume.
- A daemon of version 0.6 refuses an `application_back` with a member that it does not know. The hub
  makes an item with `data` true only for a machine whose daemon says, in its claim, that it can bring
  back data; for each other machine the hub refuses the request. So an older daemon never runs a way
  back with images only in place of one with data.
- With `data` true the applications program refuses the item with `not_at_machine` unless "The hub
  may delete volumes" is on (R-230). With step 3 of Section 15.11, it also checks the signature of
  the key of the operator on the item, as for `application_remove` with `volumes` true (Section 15.9). It refuses
  with `nothing_kept` when `copies/` holds no copy of the kept version.
- With `data` true the order is: stop the project; create the containers of the kept version with
  its digests, no pull and no start (`up --no-start`); for each folder of `copies.json`, empty the
  volume or the `binds/<name>` and copy the folder into it with `docker container cp`, through a
  container of the kept version that mounts it, with the checks of Section 6.4.6; check each
  `binds/<name>` again without following a link (SF-016); start the kept version; wait for health. A
  volume that is not in `copies.json` (a `cache` volume, or a volume that the new version added) is
  not changed.
- (Storage places, the storage places amendment, accepted by R-926 (H327 a).) With `data` true,
  each folder of the copy is the one of the generation that `copies.json` names; for a volume in a
  storage place it is in that place (Section 6.4.5). The program refuses the item with `nothing_kept`
  when the kept files do not have the SHA-256 that `copies.json` names. It does the check of the
  places of Section 6.4.6 directly after `up --no-start`, before the copy back: when it fails, the
  program copies nothing back, starts no version and ends the item `failed` with `place_missing` (or
  `name_taken`). It starts the kept version with the Compose command `start`. The way back gives
  each volume the place that `storage.json` records; it changes no place. A volume of the kind
  `media` and the media place are not in the copy, so the way back does not change them. The
  deletion of the copy after a way back that succeeded deletes the folders of its generation only
  (Section 6.4.5).
- When the copy back fails, and after a stop or the end of `limits.seconds` during the copy back, the
  program leaves the containers stopped and ends the item `failed` with `step_failed` (or `stopped`,
  or `failed` with `limit_seconds`), with `dataRestored` false and `dataNotRestored` true. It does not
  start a version with data that is partly copied back. The copy and the kept version stay, so the
  operator can ask again.
- After a way back that succeeded with `data` true, the copy and the kept version are deleted: a
  second `application_back` is refused until the next `application_apply`.
- After a way back with `data` false, the copy stays until the next `application_apply` changes the
  kept version (Section 6.4.5); a later `application_back` with `data` true is then refused with
  `nothing_kept`, because the kept version is gone.
- The result of `application_back` adds `dataRestored`, a truth value: true only when each folder of
  the copy was copied back. With `dataRestored` true, `dataNotRestored` is false.

(application channel, R-NEW-channeltext) Before the program stops, starts again, replaces or removes a container of an
application, or puts back its data, it withdraws the channel of that application (Section 6.4.16).

#### 6.4.10 `docker_prune`

```json
{ "what": ["containers", "images", "networks"] }
```

- `containers`: the stopped containers that have the project label of an application that Anima
  installed. `networks`: the networks of such a project that no container uses. `images`: the
  images that the applications program pulled for an application and that no container uses.
- With "All containers" on, the three members mean what `docker container prune`,
  `docker network prune` and `docker image prune` remove.
- In each case it never removes an image that `keep` holds, nothing of the list "Protected", and
  no container and no network of an adopted project (R-211).
- There is no `volumes` member: a volume is removed only with its application.
- The result has, for each member, the count of what was removed and the bytes that the engine
  says it freed.

#### 6.4.11 `container_follow`

```json
{ "container": "4f5c1d2e3a4b…64 hexadecimal characters", "tail": 200 }
```

- It sends the lines of the log of one container that Section 6.4.3 lets it reach. `tail` is 0 to
  1,000.
- Only the signed private report described in the [H92 amendment](hosting-container-follow.md)
  carries the raw lines. The hub keeps them in memory only during the exact active follow.
- The operator uses a current Login, Browser or linked CommandLine credential for the exact
  follow. Section 6.4.3 still governs local target eligibility.

(application channel, R-NEW-channeltext) The program and the forwarder write no nonce, no proof and no byte of a stream to a
log. The folder of the channels is not a log that an item can read.

#### 6.4.12 Which actor may ask for each type

The hub applies this table (R-234). The machine cannot see the actor. The hub makes no container item with no actor in this version: each item is the act of a person, an API key or an MCP tool (ETH-004). An update that the hub starts by itself (R-242 of [extensions-plan.md](../docs/plans/extensions-plan.md), for two stacks of that plan) is not in this version; it needs its own row here, with a ruling.

| Type | A login or a browser session | An API key or an MCP tool |
| --- | --- | --- |
| `container_action` | Yes | Yes |
| `application_back` | Yes; with `data` true only with the setting at the machine, and after the operator types the name of the application (the tier `name` of UI-033, R-565) | Yes with `data` false. No with `data` true |
| `application_apply` | Yes | Only the first install of an entry of the tested catalogue of Anima. The hub makes the file from the recipe. The key or the tool gives no Compose file, no environment file and no value of a variable, apart from a value that the recipe names as a choice with a fixed list. Not an update |
| `application_remove` | Yes; with `volumes` true only with the setting at the machine | No |
| `adopted_apply` | Yes | No. A key or a tool starts, stops and restarts one container with `container_action` |
| `docker_prune` | Yes | No |
| `container_follow` | Yes, including an exact linked operator CommandLine under the H92 amendment | No. No MCP tool returns a log (MCP-004) |

The hub refuses, with the error code `FORBIDDEN`, an item with `data` true from an API key or an MCP
tool. It refuses, with `INVALID` on the field `confirmName`, a request of a login or a browser session
whose `confirmName` is not the name of the application as the hub holds it, compared after the
removal of spaces at both ends and with the same case. (version 0.6)

#### 6.4.13 What is not a container type

- **The processor and memory use of each container (HOST-018).** A change of K8 (Section 4,
  `containers`), not a work type (R-820). The daemon reads these values itself from the files
  of the control groups of the engine, which each local user can read. That is not the right to use
  Docker (Section 6.4.1): the daemon opens no socket of the engine, starts no command, asks the
  applications program for nothing, and cannot change or inspect a container. The reading does not
  depend on a setting of Section 6.4.2. It covers each container of the engine, also one that
  Section 6.4.3 protects and one that Anima did not install; the daemon sends only numbers and the
  full container ID, and no other text. The hub stores them, shows only the containers of its own
  list, and deletes them with the device.
- **A raw Docker API through the hub or the daemon.** Never: it is the administrator of the machine.
- **The terminal in a container (HOST-024).** Not a work type and not an item: a session of the hub on the stream of
  Section 6.4.14 (version 0.10).
- **A scheduled command in a container.** Not proposed (USE-006, JOB-015).
- **A change of the file of an adopted project.** Not in this version (R-211).

#### 6.4.14 The terminal in a container (version 0.10)

The terminal of HOST-024 is a session of the hub (K4 Section 14). It is never SSH with `docker exec` (R-795,
D1). The path is: the client, the hub (K4 Section 14), the daemon (the leg below), the applications program (its
socket), the engine. The hub never connects to the machine: the daemon opens the leg.

**The leg between the hub and the daemon.** Both routes carry the daemon token and the signature of the key of the
device (Section 15.5); the signature of the WebSocket request is on the method `GET`, the path with the terminal, and
the hash of an empty body. A device with no `confirmed` key gets `401 SIGNATURE_REFUSED` (Section 15.8).

**The long request.** The body is `{ "device": "<device>" }`. The daemon holds it open only while the applications
program answers its probe that "Container terminal" is on. The hub holds it at most 25 seconds and answers `204` when
no opening waits, or `200` with exactly one opening:

```json
{ "terminals": [ {
  "terminal": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e",
  "container": "4f5c1d2e3a4b…64 hexadecimal characters",
  "cols": 120, "rows": 32,
  "operator": "d9dd5386-7be1-484f-bf03-5b253ae3bdd9",
  "tokenKind": "browser",
  "notAfter": "2026-12-10T21:04:30Z",
  "signature": "<base64url of r and s, 64 bytes>"
} ] }
```

- `terminal` is a random UUID that names this opening. `cols` and `rows` are 1 to 1000 (K4 Section 8.4).
  `tokenKind` is `login` or `browser`. `notAfter` is 30 seconds after the hub made the opening. The answer carries
  `Cache-Control: no-store`.
- The daemon asks again at once after an answer, and after 5 seconds after a failure. At most one such request of a
  device is open at once; a second gets `503 UNAVAILABLE`. It has its own request slot and holds no database turn while
  it waits, as `POST /work/v1/commands` (Section 6.5).
- The hub counts a device as up for terminals while it holds this request, and for 35 seconds after the start of the
  last one.

**The WebSocket of the daemon leg.** The daemon opens it first, as soon as it gets the opening, with the subprotocol
`anima-container-terminal-v1`, and gives the opening to the applications program only after the hub answered 101
(SF-480). The hub accepts it only from the device of the opening, only one time for each `terminal`, and only
in the 10 seconds after its answer to the long request (K4 Section 14.3). Else it answers `403` with
`{ "error": "TERMINAL_REFUSED" }` and nothing more, before the upgrade, and the daemon drops the opening and gives it to
no program. The daemon makes no connection to a different address for this leg (MET-020), and listens on no port.

Messages of the daemon leg. Binary messages are the bytes of the terminal, at most 64 KiB each. Text messages are one
JSON object from a closed set, at most 256 bytes, with the rules of K4 Section 8.4:

| Direction | Message | Meaning |
| --- | --- | --- |
| Daemon → hub | `{"type":"ready","user":"<text>"}` | The shell runs (K4 Section 14.2 gives the form of `user`) |
| Daemon → hub | `{"type":"refused","cause":"<cause>"}` | The machine refused the opening; the causes are in the table of checks below |
| Daemon → hub | `{"type":"end","cause":"<cause>"}` | The machine ended the session. `cause` is one of the closed set of "The end" below |
| Hub → daemon | `{"type":"resize","cols":C,"rows":R}` | A new size |
| Hub → daemon | `{"type":"end"}` | The hub ended the session |
| Both | `{"type":"ping"}` | Alive; sent after 5 seconds with nothing sent. 15 seconds of silence ends the session |

The first text message of the daemon is `ready` or `refused`. No binary message comes before `ready`. A message that
is not in the table, over its size, or before its time ends the session with `GATEWAY_ERROR`. Each side keeps a queue
of at most 4 messages in each direction and reads the next message only after the previous one went on.

**The daemon.** After the 101 of the leg, it gives the opening to the applications program on a new connection of the
socket (the frame below), and sends the answer of the program on the leg as `ready` or `refused`. It never changes the
opening. Then it passes bytes and messages between the leg and the socket. It reads no byte and keeps none. When the
connection of the socket closes with no `end`, the daemon sends `{"type":"end","cause":"socket_closed"}` on the leg.

**The frame on the socket (SF-487).** Each message on the connection, until the program answers
`ready`, is one frame: a 32-bit big-endian length, then exactly that many bytes of one UTF-8 JSON object. The request
is the first frame, at most 16 KiB:

```json
{ "origin": "<the hub identity of the pair (Section 6.4.2)>", "device": "<device>",
  "command": { "type": "terminal", "opening": { "terminal": "…", "container": "…", "cols": 120, "rows": 32,
    "operator": "…", "tokenKind": "browser", "notAfter": "…", "signature": "…" } } }
```

`opening` is a JSON object with exactly the members of the opening of the long request, as the hub sent them. The
answer is one frame, at most 512 bytes: `{"outcome":"ready","user":"<text>","shell":"<path>"}` or
`{"outcome":"refused","cause":"<cause>"}`. Each side refuses a member that it does not know, a length of 0 or above its
cap, and bytes that are not one JSON object, and then closes the connection. After a `refused` frame the program
closes the connection. The byte after a `ready` frame is the first byte of the stream below.

**The applications program checks, in this order.** The first check that fails answers
`{ "outcome": "refused", "cause": "<cause>" }`, and the program starts nothing.

| Check | Cause |
| --- | --- |
| The signature, `notAfter` (with the tolerance of Section 15.9) and the `terminal` that it did not see | `signature_refused` |
| "Manage applications" is on and the pair of the hub is the recorded one (Section 6.4.2) | `applications_off` |
| "Container terminal" is on and permits this container | `terminal_off` |
| The engine is one whose processes the program can signal, and its API version is one for which the list of the rights (below) was read | `terminal_not_possible` |
| `container` is 64 lower-case hexadecimal characters, and Section 6.4.3 reaches it | `not_adopted` |
| The container and its project are not in "Protected" | `protected` |
| The container runs | `not_running` |
| The rights of the container (below), unless its name is in "Terminal with more rights" | `more_rights` |
| A shell from the fixed list is in the container (below) | `no_shell` |
| The limits of the machine: 2 live terminals for each container, 4 in all, 6 starts in each minute | `terminal_limit` |

**The rights of the container (SF-408, SF-483, SF-489, SF-477).** The check is a list of what is permitted, as Section
6.4.4 is. From the inspection of the container, the program accepts the container only when each of these is true;
else it refuses it as `more_rights`:

- Each mount is one of: a `tmpfs`; a named volume of the same Compose project, with the driver `local` and no driver
  options; an anonymous volume that the engine made for the container (the label `com.docker.volume.anonymous`), with
  the driver `local` and no driver options (SF-471). The program reads the driver, the options and the
  labels of each volume with the inspect of that volume; a volume with any option (for example `o=bind`, `device` or
  `type`) is refused (SF-490); a bind whose source is exactly `binds/<name>` of the application of the container (Section 6.4.5),
  read-only or not; never a bind of a different application. Each other bind is refused, also a read-only one: a Unix socket accepts a connection through a
  read-only mount.
- `VolumesFrom` is empty.
- `NetworkMode` is the default, `bridge`, `none` or a network of the same Compose project; never `host`, never
  `container:<x>` and never a different named network. Each network in the inspection is `none`, or a network whose
  label `com.docker.compose.project` is the project of the container, whose driver is `bridge` and whose driver options
  are empty (no `gateway_mode` and no other), as Section 6.4.4 permits; the program reads the label, the driver and
  the options with the inspect of that network. The default `bridge` network is permitted only for a container with
  no Compose project (SF-479).
  `PidMode`, `UTSMode`, `UsernsMode` and `CgroupnsMode` are each empty or `private`. `IpcMode` is empty, `private`,
  `shareable` or `none`; never `host` and never `container:<x>`.
- `Privileged` is false. `CapAdd`, `Devices`, `DeviceRequests`, `DeviceCgroupRules` and `Sysctls` are each empty.
- `Runtime` is `runc`, the default runtime of Docker Engine (the program does not ask the engine for its default).
- `SecurityOpt` is empty or holds only `no-new-privileges`, `no-new-privileges:true` or `no-new-privileges=true`.
- `ReadonlyPaths` holds at least `/proc/bus`, `/proc/fs`, `/proc/irq`, `/proc/sys` and `/proc/sysrq-trigger`.
  `MaskedPaths` holds at least `/proc/acpi`, `/proc/asound`, `/proc/kcore`, `/proc/keys`, `/proc/latency_stats`, `/proc/sched_debug`, `/proc/scsi`, `/proc/timer_list`, `/proc/timer_stats` and `/sys/firmware` (the default list of the engine, without `/proc/interrupts` and
  `/sys/devices/virtual/powercap`, which newer engines add and which only give readings). An absent, null or empty
  list is refused: `--security-opt systempaths=unconfined` sends two empty lists and leaves no option in
  `SecurityOpt` (SF-489). These are the paths of the default lists of the engine that keep a root user
  of the container from the root user of the host (for example `/proc/sys/kernel/core_pattern`); a longer list
  passes.
- `Annotations` is absent or empty, and `Cgroup` is empty.
- `Ulimits` is empty, `OomScoreAdj` is 0 or more, and `CgroupParent` is empty (SF-478).

Residuals that the list does not refuse, and that the screen of the setting "Container terminal" shows for each
container that it permits: a container with no limit of processes (`PidsLimit`) or of memory (`Memory`) can use all of
them on the machine from the shell; and a container that keeps `NET_RAW` of the default set of capabilities (most
adopted containers do) lets a root shell send raw packets on its networks (SF-478, SF-479).

The list names each field of `HostConfig` that the program checks. A field of `HostConfig` that the list does not name
is not checked. Thus the program accepts only the engine API versions for which this list was read against each field
of `HostConfig` (it keeps the lowest and the highest such version, and answers `terminal_not_possible` for a different
one), and a new engine API version needs a new read of the list before the program accepts it. The program refuses
the container when it cannot read one of the fields that the list names. A
container whose name is in "Terminal with more rights" skips this check; the screen of that setting shows the first
rule that each such container breaks. The local terminal of the administrator
(`crates/anima-applications/src/control/terminal/inspection.rs`) applies the same rules, with the same lists of paths (the defect branch
`fix/terminal-systempaths` corrects it today); the build
adds the read of the networks to it. A test inspects a
container made with `--security-opt systempaths=unconfined`, one with a `local` volume with `o=bind` and one with
`--ulimit rtprio=99`, and gets `more_rights` for each in the program and in the local terminal; a test of the user
has `00`, `-0` and `0000:0`.

**The exec (SF-409, D3).** The program talks to the engine with its own code, through the real socket that it
resolved at its start (Section 6.4.1), and makes only these calls: inspect the container; inspect a network of the container and inspect a volume of the
container (both for the rights above); ask the state of a path of
the container; create an exec; start an exec; resize an exec; inspect an exec. It does not start the `docker` program
for a terminal.

- The shell is the first of `/bin/bash`, `/bin/ash` and `/bin/sh` that the container has. The program asks the state
  of each path with the call of the engine for it; it starts nothing to find a shell.
- The exec is created with: the command `[<shell>]` and no argument; a TTY; standard input, output and error
  attached; the environment entry `TERM=xterm-256color` and no other; no user, so the shell runs as the user of the
  container; no working folder; not privileged. No value of the opening other than the container and the size reaches
  the engine.
- The detach keys of the exec are eight bytes `0x1E` (`ctrl-^` eight times). Before the program writes input to the
  exec, it ends each run of `0x1E` bytes at seven, across messages, so the engine never sees the sequence. (The build
  checks this against the engine version that the program accepts at its start.)
- `user` of `ready` is the user of the container as the inspection gives it, or `root` when it gives none. A value
  that is not of the form of K4 Section 14.2 is sent as `unknown`. The user is root when it is empty or when its part
  before `:` is `root` or `0` (for example `0:0`, `root:root`, `0:1000`); the screen then says that the shell runs as
  root. The program cannot map a name to its number with the calls above. Only a part before `:` that is one or more
  digits, with no sign, and whose value is not 0 is shown with no note; each other form (a name, `00`, `-0`,
  `0000:0`) shows the note that the shell can run as root (SF-473, SF-484).

**The stream on the socket.** After the `ready` frame, each frame on the connection is a 32-bit big-endian length, then one
byte of kind, then the content. The length counts the byte of kind and the content, and is 1 to 65,537. Kind `0` is
bytes of the terminal (at most 64 KiB). Kind `1` is one JSON object of the daemon leg (at most 256 bytes): `resize`
from the daemon, `end` both ways. A length out of range, an unknown kind, or JSON that is not in the set ends the
session with `protocol_error`; the reader reads exactly the length, never more, and trusts no length beyond the cap.
Each side reads the next frame only after the previous one went on, so a slow peer stops the exec.

**The end (SF-410, SF-413).** The session ends at the first of: the shell exits; the container stops; `end` from the
daemon; the connection of the socket closes; the setting no longer permits it; 12 hours after the start. The program
then inspects the exec. When it still runs, it sends the hang-up signal to each process of the session of the exec
process, waits 5 seconds, and sends the kill signal to each that is left. It identifies the processes by a handle of
each process, not by a number that can be used again. It records each exec in its state file at the start, and at its
own start it ends each exec that the file names.

Residual (SF-486): a process that leaves the session of the exec (with `setsid`, or a program that makes
itself a daemon) stays after the end, also after "Stop" (RA-034). The user of the container could start such a process
before this text too; the terminal gives no right that the shell did not have. The program does not signal each process
of the container, because that would stop the application. The test of the build starts a `setsid` child and records
that it stays.

The causes of an end are a closed set (SF-475). The program sends them in `end` on the socket, and the daemon
sends them on the leg; `socket_closed` comes from the daemon only. The hub maps each to K4 Section 14.5:

| Cause | `endReason` of K4 |
| --- | --- |
| `exited` (the shell exits) | `REMOTE_CLOSED` |
| `container_stopped` | `REMOTE_CLOSED` |
| `limit_seconds` (12 hours) | `REMOTE_CLOSED` |
| `terminal_off` (the setting no longer permits it) | `REFUSED_BY_MACHINE` |
| `protocol_error` (a frame of the socket out of the rules) | `GATEWAY_ERROR` |
| `socket_closed` (the connection of the socket closed with no `end`) | `GATEWAY_ERROR` |

A cause that is not in the table is a message that is not in the table of the leg: the hub ends the session
`GATEWAY_ERROR`.

**The log of the machine (SF-414).** The applications program writes one line to its own log for each opening that it
refuses, each `ready` and each end: the time, `terminal`, the container identifier and name, its project, the user in
the container, the shell, the `operator` and `tokenKind` of the opening (as the hub says them), and the cause. No
byte of the stream, no value of the environment and no text of an error of the engine.

**What it is not.** A container terminal is not a work item and not a log of Section 7. The hub keeps no byte of it.
The holder never holds it, no read of a screen applies to it (THR-160), and no kept scroll-back applies to it. No
setting of the machine for logs applies to it.

#### 6.4.15 Catalogue override admission and apply

The [Catalogue overrides amendment](catalogue-overrides.md#admission-approval-and-worker-recheck)
defines the version 1 `application_admission` and `catalogue_override_apply` work
types for the disposable implementation approved in
[R-856](../docs/rulings.md#r-new-h75overridecontract--catalogue-port-and-environment-overrides).
This amendment supplies the placement, authenticated claim/report, supported
machine profile, one-use file custody, audit and refusal rules for those types.

(Storage places, the storage places amendment, accepted by R-926 (H327 a).) Version 2 of the
[Catalogue overrides amendment](catalogue-overrides.md#version-2-volume-places) adds the
member `storage` of Section 6.4.6 to the admission payload of `application_admission` and to
`catalogue_override_apply`. `catalogue_override_apply` is the one item that gives an application its
first places. The rules of `storage` in Sections 6.4.5, 6.4.6 and 6.4.8 apply to it as to
`application_apply`.

(application channel, R-NEW-channeltext) Before the program stops, starts again, replaces or removes a container of an
application, or puts back its data, it withdraws the channel of that application (Section 6.4.16).

#### 6.4.16 The application channel

Accepted by R-NEW-channeltext (operator, 2027-01-01, CON-001).

The application channel carries one TCP stream from the hub to one application, through the link. The hub names the
application only. No part of the path accepts a port, an address or a path from the hub. No byte goes to the application
before the link has a proof that the stream ends at the container that the program verified (R-835).

**The parts.**

| Part | Runs as | What it does |
| --- | --- | --- |
| The applications program | The administrator, on a system engine | Verifies the container, starts and ends the forwarder, writes the record |
| The forwarder | The user `anima-channel` | Answers the proof and passes the bytes to one loopback port of one container |
| The link | The accepted user of the daemon (Section 6.4.1) | Reads the record, checks the proof, then passes the bytes of the hub |
| The application | The user of its container | Sees a connection from the address of its own container |

**Which application can have a channel.** The program checks each rule before it starts a forwarder. It checks them again at
least each 5 seconds, and withdraws the channel when a rule fails. The first rule that fails gives the reason of the claim
(Section 4). The first five rules are for the machine, and the others are for one application. During a
hold or a start of the forwarder (below) the reason is `not_running`.

| Rule | Reason |
| --- | --- |
| The engine is a system engine (Section 6.4.1) | `user_engine` |
| The identity of the hub in the recorded pair has the form `link:sha256:…` | `not_on_link` |
| "The hub may open applications" is on (Section 6.4.2) | `off` |
| The kernel is Linux 5.8 or later, and the user `anima-channel` obeys the rules below | `setup_incomplete` |
| The API version of the engine is one for which the list of the rights in Section 6.4.14 was read | `engine_not_known` |
| The hub of the recorded pair installed the application (`deployment.json`, below) | `not_from_hub` |
| The final form publishes at most one TCP port, or "Ports for the hub" has an entry for the application | `port_not_named` |
| Exactly one publish rule of the final form has the named port, or the one port, with the protocol `tcp`. Its `target` is `<target>` below | `port_not_published` |
| The port is not one that Section 6.4.2 refuses | `port_refused` |
| One container of that service exists, and it runs | `not_running` |
| The container runs the image digest of the last apply | `image_changed` |
| The container passes the list of the rights of Section 6.4.14. The mounts, `gpus` and `devices` that Section 6.4.4 permits also pass. The list "Terminal with more rights" has no effect here | `more_rights` |
| The network namespace of the container is not the namespace of the host and not the namespace of a different running container | `shared_network` |
| The container has an IPv4 address on a network | `no_address` |
| The forwarder started and is ready | `forwarder_failed` |

- An engine that does not answer for 15 seconds counts as a failed rule, with the reason `forwarder_failed`. A shorter wait
  changes nothing. One look reads the list of containers one time for all channels.
- An application that is not of the recorded pair is not in the claim. So a new hub does not learn what an earlier hub installed.
- An adopted project has no identifier of the hub, so it has no channel (Section 6.4.2).
- A container whose first process starts as root can have a channel. The rights that
  Section 6.4.14 permits do not let such a process leave its network namespace or reach a process of the host.

**The user `anima-channel`.** The install of the applications program makes it on ordinary Linux, and the image makes it on
AnimaOS, where it has a fixed high number. It has no shell, no password, no home folder and no group other than its own. No
unit and no other program of Anima runs as this user.
The program refuses a user with the identifier 0, the accepted user of the daemon, and a user that can connect to the
socket of the engine.

**The start of a forwarder.** There is one forwarder for each running container that has a channel. Its steps are in this
order:

1. The program inspects the container and opens a process handle (pidfd) for its first process. It reads the control group of
   that process and checks that it names the full identifier of the container. It checks that the handle still names a live
   process, then inspects the container again and applies the rules above to this second inspection. Thus a process number
   that the system used again cannot select a different process.
2. The program makes the socket `/run/anima-applications/channels/<launch>.sock` and listens on it. `<launch>` is 128
   random bits in lower-case hexadecimal, new for each start. The program makes the socket in the network namespace of the
   host, so the container does not see its name.
3. The program starts its own program file as the forwarder, with an empty environment. It gives the forwarder the socket,
   the process handle and two pipes, and no other open file. The ends of the pipes that the program keeps close when it
   starts a different program.
4. The forwarder joins the network namespace of the process handle, and no other namespace of the container. It compares the
   namespace with the one that the program checked.
5. The forwarder has one thread and removes its rights in this order. It sets `no_new_privs`, removes each capability from the
   bounding set, clears its groups, and changes its real, effective and saved group and user to `anima-channel`. It clears each
   other set of capabilities and checks that all are empty. It makes itself not dumpable and closes the process handle. Then a
   filter of system calls permits only these: accept; read, write, send and receive on open files; wait; close; `shutdown`;
   `getsockopt`; the change of an open file to non-blocking; the clock; random bytes; memory; the return from a signal; the end;
   and `socket` for TCP on IPv4 only, with `bind` and `connect`. It permits no signal to a different process, no `listen`, no new Unix socket, no start
   of a program, no open of a file, no trace and no change of a namespace. A step that fails ends the forwarder.
6. Only after step 5, the forwarder makes a new Ed25519 key pair in its memory. It gives only the public key to the program.
7. The program checks the process handle again, then writes the public key in the record.

The forwarder reads no byte from a socket before step 7. A step that fails ends the forwarder, and the program removes the
socket.

**The key of the launch.** The private key is only in the memory of the forwarder. It is never in a file, an argument, an
environment, a pipe, a log, the container, the link or the hub. It ends with the forwarder. The next forwarder has a new key.
The record has only the public key, so a program that reads the record cannot make a proof.

**The record.** `/run/anima-applications/channels/record.json` is a file of the identifier 0 and the group of the accepted user, with
mode `0640`. The folder
belongs to the identifier 0 with mode `0711`. Each socket belongs to the accepted user of the daemon with mode `0600`. The
folder is in memory (`/run`), so nothing of it stays after a start of the machine. The program deletes its content before it
verifies the first container. It replaces the record with a rename.

```json
{ "version": 1, "hub": "link:sha256:<64 hexadecimal characters>", "channels": [ {
  "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e",
  "installation": "<64 hexadecimal characters>",
  "deployment": "<64 hexadecimal characters>",
  "container": "<64 hexadecimal characters>",
  "launch": "<32 hexadecimal characters>",
  "port": 3001,
  "key": "<base64url of the public key, 32 bytes>"
} ] }
```

- `installation` is the SHA-256 of the recorded pair of the hub and the device. `deployment` is 32 random bytes that the
  program makes at each apply and each way back. Both are in `files/deployment.json` (Section 6.4.5). `deployment` is never
  computed from the final form or from the environment file, because a hash of them helps a person to guess a password.
- `installation` of `files/deployment.json` names the pair whose apply started the version, or is null. Only an apply that started
  the new version replaces it. A clean-up after a failure and a way back keep it.
- An application from before this version has no such file. The program makes it one time, at the first look or before an apply or
  a way back changes the final form, whichever is first. `installation` is the recorded pair when the time of change of the final
  form is later than the `setOnAt` of "Manage applications" and not in the future. Else it is null, and the reason is
  `not_from_hub` until the next apply. A clock that was set back can make this rule wrong; the next apply corrects it.
- `port` is the published port of the application; no program of this path connects to it.
- The link refuses a record that is not a normal file, that does not belong to the identifier 0, that a group or others can
  write, that is larger than 64 KiB, or that has a member that it does not know. The same rule of owner and right to write
  applies to each folder above it.
- The record names no path. The link makes the path of the socket from `launch`.

**One stream.** Each line ends with a newline and has at most 1,024 bytes. Each side reads a line one byte at a time.

| Step | Who | Line or action |
| --- | --- | --- |
| 1 | Link | Reads the record again. Its `hub` must be the key of the hub that the link uses now. It finds the application, connects to the socket and checks that the socket belongs to the accepted user in a folder of the identifier 0 |
| 2 | Link | `channel1 <nonce> <application>`. `<nonce>` is 32 new random bytes in lower-case hexadecimal |
| 3 | Forwarder | Before it reads: the peer must be the accepted user (`SO_PEERCRED`). After it reads: the nonce must have its form and the application must be its own. Then `proof <signature>`, the base64url of 64 bytes |
| 4 | Link | Checks the signature with `key` of the record over the text below, with the hub that the link uses now. Then `go` |
| 5 | Forwarder | Connects to `127.0.0.1:<target>` in the network namespace of the container, from the own address of the container. Then `open` or `closed` |
| 6 | Both | After `open`, the bytes of the application |

The signature is over this UTF-8 text. Each line ends with one newline:

```
anima-application-channel-1
<nonce>
<hub>
<installation>
<deployment>
<container>
<launch>
<application>
<port>
```

- The limits: 2 seconds from step 1 to step 4, and 3 seconds for step 5. A line that is wrong or late closes the stream.
- **The source address.** The forwarder first binds the connection to the IPv4 address that the container has on its network.
  The program gives it this address from the inspection; with more than one network, it takes the first one by name. The application thus sees a private address, as it does through the
  published port, and not `127.0.0.1`. When the bind fails, the answer is `closed`. The look of
  each 5 seconds compares this address. A different or absent address withdraws the channel, and the program starts a new launch. The forwarder never connects with a loopback
  source, because some applications ask for no sign-in from there.
- The destination is always `127.0.0.1`, because only a process in this namespace can listen there.
- The forwarder has at most 64 streams at a time. Above that it answers `busy` in step 3, and the link says `refused`. The hub
  opens at most 16 for a device, so this limit is for other callers.
- It passes a half close. It resolves no name, and connects to no other port or address.

**The withdrawal.** The program withdraws a channel in this order: it takes the entry out of the record, removes the socket,
and closes the pipe of the forwarder. The forwarder then closes both sides of each stream and ends. The
program ends it by force after 2 seconds, and waits until the process ended. Only then does it do the next step. When the
process does not end in 10 seconds, each step except a `stop` fails with `step_failed` before its first change, and a `stop`
continues.

**The hold.** From the withdrawal until the end of the step, the program starts no forwarder for that application. The end of
the step is the stop, the start of the new version, or the clean-up after a failure. The wait for health is not a part of it.
Two steps can hold one application, and the last one releases it.

It withdraws:

- before each step of a program of Anima that stops, starts again, replaces or removes the container or puts back its data,
  also the migration from Podman;
- when "The hub may open applications" or "Manage applications" goes off, when the port of the application changes, or the pair of the hub changes;
- at once when the process handle shows that the first process of the container ended;
- when it ends itself. The forwarder also ends when the pipe closes with no message, so a fault of the program ends each
  stream.

**A new launch.** After a withdrawal and its hold, the program does all of the checks and the start again when the container runs. No person
acts, also when the restart policy of the engine started the container. It looks for a container that started at least each
5 seconds. Nothing of the earlier launch is used again.

**What this section does not protect.**

- It proves the container, not one process in it. When the application ends and a different process of the same container
  listens on the port, the proof passes.
- It does not protect from the administrator of the machine or from a program that can use Docker. Each can enter the
  container. A container that such a person adds to the network namespace later is found within 5 seconds, not at once.
- The link checks the proof, and the hub trusts the link. A program that runs as the accepted user of the daemon can take the
  place of the link, and then send the hub bytes of its choice for each application. It can also use the socket with no hub.
- The main protection is the folder, which only the identifier 0 can write. The signature also finds an old record, a wrong
  launch and a wrong hub.
- The application sees each stream from a private address. An application that trusts such addresses asks for no sign-in.
  The rule is at the end of this section.
- The filter of the forwarder cannot check the address of a connection. A forwarder that is taken over could reach each address
  that its container can reach, and no more.
- With the switch on, a person who controls the hub reaches each application that the hub installed on the machine, with or without
  a name. Such a person can already install and replace each of them (Section 6.4.6).

**The requests of the link (HMD-048, HM-T12).** One request kind is added:

| Line | From, to | Form |
| --- | --- | --- |
| The dial socket of the hub | Hub → hub link | `application <link address> <application>` |
| The reverse stream | Hub link → computer | `application <application> <id>` |
| The answer of the computer, on a new stream to the open port | Computer → hub link | `<id> ok <port>`, `<id> refused`, `<id> closed`, or `<id> unproven` |
| The answer to each line `here` of the computer, on the reverse stream | Hub link → computer | `here` |
| The answer of the dial socket | Hub link → hub | `ok <port>` and then the bytes, or one word: `refused`, `closed`, `unproven`, `not_connected`, `timeout`, `bad_request` |

- `<application>` is a UUID of 36 lower-case characters. Each other value is refused.
- `<port>` is the port of the record. It selects nothing. The hub compares it with the port of the route (K3, `routes`).
- `refused`: no entry in the record, a record that the link refuses, no connection to the socket, or `busy`. `closed`: the application
  does not listen. `unproven`: the proof is wrong, is late or does not come. The cause goes to the log of the machine, with no
  nonce and no proof.
- The link gives its answer only after step 5 of Section 6.4.16. The time for the full answer is less than the 10 seconds
  that the hub link waits.
- The link never changes an `application` request to an `open` request, and the hub never asks for the port after a failure.
- `ok` with no port is refused for an `application` request, and `ok <port>` is refused for each other request.
- An older computer does not answer the line, and the hub link then says `timeout`. An older hub link says `bad_request`.
- The link closes each of these streams within 5 seconds after it finds that it lost the reverse stream. A computer that has
  such a stream and gets no line `here` for 45 seconds counts the reverse stream as lost. So a loss with no error ends these
  streams at most 65 seconds later. No byte can pass during such a loss. An older computer ignores the line. An older hub link
  does not send it, and never asks for an application.
- A device that is a phone answers `refused`. Its other requests do not change.

**Applications that trust local addresses (R-802).** R-802 stays, with one change: for this path, its item 3 is read with the own address of the container in place of the gateway
address, because the forwarder uses that address. So the machine test shows that a request from there gets the sign-in. Until the test passes, the hub refuses a public route to an entry with the mark. The review of a private route to
such an entry says that each device on the network of Anima can open it with no sign-in.

### 6.5 Agent threads (TH30)

**Accepted by R-460, 2026-11-25.** This section specifies the exceptions and additions to Sections 2 to 7 and 11 for `agent_thread`. It applies before W7 only to devices the operator owns alone (R-186). K8 Sections 2, 4.1 and 4.2 govern device authentication and publication observations. The accepted K1 additions are [the TH30 schema amendment](agent-threads.graphql). The [TH30 owner](../docs/proposals/agent-threads.md#642-th30-accepted-contract-and-acceptance-cases) keeps the acceptance cases.

**A. The start is one K10 item.**

- The new work type `agent_thread` has the new kind `person`: the program runs as the user of the daemon, with the files and logins of the person, and no isolation (R-292, OD-THR12). A daemon lists `agent_thread` in `types` and `person` in `kinds` only while the switch "Threads may start here" (TH33) is on. The claim gains the member `threads` (`on` or `off`; absent is `off`). The local thread switch must be on for a start. USE-004 governs other job types. A thread launch requires the thread switch and the folder checks.
- **K10 Sections 2 to 5, narrow claim exception.** When `threads:on` and a slot is free, claim every ten seconds even with `switch:off` and `applications:off`. In that combination only `agent_thread` and the advertised model exceptions of K11 Section 3 are eligible (OD-C29, R-474). With no free slot advertise the current targets on the same cadence and dispatch nothing for threads. All three switches off keeps the startup/hourly cadence and 204. For a mixed claim, use this priority (OD-C29, R-474): container stops, other container work in its existing order, `model_drain`, `server_stop`, `model_unload`, other eligible model work oldest first, then the oldest eligible build, runner job or thread launch. Apply the distinct K11 model lease limits even when there are no free job slots. A hub WORK_OFF block (manual or cooldown) prevents new model hand-out and thread dispatch authorization. For thread-capable claims return 204 or an otherwise eligible container operation under its existing rules. Do not count thread refusals against the five-job threshold. Order the block against the durable authorization below; a block after authorization can precede physical process start. If dispatch may already have occurred, reconcile; a job block cannot terminate the local thread. Currently authenticated evidence, command-result retries and receipt reconciliation remain available under WORK_OFF. Credential refusal still ends authenticated delivery. No new prompt is released under the work block; exact stops and answers to existing live approvals retain the checks in part C.
- **Offers on the authenticated claim.** `threadTargets` replaces the whole previous offer for the authenticated device on its single-operator hub (OD-2, D-9). Each row is `{project, folder, program}` for one canonical permitted folder and one locally supported K8 program (`claude_code` or `codex`). Use the publisher's actual `shared_repository` check and enabled, readable usage-sharing settings. Require transcript sharing for an offer for this write flow so the operator can review its live requests; this adds no condition to existing TH21 summary-only reads. Exclude Grok, disabled sharing, unresolved folders and AIS-008 exclusions. Send only complete pairs that fit the 8 KiB claim. Omission, an empty list, switch-off or credential revocation clears the offer. A snapshot expires 30 seconds after hub receipt unless refreshed. Expose only fresh pairs for an eligible device; do not combine separate lists of folders and programs. Recheck the selected pair at enqueue, claim and locally immediately before dispatch, including current sharing settings. Return `target_unavailable` on failure. The initial requested mode follows THR-033; the separate owner ceiling limits it.
- The hub returns the following `parameters` in the claimed `agent_thread` item: `{ "launch": "<UUID>", "account": "d9dd5386-7be1-484f-bf03-5b253ae3bdd9", "program": "claude_code", "folder": "/home/p/src/app", "access": "ask" }`. `program` is from a fixed list in the daemon. `folder` is an absolute path. `access` is from the fixed list of THR-033; the runner uses the lower of `access` and the ceiling that the person set at the machine. When the owner has set no ceiling, the ceiling is Full access (OD-THR89, R-459). An explicit owner-set ceiling still applies, and a lower requested access level stays lower. The item has no `repository`, no `secrets` and no text of a prompt. The first prompt is a command (part C).
- **Local models on a node (CH23).** A person can set `localModel` on a new node start with `access` set to `local_ask`. Both fields belong to the retry fingerprint. The ID starts with `@ollama/`, `@lmstudio/` or `@local/<port>/` and has at most 255 ASCII bytes including the prefix. The model name starts with an alphanumeric character and uses only letters, digits and `._:/-`. The hub stores the pair and sends `local_model` with `access` set to `ask` on the claim. Older claim producers retain the unknown `local_ask` access value. Older daemons reject the unknown `local_model` field. A supervised resume must match the saved route. A bot must start a fresh session on a specific node that accepts unattended work. Neither path grants tool approval. Only the selected computer can authorize a custom port and retrieve its optional credential. The holder binds the selected computer’s loopback runtime and checks tool support before project data reaches the model. A failed route never uses vendor inference.
- **Sharing installed model IDs (CH23).** The device owner can turn sharing on or off with `anima-daemon threads share-models on|off`. The hub returns names in `agentThreadLocalModels` while the target offer is fresh. Sharing is off by default. The optional `threadModels` list uses the remaining bytes of the 8 KiB claim and holds at most 128 IDs. Omitting it from the next thread offer clears the list. A signed-in person can use `anima agents remote local-models <device>` or enter an ID manually. API keys cannot list these models.
- **Sessions (R-770).** The `parameters` of an `agent_thread` item gain two optional members. The hub sends each only when it is set; a daemon that does not know them refuses the item with `member_unknown`.
  - `session`: the identifier of a session in its program, 1 to 64 bytes of `[0-9A-Za-z_-]` (as K8 Section 13.1). Present only for a start that continues an imported session (`continues` of K1 `startAgentSession`). The daemon checks, at the claim and again before the start: the program has a session with this identifier in the list that the daemon reports (K8 Section 13.1); the working folder of that session, made real, is `folder`, below a folder of the list of "Threads may start here" and not excluded by AIS-008. Else it refuses with `session_unknown` (Section 5). The runner continues that session in the program (Claude Code: resume by identifier; Codex: resume of the thread). Task TH209 measures each program.
  - `unattended`: `true` for a start by an API key or by a request that declares an AI agent (OD-THR150 B). Then the daemon also needs the switch "takes work" (USE-004) on, as for the run of a bot (OD-THR133), and refuses with `switch_off` when it is off. The hub also refuses at admission when the last claim of the device said `switch: off`.
- `parameters.account` is the operator of the identity of the request (`access.operators.id`) for each token of the Write tier: the operator who owns the API key, or the person (R-770). Part B does not change otherwise. A start on the hub (K1 `startAgentSession` with `device` null) makes no K10 item (TH204, TH210).
- `limits` has its five members; `seconds` is 120, each other member is 0 (as for kind `host`).
- The holder reports `claimed → preparing` (the checks) `→ running` (the program started) `→ finishing → done`, the last three at once when the runner has the thread. K10 Section 7 governs the launch attempt. Part B governs recovery when the outcome of process creation is unknown.
- The daemon checks at the claim and again before the start of the program (THR-129): the switch; the program; the folder, made real (links and `..` resolved), below a folder of the list and not excluded by AIS-008. It refuses with `threads_off` (the switch "Threads may start here" is off; `switch_off` stays for USE-004), `program_not_permitted` or `folder_not_permitted`, and writes a refusal line (THR-044). These three causes are added to the table of K10 Section 5. **Exception to K10 Section 5, as for container types:** the hub does not put a refused or failed `agent_thread` item back in the queue and gives it to no different machine, because the person chose the machine. A proven refusal before dispatch is final. Part B applies when dispatch may already have occurred.
- Kind `person` `result`: the four members of K10 Section 7, each `cleanup` member `none`, and one new member `thread`: a non-nil UUID, the runner ID of the new thread, present exactly when `outcome` is `succeeded`. A missing or malformed `thread` is `400 MALFORMED`. The item then ends; the thread lives on the runner and the slot is free. The process of the agent is not held by a lease.
- Before it reports `done`, the daemon makes an immediate K8 push with the summary of the new thread (K8 Section 4).
- The holder serializes cancellation and dispatch against the same durable reservation. Report a launch stopped or expired before dispatch only with evidence that dispatch was prevented. After a possible dispatch, reconcile the holder outcome. Credential refusal ends the K10 attempt and prevents further remote work on that credential. It does not stop an already-running local thread. A remote stop of that thread requires authenticated contact and the command path.

**B. The launch request and its result.**

- A client sends `startAgentThread(input: { launch, device, project, folder, program, access, prompt })` (a new root field of K1, with its `anima` command; no MCP tool, because it starts a program, Section 7 of the CLI plan). `launch` is a UUID that the client makes once for one press of "Start" and keeps for each retry.
- On refusal the runner immediately checks the durable reservation for evidence. A busy journal uses the bounded lock retry. A failed evidence submission may repeat once after two seconds with the same outcome and current enrollment. Periodic recovery still checks closed reservations. This never repeats program creation.
- The hub returns fixed recovery guidance with the original refusal code. An unavailable target prompts a refresh without identifying a private folder. Unknown receipts require a lookup by the same ID. Conflicting IDs require checking the previous action. Device and provider error text stays out of these messages.
- At admission the hub obtains the non-nil operator UUID (`access.operators.id`) from the authenticated person's `Identity`. This is the only source of `parameters.account`. A daemon request cannot assert it, and neither the daemon token nor session origin supplies it. In one transaction the hub reserves the launch for this account, creates one item for the chosen device, and reserves one stable `firstCommand` ID and one ordinary prompt slot in the same transaction. Both the mutation and `agentThreadLaunch` return `launch, state, cause, thread, firstCommand`; query `agentThreadCommand(firstCommand)` for the prompt outcome. Check existing idempotency records before capacity. At most 31 prompts (including held first prompts) and 32 total outstanding commands per device. If either bound would be exceeded, reject the entire new start without creating a launch, command or work item. Identical retries return the existing launch. Different input on that ID gives `LAUNCH_CONFLICT`. Retry identity must outlive every permitted retry. Apply the retry rules in the operating rules at the end of this section. A delivery timeout alone cannot authorize a fresh launch.
- **Reserve and authorize.** The holder verifies that the claimed parameters include a non-nil UUID for `account`. Before any process start it durably reserves one runner UUID for the launch and saves that account unchanged in the original reservation. Missing, malformed or nil account prevents dispatch. Recovery and exact retries use the saved account. The authenticated daemon sends `POST /work/v1/thread-dispatch` (4 KiB) with `{device,launch,work,attempt,runner}`. Serialize authorization and both WORK_OFF causes under the same device lock. Under that lock verify the original account, device, claim, matching runner reservation asserted by that authenticated daemon, active lease, deadline and eligible pair. A block that wins records a terminal denial for that request (`403 WORK_OFF`); the holder closes its reserved intent without starting. Authorization that wins commits a single opaque `authorization` ID keyed by the launch and original tuple. Persist the grant ID, issuance time and immutable absolute hub expiry `validUntil` in that decision. Use the earliest of ten seconds from issuance, the lease end at issuance and the launch deadline. Persist the hub clock generation and issuance sample for the elapsed bound with the grant. Only one grant is possible for this launch. A K10 report can renew the lease (Section 7, 90 seconds from an accepted report); it cannot renew the grant. Bind the ID to the authenticated original tuple and keep it out of logs.
- **Hub grant response.** On issuance and each exact-tuple retry with current device authentication, read the original decision under the same lock. A conflicting tuple gives `409 LAUNCH_CONFLICT`. At response calculation, `remainingMs` is a nonnegative integer in milliseconds: round the remaining duration down, bounded by the original `validUntil`, original grant lifetime still left on the hub's continuous elapsed clock, live lease and launch deadline. Never recompute expiry from retry time. If the attempt is final, the lease or deadline is no longer live, the remaining duration rounds to zero, or the hub cannot establish the original elapsed-clock bound after a discontinuity, return reconciliation-only `409 NOT_HOLDER`. For this dispatch refusal the K8-style JSON body is exactly `{"error":"NOT_HOLDER","authorization":"<original issued UUID>"}` after issuance, or `{"error":"NOT_HOLDER"}` when no grant was issued. Omit both `validUntil` and `remainingMs`. This also applies when only the grant expired and the lease is live. An otherwise valid retry returns `200 {authorization,validUntil,remainingMs}` for that same grant, even if WORK_OFF was set later.
- **Holder dispatch bound.** Immediately before asking for authorization, the holder samples a continuous monotonic elapsed clock at `t0`. If the daemon performs HTTP on its behalf, take `t0` before that IPC request. Associate the sample with this individual exchange and accept its matching response once. At the serialized reserved-to-dispatching transition require all three: the original grant still live, the K10 lease still live under Section 7, and all immediate local guards passing. To check the grant use `elapsedUpperMs(t0,now) < remainingMs`. Use a conservative upper bound on elapsed time relative to the grant clock, including sample resolution and relative rate uncertainty over this short interval, then round up to whole milliseconds. Equality means expired. Charging the full request and response delay to the grant gives a conservative local bound. `validUntil` is a hub timestamp for reconciliation; comparing it with holder wall time or starting the timer on response receipt cannot authorize dispatch.
- Use the same continuous clock domain for both holder samples. Its elapsed bound must include sleep, suspension and scheduling delays. An implementation whose clock pauses on suspend must reliably invalidate the exchange on suspension or disable remote dispatch on that path. A backwards sample, uncertain clock continuity or inability to bound elapsed time invalidates the response. Discard samples and cached permission on process restart, machine reboot or clock-generation change. A still-reserved holder may start a fresh timed exchange for the exact tuple, subject to the same original expiry; an expired grant stays reconciliation-only. The grant ID in durable state is never sufficient permission to start.
- **Single effect.** Persist the original grant ID and dispatch marker on the reservation before the OS call. Check the elapsed bound again after persistence, immediately before issuing that call; if it is exhausted, issue no OS call. Retain the conservative evidence rules for a marked reservation. After loss of the reply recover the original decision only. A crash with a dispatch marker permits evidence recovery, never redispatch. An already-running local thread continues after grant expiry, disconnection or revocation. Add the dispatch route and refusal codes to K10 Sections 2, 6, 7 and 11 and the permitted K8 requests.
- `agentThreadLaunch(launch)` returns `state`, `cause` and the TH21 hub thread ID when bound. A queued item is `queued`; work before dispatch is `claimed`. A lost claim response, lease expiry, credential refusal or crash with a possible dispatch yields `reconciling` until the holder proves the outcome. Confirmed creation gives `started` with a separate binding status described below. Report `refused`, `failed`, `stopped` or `expired` as a final launch outcome only on evidence of that outcome. The K10 attempt may already be final while its launch is reconciling.
- K10 Section 7 exception for `agent_thread` only: `POST /work/v1/thread-launch-evidence` accepts a bounded 4 KiB body `{ "device": "<device>", "launch": "<UUID>", "work": "<work ID>", "attempt": 1, "outcome": "created" | "not_created", "thread": "<reserved runner UUID>", "cause": null }`. `thread` is required only for `created`; for `not_created` it is absent and `cause` is one fixed code: `refused`, `failed`, `stopped` or `expired`. It records proven creation or proven prevention of dispatch from the original durable holder reservation, not a new work report. Authenticate with a currently valid daemon credential for the original selected device and owning account; an old refused credential cannot submit evidence. Verify the retained original claim and its account, device, launch, work and attempt, even if that attempt is now final. Missing retained claim evidence cannot confer authority. Reject an unknown original binding with `404 LAUNCH_UNKNOWN`, a conflicting runner or binding with `409 LAUNCH_CONFLICT`, and malformed input with `400 MALFORMED`; existing authentication refusals remain unchanged. For `not_created`, the holder must have durably closed its reservation before any dispatch marker was committed, serialized with dispatch; missing process evidence or a dispatching reservation never proves non-creation. In one transaction save the first matching evidence. Creation runs the same summary join used by a timely result. Proven non-creation sets the launch to the named final outcome, releases no prompt and grants no thread authority. Conflicting outcomes are `409 LAUNCH_CONFLICT`; duplicate matching non-creation reports return the same final launch outcome. Identical retries return 200 with the existing launch state and bound hub ID, if present. Timely results and this route share one uniqueness constraint. Never reopen or renew the final attempt, alter its recorded result, assign a new attempt, or dispatch a process through this route. The launch may resolve separately while the attempt stays final. K10's ordinary report route retains `409 NOT_HOLDER`; for `agent_thread`, that refusal ends attempt reporting but does not kill an already-started local thread. Add this evidence route and its fixed refusal codes to K10 Sections 2 and 11 and the permitted K8 daemon requests. It carries no prompt or session content. It remains subject to the documented pre-W7 device-token trust limit.
- The hub verifies the holder outcome reported through the authenticated daemon against the owning account, selected device, launch and its K10 attempt. A successful result names the runner ID reserved by the holder. Join it to the TH21 summary for that authenticated device and runner ID. The join uses the persisted publication verdict below and still requires creation evidence and an open control binding. A duplicate returns the same hub thread ID. Reject conflicting bindings. Clocks on the device and hub need no comparison. A summary alone remains ingestion only. Before the join, keep the first prompt out of every poll and refuse subsequent command admission. Once bound, the first prompt becomes eligible subject to the ordinary command checks and its original deadline. On a proven pre-dispatch refusal or failure close the never-delivered prompt with the launch cause and release its slot.

- **Publication deadline.** Persist `D = admittedAt + 10 minutes` at hub admission. Both K8 ingestion paths persist the immutable hub observation time `firstPublishedAt` of the first committed summary for the authenticated device and runner UUID. Use the hub database clock sampled after acquiring the device/runner lock in the transaction that first accepts the row. Rollback leaves no observation. Duplicates, higher summary revisions, device timestamps and the later arrival of holder evidence cannot move it. Reserve a fresh runner ID: acquiring dispatch authorization also locks the device/runner key and refuses a pre-existing TH21 row as a binding conflict. Both locks use the same device-first order. Do not backdate observations for legacy rows. Serialize the deadline decision, evidence join and publication under the same key. Deadline evaluations use the persisted time, on every read or join as well as in the sweep. A blocked transaction must read committed observations and sample current time after taking the lock.
- Publication is timely exactly when `firstPublishedAt < D` for the reserved runner. At or after D, persist the publication verdict (`timely` or `timed_out`) even if creation evidence is missing. Before a runner reservation is known no grant has been issued; close a never-authorized launch when proof rules permit. For an issued grant the hub already has its runner ID. For created evidence require the same tuple and runner as the committed authorization; the original attempt can already be final. Creation evidence and timely publication in either order give `bound` unless withdrawn. Timely publication alone awaits creation evidence and grants no actions. Late creation after a timely summary can bind the thread for subsequent actions; it cannot release an expired first prompt. A missing, late or exactly-at-D summary gives terminal `unavailable/publication_timeout` once D passes, independent of sweep order. Late evidence can establish a local start but cannot reverse that verdict. An explicit withdrawal independently closes control. Never assign a new claim at or after D.
- Track the first prompt separately. In the transaction that first marks delivery, require hub time strictly before D and a bound launch. At or after D an undelivered prompt becomes expired, even if the summary was timely. An earlier delivery still follows its receipt through reconciliation. The daemon reports post-dispatch sharing withdrawal through the authenticated launch-evidence route as an idempotent publication update (`publication: withdrawn` with the original launch and runner binding). For a withdrawal, send outcome created, the reserved runner ID and publication withdrawn on the original authenticated evidence shape. Extending matching creation evidence with withdrawal is monotone; a duplicate or older created-only report cannot undo it. Withdrawal closes remote admission with `unavailable/sharing_withdrawn` and refuses the held prompt. Retain the local process and report its actual creation. Late summary or retry cannot reopen a closed binding or replay the first prompt. If withdrawal races a delivery, the holder checks publication again before consuming the command. A K8 summary from either the metrics batch or the transcript upload can supply the TH21 row; neither can substitute for holder creation evidence.

**C. Commands of an open thread (THR-026).**

- The two command-delivery routes follow. `POST /work/v1/commands`, body limit 8 KiB: `{ "device": "…" }`. It is a long poll: the hub answers at once when a command waits for this device, else after at most 25 seconds with 204. The answer is `{ "commands": [ … ] }`, at most 256 KiB, `Cache-Control: no-store`. It holds no database turn of K8 Section 6 while it waits; it has its own request slot (a device has at most one claim and one command poll in progress) and does not count toward the limit of pushes and renewals. The daemon sets a timeout longer than 25 seconds on this poll alone so an idle poll can receive the 204. Other HTTP requests keep their existing timeouts. The daemon asks again at once after an answer, after 5 seconds after an error, and with the backoff of K8 Section 6 after a 429 or 5xx. It polls only while `threads` is `on` or a thread that the hub drove is open on the runner. The routes and their refusal codes are added to the tables of K10 Sections 2 and 11.
- Part D defines the delivered command envelope and its payload. Each command names a confirmed launch on the authenticated device. A command for a desk start gets `thread_unknown`.
- Deliver only commands for a confirmed binding. The hub may redeliver until it durably records a result. Before handing a command to the program, the holder durably reserves its ID with the exact binding and action. Serialize duplicate deliveries. Persist a dispatch marker before the handoff. On retry, return the saved outcome. If a crash left the handoff uncertain, reconcile with the original request or keep it unresolved without repeating the effect.
- Keep the receipt across restarts until the hub has durably closed delivery for that ID and every earlier delivery has been consumed or invalidated. A successful result response proves the hub recorded the result, but cannot recall an in-flight copy. Until both conditions can be proved, preserve the receipt. At capacity suspend admission of new work and continue reconciliation. A count or elapsed time alone never permits eviction. the operating rules at the end of this section specifies admission and stop ordering.

- `POST /work/v1/command-result`, body limit 4 KiB: `{ "id": "…", "outcome": "recorded" | "refused", "cause": … }`. Causes: `thread_unknown`, `thread_ended`, `threads_off`, `folder_not_permitted`, `request_unknown`, `request_resolved`, `request_expired`, `busy` (a turn runs and the program takes no prompt now). The hub accepts a result only for an ID that it gave to that device (else `404 COMMAND_UNKNOWN`), keeps the first result of an ID, and answers each later one with 200 and no change.
- Expiry can close a never-delivered command. Mark delivery durably before returning its body. A delivered command stays pending reconciliation until its result arrives. Apply the admission bound in the operating rules at the end of this section.
- Carry the owning operator account and its authorized device, launch, runner thread and exact live request from admission through consumption. The authenticated hub checks the operator login and current ownership before release. The daemon accepts commands only on authenticated contact for its device. At consumption the holder compares the account, device, launch and runner thread with its durable record of the authenticated launch. For an answer it also checks the current process and the still-open request before handoff. Serialize answers with local answers and closure of that request. Record the first valid answer only. A later distinct answer gets `request_resolved`; a stale or mismatched request cannot affect a replacement.
- With "Threads may start here" off, refuse new starts and prompts, including a queued prompt awaiting consumption. Preserve the person's local running-turn stop setting. A queued or new answer, including an allow, may resolve an existing live approval under the checks above (OD-THR90 B). A stop remains eligible on authenticated contact. A disconnected or revoked device continues its already-started threads locally. With W0 pending, the local port of the link cannot carry a command poll (K10 Section 2).

- **The end of a tree** (R-999, WKS-058). A claim gains the optional member `treeStops` (boolean): this daemon can end a thread with each thread below it. Absent is `false`, and the hub keeps the last one with the offer of the threads. It does not depend on the switch "Threads may start here". To such a daemon the hub sends the command `stop_tree` for a launch that the person stopped with its workstream, in place of the ordinary `stop`. It never sends it to a different daemon, because an older one refuses a command that it does not know. The hub keeps the end of the tree until the daemon answers for it, with a new command identifier each time that one expires or gets no answer for one minute: after 10 seconds, then after twice that time, up to 85 minutes. When a later claim has no `treeStops`, the hub holds the command back and gives the ordinary `stop`. It names no process and needs no live control offer: the thread of the launch can have ended before. The holder checks that the launch is its own, that the sharing is not withdrawn and that the folder is still permitted; else it refuses with `thread_unknown` or `folder_not_permitted`. After `folder_not_permitted` the hub gives the command again later, because the person can permit the folder again. After each other refusal the hub gives the ordinary `stop`, does not ask for the end of that tree again, and names the threads below that work in `notStoppedThreadIds`. The holder ends the thread and each thread below it, also when the thread has no live control offer at that moment, and drops the starts of children that wait. It sends `recorded` only when each of them ended. When one did not, it sends no result, so that the hub gives the command again. An ordinary `stop` keeps the threads below, as before.
- **Standing stop** (R-999, WKS-054 to WKS-056). The hub can keep a stop for a launch that it made for a workstream. It has no end time, and the 10 minutes of a command do not apply to it. A launch that no computer claimed is refused with `target_unavailable`. A claimed launch with no grant is denied with `target_unavailable`, and a grant is not given a second time. For each other launch the hub queues the ordinary command `stop` with the target `end` when a live control offer names a process. It does this at a command poll of the device, so a computer that was off gets the stop when it is back. When that command expires or is refused, the hub queues a new one for the process of the live offer after 10 seconds, then after twice that time, up to 320 seconds. A delivered stop of such a launch that has no result after 60 seconds is closed as `expired`, and a new one with a new ID follows: this is the one exception to the rule that a delivered command waits for its result, and it is safe because the end of a process that ended does nothing. The hub delivers a stop that was not delivered yet before one that was. A thread with a standing stop gets no prompt: a waiting one closes with `cancelled_by_stop`, a new one is refused with `thread_ended`, and its run has no tools of a lead. The standing stop is over when the holder records the end or answers `thread_ended`, when the summary of the thread is `stopped`, when the launch ended with no thread, or when the sharing or the device is taken away. Then the binding is closed, so a person who starts the thread again at the computer keeps it. Two limits stay. When the program ended and the person started the thread again while the computer had no connection, the hub did not see the end, and the standing stop can end the new program. When the first summary came after the publication deadline, the hub has no control of the thread and sends no ordinary `stop`: `stopWorkstream` names it in `notStoppedThreadIds`. For each `stop` with the target `end`, also an ordinary one, the answer `thread_ended` closes the binding.

**D. The client calls, access, ownership and audit.**

Part D defines the fields on the wire. The notation below describes JSON objects, arrays and tagged alternatives. K1 uses these same field names in typed GraphQL objects and input objects. For a tagged input, only the fields of its selected kind are valid. IDs below are opaque strings except the UUIDs named in parts A and B. Revisions are positive integers up to 2^53 − 1.

```text
Target = {kind:"interrupt", process, turn} | {kind:"end", process}
Rule = {selector, label}
Question = {key, text, choices:[{id,label}], many:boolean, freeText:boolean}
Request = {kind:"approval", id, subject, details, decisions:[Decision], rules:[Rule]}
        | {kind:"question", id, subject, questions:[Question]}
Decision = "allow_once" | "allow_session" | "decline"
Value = {kind:"choice", id} | {kind:"free_text", text}
Answer = {kind:"approval", decision:"allow_once"|"decline"}
       | {kind:"approval", decision:"allow_session", selector}
       | {kind:"question", answers:[{key, values:[Value]}]}
Offer = {process, revision, actions:[Action], stopTargets:[Target], requests:[Request]}
Action = "prompt" | "answer" | "stop"
ControlUpload = {device, launch, runner, offer:Offer}
ControlView = {thread, offer:Offer|null}
Payload = {kind:"prompt", prompt}
        | {kind:"answer", process, revision, request, answer:Answer}
        | {kind:"stop", target:Target}
        | {kind:"stop_tree"}
Delivered = {id, account, device, launch, thread, payload:Payload}
```

`Delivered.account` is copied by the hub from the original admitted launch. At every delivery, including replay after restart, the holder requires it to equal the immutable `parameters.account` in its original reservation before acting or returning a receipt. `Delivered.thread` is the reserved runner UUID. `ControlView.thread` and K1 command input `thread` are the TH21 hub ID. The hub resolves the one confirmed binding and copies the admitted payload to K10 without translating selectors, IDs, free text or targets. `details` is the complete review text supplied by the adapter; omit the answer action if required information cannot be represented. A process ID denotes one holder-observed process lifetime. A selector denotes one original vendor rule within that process/request/revision. Each choice ID is unique within its question at that revision. Resolve IDs against the still-live holder offer; never construct a provider rule from a label or from client text.

| Person-only K1 operation | Input | Result |
| --- | --- | --- |
| `agentThreadStartTargets` | none | list of `{device,project,folder,program,expiresAt}` |
| `startAgentThread` | `input:{launch,device,project,folder,program,access,prompt}` | `LaunchReceipt` |
| `agentThreadLaunch` | `launch` | `LaunchReceipt` |
| `agentThreadControl` | `thread` | `ControlView` |
| `sendAgentThreadPrompt` | `input:{command,thread,prompt}` | `CommandReceipt` |
| `answerAgentThreadRequest` | `input:{command,thread,process,revision,request,answer:Answer}` | `CommandReceipt` |
| `stopAgentThread` | `input:{command,thread,target:Target}` | `CommandReceipt` |
| `agentThreadCommand` | `command` | `CommandReceipt` |

`LaunchReceipt = {launch,state,cause,thread,binding,firstCommand}`. `thread` is null until bound, and `binding` is waiting, bound or unavailable. `CommandReceipt = {command,state,cause}`; states are waiting, delivered, recorded, refused, expired or retired. Causes are fixed codes or null. Part B governs idempotency. A foreign thread returns `THREAD_NOT_FOUND`. A readable desk start or missing/expired live offer returns `offer:null` for control. Reauthorize on every read, mutation and direct reopen.

`POST /work/v1/thread-control` takes `ControlUpload` authenticated as the bound device (64 KiB; 204 on acceptance). Use one persisted revision sequence per launch, including across process replacement. Higher revision replaces the complete offer. Equal revision and identical canonical content refresh the offer. Equal revision with different content gives `409 CONTROL_REVISION_CONFLICT`, retains the prior content and does not refresh expiry. Older revision is ignored (204, no refresh). Refresh live offers every ten seconds; they expire after 30 seconds, on withdrawal or on loss of binding. Reject invalid bindings and omit unsupported or oversized requests. A stale answer cannot act on a newer offer. At admission and consumption require the same live process/request/revision, an offered decision, the exact selector when required and no extra selector. For questions require each offered key exactly once, one value for single-select and one or more distinct values for multi-select. A choice must match an offered ID; free text requires explicit `freeText:true`. Cap answer content at 64 KiB. A malformed or substituted answer gets `invalid_answer` without provider handoff. Map validated values to the adapter's original representation only at the holder. Redact answer contents like prompts.

- **Cancelled or retired commands.** A stop that wins before handoff closes each affected prompt with `outcome:refused, cause:cancelled_by_stop` and its original command ID. Keep a content-free keyed fingerprint of canonical semantic input with retired launch and command IDs. An identical retry gets the retired receipt (including `firstCommand` on a launch); different input for that ID still gets `LAUNCH_CONFLICT` or `COMMAND_CONFLICT` before any capacity check. Retain fingerprint key versions for the lifetime of their records.
- **CLI and MCP coverage (CMD-030).** Provide CLI reads `targets`, `launch-result`, `command-result` and `control` for the four new K1 reads, plus `start`, `prompt`, `answer` and `stop` for the four mutations. All eight use a person login. Exclude targets and control from MCP (local folder offers and live request/approval data); exclude launch and command receipts from MCP (private operator-action lookups). Exclude start, prompt and stop as session control, and answer as a trust decision or provider input. Preserve existing TH21 API-key access to metadata and person-token access to snapshots and entries. A direct reopen by ID repeats server authorization.

- Only an operator login of the account that owns the device can call the four mutations. An API key cannot (THR-029, INT-003). A device that is not of the account gets `DEVICE_NOT_FOUND`, the same as a device that does not exist.
- **Fresh mutation rate (R-468).** Each hub schema instance keeps three initially full buckets for the authenticated operator. Start and prompt share 40 tokens and refill one per second. Answer has 16 tokens and stop has 8. Each of these two independent buckets refills one token every 250 ms. Refill stops at the bucket's capacity and uses the ordinary process monotonic clock. Suspension may delay refill. Restarting the process or recreating its schema resets the buckets.
- Look up the operator's intent ID first, including retired receipts. An exact semantic retry returns its receipt without spending a token. Changed input for a recorded ID gives the existing launch or command conflict. For a fresh authenticated intent spend one token before target and capacity checks, even if those checks later refuse it. An empty bucket gives `RATE_LIMITED` and admits no intent. The caller can retry that same ID after refill. The separate per-device limits of 32 outstanding commands and 31 prompts still apply. Retry lookups and their database locks remain unthrottled by these buckets. Offer payload storage still needs its own bounds.
- The hub writes one audit event for each launch, each command and each result: the actor, the device, the hub thread ID (or the launch), the action, the outcome and its cause. It holds no prompt text and no transcript (THR-044, LOG-007). GraphQL request logs, traces and error reports remove `prompt` of these mutations; an error response never repeats one.
- The text of a prompt is kept in the hub only until the daemon reports its result or it expires; then the hub deletes it.
- Threat: a thief of a daemon token can poll, read the prompts that wait for that device, and send false results and summaries for it. R-292 accepted trust in the hub, not a stolen device token. W7 (a device key that signs each request, Section 15) closes it; R-460 accepts this residual risk on operator-owned devices until step 1 of Section 15.11 is built.

**Complete control exchange.** The following JSON uses short aliases for UUIDs. Both deliveries carry the example account from the claim in part A. The two examples are independent calls against the same unchanged offer.
Daemon upload and person control response, respectively:
```json
{"device":"D","launch":"L","runner":"R","offer":{"process":"p1","revision":7,"actions":["answer"],"stopTargets":[],"requests":[{"kind":"approval","id":"r1","subject":"Run checks","details":"Run the project checks","decisions":["allow_session"],"rules":[{"selector":"s1","label":"Project checks"}]},{"kind":"question","id":"r2","subject":"Select targets","questions":[{"key":"k1","text":"Which targets?","choices":[{"id":"c1","label":"Desktop"}],"many":true,"freeText":true}]}]}}
```
```json
{"thread":"H","offer":{"process":"p1","revision":7,"actions":["answer"],"stopTargets":[],"requests":[{"kind":"approval","id":"r1","subject":"Run checks","details":"Run the project checks","decisions":["allow_session"],"rules":[{"selector":"s1","label":"Project checks"}]},{"kind":"question","id":"r2","subject":"Select targets","questions":[{"key":"k1","text":"Which targets?","choices":[{"id":"c1","label":"Desktop"}],"many":true,"freeText":true}]}]}}
```
K1 mutation variables, K10 delivery and K1 result lookup after consumption:
```json
{"input":{"command":"C1","thread":"H","process":"p1","revision":7,"request":"r1","answer":{"kind":"approval","decision":"allow_session","selector":"s1"}}}
```
```json
{"commands":[{"id":"C1","account":"d9dd5386-7be1-484f-bf03-5b253ae3bdd9","device":"D","launch":"L","thread":"R","payload":{"kind":"answer","process":"p1","revision":7,"request":"r1","answer":{"kind":"approval","decision":"allow_session","selector":"s1"}}}]}
```
```json
{"command":"C1","state":"recorded","cause":null}
```
K1 mutation variables, K10 delivery and K1 result lookup after consumption:
```json
{"input":{"command":"C2","thread":"H","process":"p1","revision":7,"request":"r2","answer":{"kind":"question","answers":[{"key":"k1","values":[{"kind":"choice","id":"c1"},{"kind":"free_text","text":"Tablet"}]}]}}}
```
```json
{"commands":[{"id":"C2","account":"d9dd5386-7be1-484f-bf03-5b253ae3bdd9","device":"D","launch":"L","thread":"R","payload":{"kind":"answer","process":"p1","revision":7,"request":"r2","answer":{"kind":"question","answers":[{"key":"k1","values":[{"kind":"choice","id":"c1"},{"kind":"free_text","text":"Tablet"}]}]}}}]}
```
```json
{"command":"C2","state":"recorded","cause":null}
```

**Operating rules for consumption and retry**

- **Access at consumption.** Apply the lower of the original launch grant, current owner ceiling and actual running mode to remote prompts and positive answers. If the adapter cannot enforce that bound, return `access_changed` without handoff and leave a live request available locally. A local mode change cannot silently increase remote authority. Switch-off alone still permits a queued allow for the exact live approval. Declines and exact stops remain eligible.
- **Stop target and order.** Carry either the observed turn ID and process binding (interrupt) or the observed process binding (end). Before provider acknowledgement, keep interrupt unavailable until there is a turn identity. Refuse a stale target with `target_stale` and leave its successor alone. A validated stop takes priority over queued prompts for its target. Cancel each affected, undispatched prompt with its own receipt. Hold new prompts behind the stop until it resolves. After interrupt the person may submit a fresh prompt. After process end the binding stays closed. A stop receipt does not prove OS exit.
- **Thread switch.** Check the dedicated thread switch and permitted folder list for starts independently of USE-004. Continue authenticated receipt reconciliation after switch-off. Preserve the local running-turn setting and offline continuation.
- **Retry and storage.** Start with version 2's proposed 32 outstanding commands per device, with at most 31 ordinary prompts to leave room for control. At capacity refuse fresh admission with `COMMANDS_FULL` before creating an intent. Identical retries and reconciliation still proceed. Expire an undelivered command after ten minutes. Never expire an uncertain effect. Keep terminal retry records without content. Once delivery is provably closed, a compact retired ID returns `retired` on a later client retry and cannot create a new effect. While its namespace still accepts requests, retain that ID. At the configured storage budget apply backpressure and measure actual receipt sizes. Evicting an old record solely by age would permit duplicate execution.
- **Questions.** Reuse the runner's key/choice pairs and validation in `crates/agent-threads/src/drive/request.rs`. Accept exactly one of an approval decision and structured question answers, for the exact live request and process. Limit encoded answers to 64 KiB before admission. Reject a mismatched form with `invalid_answer`. Apply prompt redaction and deletion rules to answer content. Refuse an ordinary follow-up presented as a question answer.

**E. The tools of the lead of a workstream (WKS-014, WKS-015, WKS-049 to WKS-053; tasks WK4 and WK5; R-985, R-989).**

- **The start.** The `parameters` of an `agent_thread` item gain the optional member `tools`, with the one value `"workstream"`. The hub sends it only for the run of a bot that it started as the lead of a workstream. A daemon that does not know the member refuses the item with `member_unknown`; one that knows it refuses a different value in the same way. The daemon gives the tools to Claude Code, and to Codex only in a version for which the tools of a tree are proved. For a different version it refuses the item with `program_not_permitted`: a lead never starts with no tools.
- **The offer.** A claim gains the optional member `leadTools` (boolean): this daemon can give a run the tools. Absent is `false`. The hub keeps the last one with the offer of the threads and starts no lead on a computer that did not send `true`.
- **A lead with no workstream.** When the workstream of a launch is gone before a computer claimed it, the hub ends the launch and answers the claim with 204. The launch never starts as an ordinary run. The same applies to the agent of a piece that the person deleted, dropped or paused before the claim.
- **On the computer.** The program gets an adapter and a credential of its one thread, as for the tools of a tree (THR-127): in a file of mode 0600, never in an argument or the environment, and revoked when the thread ends. It gets no token of Anima and no address of the hub. The daemon sends a call on and does not read it. It writes no name, argument or answer to a log (LOG-007).
- **The route.** `POST /work/v1/thread-tools`, with the token and the signature of the other routes of this section. The request has at most 64 KiB and the answer at most 1 MiB, `Cache-Control: no-store`. A device has at most 8 calls in progress.

```text
Request = {device, thread, list:true} | {device, thread, call:{name, arguments}}
Answer  = {tools:[Tool]} | {content:string, refused:boolean}
```

- `thread` is the reserved runner UUID of part B. An unknown member, both kinds or neither is `400 MALFORMED`. `Tool` is a tool of MCP: `name`, `description`, `inputSchema` and `annotations`.
- `404 THREAD_UNKNOWN`, with no difference between the causes, for: a thread of a different device; a thread that is not the open run of a bot; a run that the hub did not start for a workstream; a bot that is not the lead of that workstream now.
- `429 RATE_LIMITED` after 60 calls of one run in one minute. A list counts as a call.
- **No request names a workstream.** The hub finds it from the run. It checks each call against the workstream as it is then, and writes the change and its audit entry in one transaction. The actor of the entry is the bot, with the kind AGENT, and the entry holds no text (LOG-007).
- **The person comes first.** A call of a lead does not change the `revision` of the workstream, so it cannot make a pause or a change of the person stale. The hub reads the launch again after it has the lock of the workstream: a call that waited while the person withdrew the sharing or removed the device gets `404 THREAD_UNKNOWN` and changes nothing. A call that is already past this check when the token of the daemon is revoked can still finish.
- `refused: true` is an answer that the program reads: the tool does not exist, an argument does not fit, or the workstream does not permit the call. `content` then says why in fixed words. It never repeats a value of the call.
- A call that makes a piece or a question has a `key` of the run. A repeat with the same key gives the thing that exists and changes nothing, so the daemon can send a call again when it got no answer. The other calls that change something give the same result when they are repeated.
- `anima_workstream_start_piece` takes `key`, `piece` and the optional `needs`, one of `macos` and `linux`. The hub selects the computer and the folder, and starts an unattended thread with no tools of a lead. The request cannot name a computer, a folder, a program or a mode. The call and its launch are written before the launch is queued, so a repeat never makes a second agent.
- The credential is not a wall (WKS-021): a different process of the same user can read it while the run works (R-874).

#### Native prompt files and Code check-in (TH232)

A daemon able to receive files sends `x-anima-native-files: 1` on its authenticated
`POST /work/v1/commands` poll. Only this capability allows a response up to 17 MiB
for a prompt with files. Ordinary commands retain the 256 KiB limit. A signed-in
person can query `agentThreadConnection(device)` for the last authenticated poll,
file capability and freshness. Freshness requires an unexpired enrollment and a
poll in the past 75 seconds. The hub coalesces unchanged check-ins for five seconds.
Replacement clears the previous observation. A missing observation is unknown.

A person stages a UUID batch through `uploadAgentThreadPart` with zero-based part
numbers and a fixed total. Each part carries name, MIME type, byte size, offset
and standard base64 bytes. The limit is 32 parts of up to 384 KiB each, with 128
parts per account. Exact retries share one slot. The hub seals parts for the
account, batch, part and total. Unclaimed parts expire after 20 minutes.
A start or follow-up prompt can supply the batch UUID as `files`. Admission
binds the complete batch to one command and sets expiry to 24 hours. Clearing
the command payload erases its parts. Expired rows are swept separately.

Only after the existing command checks succeed may the hub return the ordered
`parts` alongside `payload` to the enrolled runner. The runner imports them
under the destination thread after receipt admission. A recent incompatible
poll blocks submission. Incompatible or incomplete delivery must never cause
a text-only prompt. API keys cannot stage files, attach them or query check-ins.
The managed workspace route has separate upload and receipt rules.

### 6.6 Device lease work (TH133)

R-749 accepts the [K10 device work amendment](../docs/research/agent-threads/th133-device-contract-candidate.md#k10-work-items).
The existing work queue dispatches `device_prepare` and `device_reclaim` to eligible
same-account nodes that explicitly advertise the type. The lease, generation, and
work attempt fence progress and completion. The work does not take a build slot.

## 7. Report, log and stop

For the agent thread work type, apply the [Section 6.5 amendments](#65-agent-threads-th30).

The holder reports at least each 15 seconds while it holds an item, and at once at each change of state (BLD-005, BLD-010).

`Report`:

```json
{
  "id": "0192f6aa-…",
  "attempt": 1,
  "state": "running",
  "log": { "from": 20480, "text": "…at most 64 KiB…" },
  "result": null
}
```

`Reported`:

```json
{ "lease": { "until": "2026-11-18T10:03:00Z" }, "stop": null }
```

States, and the changes that the hub permits:

```text
claimed ─► preparing ─► running ─► finishing ─► done
   │           │           │           │
   │           └───────────┴───────────┴──► failed
   │           └───────────┴───────────┴──► stopped
   └──► refused
```

- `preparing`: the machine makes the isolation and gets the program or the checkout. `running`: the job runs. `finishing`: the job ended and the machine deletes each thing (for a container type: the paragraph at the end of this section). `done`, `failed`, `stopped` and `refused` are final.
- Each report extends the lease to 90 seconds from the report (BLD-005). The hub refuses a report of a device that is not the holder, of a different attempt, of a final item, and of a change that the diagram does not permit: `409 NOT_HOLDER`.
- `result` is present exactly with a final state. Its members are fixed codes and numbers, never text from the job:

```json
{ "outcome": "succeeded", "cause": null, "seconds": 412, "cleanup": { "isolation": "deleted", "checkout": "deleted", "secrets": "deleted", "keychain": "none" } }
```

  `outcome` is `succeeded`, `failed`, `idle`, `stopped` or `refused`. `cause` is a code of Section 5, or one of `step_failed`, `limit_seconds`, `limit_memory`, `limit_disk`, `program_mismatch` (the SHA-256 of the runner program), `secret_failed`, `isolation_failed`, `orphan`. The hub reads a cause that it does not know as `failed`. Each member of `cleanup` is `deleted`, `failed` or `none`.

Log:

- `log.text` is the next part of the log of the item, and `log.from` is the count of bytes before it. The hub drops a part whose `from` is not the end of what it holds, and answers with success; the daemon then sends from the end that the next `Reported` gives. (`Reported` has the optional member `logEnd` for this.)
- For a `build`, the log is the output of the steps of the recipe (BLD-048). For a `runner`, the log holds only the lines of the daemon: prepare, start, the end code of the runner program, clean-up. GitHub holds the log of the workflow (PRO-047).
- The daemon removes from each line the daemon token, each secret of the item and each value that matches the patterns of the redaction crate, before it sends the line. The hub applies its redaction again before it stores a line (BLD-049, LOG-007). The hub keeps at most the last 2 MiB of the log of an item.
- A log line is text from a job. It is data, never an instruction: each reader gives it in a named field with a length limit (MCP-008). The daemon, and then the hub, remove each control character other than the line end and the tab, and each character that changes the direction of text; they cut a line at 4,096 bytes; and a part never ends inside one character. An MCP tool gives a log only with the mark of text that is not trusted (SF-010).
- The removal of secrets from a log is a best effort. A job that has a secret can write it in a form that no pattern finds. The control is that a job of code that is not trusted gets no secret (Section 6.1, `origin`), not the redaction (SF-010).

Stop:

- The hub tells a stop only in `Reported`: `"stop": { "reason": "operator" }`. The reasons are `operator`, `runners_off` (PRO-046), `update` (a rollout needs the machine, ROL-028), `superseded` and `expired`. Thus a stop reaches a machine in at most 15 seconds.
- The machine then ends the job: it asks the job to end, waits at most 10 seconds, ends each process of the isolation, deletes each thing (Section 9), and reports `stopped` with the result.
- `409 NOT_HOLDER` to a report is also a stop, with no later report: the machine ends the job and deletes each thing.
- When the machine cannot reach the hub (SF-005): a `build` ends when the time of the lease, 90 seconds, has passed on the clock of the machine with no report that the hub accepted. The clock is one that does not go back. The hub gives the item to a second machine only after that time, so two machines never run one `build`. A `runner` continues: the hub makes no second attempt of a `runner` item, and GitHub gave the job to this runner only. It ends when the hub was not reached for `limits.orphanSeconds`. In each case the daemon keeps at most 2 MiB of log, deletes each thing at the end, and reports `failed` with the cause `orphan` when the hub answers again.
- `401 TOKEN_REFUSED`, `403 WRONG_DEVICE` and `403 WORK_OFF` to a report end the job at once, for each type of job (for a container type: the paragraph at the end of this section): the machine is no longer permitted to hold it (SF-005).
- The hub ends an attempt that is not final when `limits.seconds` and 5 minutes have passed since its claim, with the stop reason `expired`. An attempt can thus not hold an item with no end by its reports (SF-011).

The lease:

- When a lease ends with no report, the hub ends the attempt (BLD-006) (for a container type: the paragraph at the end of this section). For a `build`, the item goes back to the queue with its attempts plus 1; after 3 attempts it is `failed` with the reason "machine stopped 3 times". The placement prefers a different machine (USE-007).
- For a `runner`, the hub removes the registration of that runner at GitHub and makes no second attempt of the item: a JIT configuration is for one use. Warm mode makes a new item (PRO-042).
- A result counts only from the holder of the current attempt.

**Container types (version 0.4).** *Log.* "For a container type other than `container_follow`, the log of the item holds
only lines of the applications program: the step, a fixed code, and the digest of each image. It
holds no output of the Docker program and no text of a file."

*Amendment R-819 (2026-12-04): the output of a failed apply.* For `application_apply`, the log
holds two forms of line and no other; the hub refuses each other line with `MALFORMED`:

- `application_apply step=<code>`, with one code of the fixed list `fetch_files`, `stage`, `pull_and_start`,
  `check_health`.
- `application_apply output: <text>`: a line of the end of the output of the Docker commands of an apply that
  failed (the last pull, or the last command of the plan). The applications program sends at most 40 lines and
  4 KiB, once, in the local message `Output`, just before its `Failed`. Before the text leaves the applications
  program, each value of the environment file of the item with 4 characters or more becomes `[hidden]`, with and
  without its quotes; the program removes the escape sequences of the terminal and each control character, and
  cuts a line at 400 bytes. The daemon removes each control character and each character that changes the
  direction of text, applies the redaction crate, cuts the line at 400 bytes, and adds the prefix. The hub
  cleans and redacts each line again when it stores it and when it gives it (LOG-007).
- (Storage places, the storage places amendment, accepted by R-926 (H327 a).) Before the text
  leaves the applications program, each recorded real path of a storage place becomes
  `place:<name>`, and the real path of the folder of the media place becomes `place:media`, as the
  values of the environment file become `[hidden]`. Thus a line names `place:hdd/<application>/volumes/<volume>`,
  never the path above the place. The program replaces a path only where it is a whole part of the
  text: the character before it is not a letter, a digit, `-`, `_`, `.` or `/`, or the text starts
  there; and the character after it is `/`, or is not a letter, a digit, `-`, `_` or `.`, or the text
  ends. It replaces the longest recorded path first. Thus `/mnt/hdd` does not change `/mnt/hdd2` or
  `/srv/mnt/hdd`.

The removal is a best effort, as for each log of this section: a value in a different form (encoded, split, or
shorter than 4 characters) is not found. Only a person token reads the log of an `application_apply`: the field
`ApplicationApplyRequest.log` and the field `log` of `job(id)` give nothing to an API key or a builder token
(D-23). Every other container type keeps the rule of the paragraph above. An applications program of an earlier
version sends no `Output`; a daemon of an earlier version reads an `Output` as a reply that it does not know and
ends the item `failed` with the cause `orphan`, which an apply that failed shows in place of its cause.

*The end of a container item.* - The hub makes no second attempt of a container item. The operator asks again.
- When the lease of a container item ends with no report, the hub does not give the item to a
  different machine and shows "Waiting for the machine". The hub ends the attempt when
  `limits.seconds` and 5 minutes have passed since the claim, as for a job (SF-011); the item is
  then final, `failed`, with the cause `orphan`. `limits.seconds` is at most 1,800 for
  `application_apply` and `adopted_apply`, 600 for `application_remove`, `application_back` and
  `docker_prune`, 120 for `container_action`, and 900 for `container_follow`. Version 0.6: an
  `application_back` with `data` true has at most 1,800; the copy of the data is part of the 1,800
  seconds of `application_apply`. The screen tells the operator, before an update and before a way
  back with data, that a large volume can take more than this time, and that the item then ends
  with no change.
- A container item that no machine claimed 10 minutes after it was made is final, `failed`, with
  the cause `orphan`.
- The states of a container item are those of the diagram. `finishing` is the wait for health of
  `application_apply`, `adopted_apply` and `application_back`; each other container type goes
  through `finishing` at once. `WORK_OFF` ends jobs only: it does not end a container item that
  the same machine holds.
- When a claim of the machine does not name the item in `holds`, the hub ends the attempt and the
  item is final, `failed`, with the cause `orphan`. It does not go back to the queue.
- `409 NOT_HOLDER`, `401 TOKEN_REFUSED`, `403 WRONG_DEVICE`, a stop and `expired`: the applications
  program finishes the one command that runs, starts no later step, and writes what it did to the
  log of the machine. It does not undo a start. After a stop the machine reports `stopped` when
  that command has ended. `container_follow` ends at once.
- When the machine cannot reach the hub, a container item finishes the step that it started and
  reports when the hub answers again. The hub can have ended the attempt in that time
  (`limits.seconds` and 5 minutes); the report then gets `409 NOT_HOLDER`, and the machine writes
  the end to its own log only.
- `WORK_OFF` has two causes (Section 11). The switch of the operator in the hub: the hub gives the
  machine no job and no container item other than `container_action` with `stop`. The hour after 5
  refused or lost items: the hub gives the machine no job for that hour and gives container items
  as usual; the count of 5 counts jobs only. In each case the hub does not answer `403 WORK_OFF`
  to a claim whose `applications` is `on`: it answers 204, or an item that this rule permits. The
  hub does not answer `WORK_OFF` to a report of a container item. A machine that gets
  `403 WORK_OFF` to such a report from an older hub ends the item as for `409 NOT_HOLDER`.
- `result` of an item of the kind `host` has the four members of Section 7 and, for some types,
  one member more. `outcome`, `cause` and `seconds` are as for a job. Each of the four members of
  `cleanup` is `none`. The hub checks each member of `result` of the kind `host`: a code that is not in the list of its member is stored as `unknown`; a member that this section does not name is dropped; `service` is null or a whole number from 0 to 31; each count and each number of bytes is a whole number from 0 to 2^53, else `400 MALFORMED`. Thus neither a code nor a number carries text from a file.

  `application_apply` and `adopted_apply` add `health`, one of `healthy`, `unhealthy`, `no_check`,
  `not_waited`:

  ```json
  { "outcome": "succeeded", "cause": null, "seconds": 48, "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" }, "health": "healthy" }
  ```

  A refusal of a file adds `rule`, a fixed code of Section 6.4.4, and `service`, the position of
  the service in the file as a whole number from 0, or null for a rule of the top level:

  ```json
  { "outcome": "failed", "cause": "file_not_permitted", "seconds": 1, "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" }, "rule": "key_not_permitted", "service": 2 }
  ```

  The codes of `rule` are: `key_not_permitted`, `value_not_permitted`, `variable_not_permitted`,
  `name_not_permitted`, `too_large`, `yaml_not_permitted`, `image_not_permitted`,
  `port_not_permitted`, `mount_not_permitted`, `label_not_permitted`, `limit_not_permitted`.
  (Storage places, the storage places amendment, accepted by R-926 (H327 a).) Also
  `storage_volume` and `media_target` (Section 6.4.6), each with `service` null for `storage_volume`
  and the position of the service for `media_target`.

  `application_back` adds `health` and `dataNotRestored`, a truth value:

  ```json
  { "outcome": "succeeded", "cause": null, "seconds": 20, "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" }, "health": "no_check", "dataNotRestored": true }
  ```

  Version 0.6: `application_apply` adds `copied`, a truth value, true only when a new copy of the
  data replaced the old one (Section 6.4.6). `application_back` adds `dataRestored`, a truth value,
  true only when each folder of the copy was copied back (Section 6.4.9). The hub reads a missing
  member as false.

  `application_remove` and `docker_prune` add `removed`: for each of `containers`, `images`,
  `networks` and `volumes` that the item named, the count and the bytes that the engine says it
  freed, each a whole number:

  ```json
  { "outcome": "succeeded", "cause": null, "seconds": 3, "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" }, "removed": { "containers": { "count": 2, "bytes": 0 }, "images": { "count": 1, "bytes": 470400000 } } }
  ```

  (Storage places, the storage places amendment, accepted by R-926 (H327 a).) A program of this
  version adds to `removed` of each `application_remove` with `volumes` true the member `keptFolders`:
  `{ "count": <the folders in a place that the walk kept>, "bytes": 0 }` (Section 6.4.8). A count of 0
  means that the removal deleted each folder of the application in its places, or that the
  application has no `storage.json` (for example after a first apply that the program cleaned). An
  older program sends no member, and has no places.

  Under R-849, a measurement-capable applications program
  reports a volume count only after an authorized removal with `volumes` true,
  and only on a reviewed, directly listening rootful Linux system Docker
  engine. Keep one verified Unix connection for a complete bounded snapshot
  of the project's exact named volumes, and one post-removal read restricted
  to those prior names. Both reads and the existing removal use the same
  protected socket and exact engine worker lifetime. A name present after
  removal counts as present regardless of its labels. Count only prior names
  absent from the complete post-removal result. Zero is a measured count,
  and bytes remain zero without an engine measurement. Unsupported engines,
  socket activation, lost connection or worker identity, incomplete data,
  ambiguity or exhausted time leave `removed.volumes` absent while preserving
  the completed removal and its other results. There is no retry on a new
  connection. The Hub discards a volume result when the original item did
  not authorize volume removal. Existing workers' counts remain reported
  counts without provenance. This is an observation of Docker names at
  read time; bind contents and physical erasure are outside its scope.

  `container_action` and `container_follow` add no member.
- `limits` of a container item has the five members of Section 4, so that a daemon that knows
  the form does not refuse it. `seconds` has the meaning and the maximum of this paragraph.
  `idleSeconds`, `memoryBytes`, `diskBytes` and `orphanSeconds` have no meaning for the kind `host`:
  the hub sends 0 for each, and the machine ignores them. The placement does not compare
  `free.memoryBytes` and `free.diskBytes` with them for the kind `host`.

**The adopted list (version 0.9).** The machine reports which Compose projects the owner adopted
at the machine (Section 6.4.7), so that the screen of the hub can mark them and show their recorded
paths before an `adopted_apply` (R-823). The report goes in the claim (Section 4), because a
claim is the one message that a machine sends when it holds no item.

- `Claim` gains the optional member `adopted`:

  ```json
  "adopted": { "complete": true, "projects": [ { "name": "tracks", "folder": "/srv/tracks", "files": ["/srv/tracks/compose.yaml"] } ] }
  ```

- The applications program gives the list to the daemon on its socket, from its settings (Section
  6.4.2). It gives each adopted project that passes each check of the hub in this list, with its
  recorded folder and its recorded files, in the order of the names. It leaves out each other
  project, and each project that does not fit in 64 KiB of the member as UTF-8 JSON as sent; it
  then sets `complete` to false. The list holds no other value of the settings, no text of a file
  and no value of a variable (SF-497, SF-496).
- The daemon asks the applications program for the list at most once in each minute, and compares
  it with the list that it last sent (SF-492). It sends `adopted` only in a claim whose
  `applications` is `on`: in the first such claim after the daemon starts, in the first claim after
  the list changed, and at least once in each hour. It sends it again in each next claim until the
  hub answered 200 or 204 to a claim with it. When the hub answers 400 or 413 to a claim with
  `adopted`, the daemon sends its next claims without the member, and sends it again only after
  the list changed or an hour passed (SF-497). The other claims have no member `adopted`.
- The hub checks the member: `complete` is a truth value; at most 256 projects; each `name` has the
  form of a Compose project name (1 to 63 characters of `a` to `z`, `0` to `9`, `-` and `_`, the
  first a letter or a digit) and does not start with `anima-`; no name is there two times;
  `folder` and each of 1 to 16 `files` start with `/`, are at most 1,024 bytes of UTF-8, and have
  no character of the Unicode classes Cc, Cf, Zl or Zp; no other member. Else the hub answers
  `400 MALFORMED`, keeps the list that it had, and gives no item to that claim.
- The hub replaces the list of the device with the list of each claim that it accepts with the
  member, and writes it only when it is different from the stored list (SF-494). It
  deletes the list of the device at a claim whose `applications` is `off`, except a model claim or a runner claim while
  the offer of container work stands (Section 4), and when the device is removed.
- The list is text from the machine. Each reader gives it as data in named fields, never as an
  instruction (MCP-008). An MCP tool gives a path only with the mark of text that is not trusted
  (SF-010, SF-493). A path can show the name of an account of the machine to each reader
  of K1; the screen gives the paths only on the page of the project. The hub uses the list only to mark a project on the screen and to show its
  recorded paths. It does not use the list to decide whether it makes an `adopted_apply` item, and
  it never sends the list back to a machine: the applications program decides from its own
  settings (Section 6.4.7) and refuses a project that is not adopted (`not_adopted`). A program
  that has the daemon token can send a false list (R-236); that changes only what the screen
  shows.
- A project is "adopted" on the screen when it is in the list; "not adopted" when it is not in the
  list and `complete` is true; "not known" when it is not in the list and `complete` is false, or
  when the device sent no list (SF-498).

## 8. A secret for one job

A secret reaches a machine only through this route, for one item, to its holder (JOB-010, PRO-012).

Request:

```json
{ "id": "0192f6aa-…", "attempt": 1, "purpose": "jit_config" }
```

`Secret`:

```json
{ "value": "…", "expiresAt": "2026-11-18T11:00:00Z" }
```

| Purpose | Work type | What it is | Life |
| --- | --- | --- | --- |
| `jit_config` | `runner` | The JIT configuration of one runner (PRO-040) | One use |
| `repository_token` | `build` | A token of the forge for that one repository, with read access to its content only (PRO-034, fact F26) | 1 hour at most |
| `project_secret` | `build` | One secret of the project that the recipe names (PRO-012, JOB-010). Only for an item whose `origin` is `default_branch`, or with the exception of PRO-030 (SF-009) | The item |

- The purposes are a fixed list. The signing identity of a Mac for one job is not in the list of this version: task W2 designs it, and it is added with a ruling.
- The hub gives a secret only when each of these is true: the device is the holder; the attempt is the current one; the state is `preparing` or `running`; `secrets` of the item names the purpose; the operator named the device for the project of the item (Section 3, SF-006); and the secret was not given for this attempt. Each other request is `409 SECRET_REFUSED`, with no word on which test failed.
- One purpose is given one time for one attempt. If the answer is lost, the attempt fails with the cause `secret_failed`, and a new attempt gets a new secret.
- When an attempt ends, the hub makes each secret of it useless where it can: it removes the registration of a `jit_config` (Section 6.2) and revokes the `repository_token` at the forge (SF-008).
- The hub writes each release of a secret to the audit log: the item, the project, the device, the purpose and the time, never the value (JOB-010, LOG-005).
- The hub keeps no secret of this route in the database as plain text and in no log (PRO-040, LOG-007). The answer has `Cache-Control: no-store`. The Rust types that hold a value implement neither `Debug`, `Display` nor `Clone`, and wipe on drop (as K8 Section 2).
- The machine asks for a secret only after the isolation exists, directly before the step that needs it. It gives the value to that step only. It writes the value to no file outside the isolation, to no log and to no command line that a different user of the machine can read. It deletes the value when the step has it, and each copy inside the isolation goes with the isolation.
- An MCP tool, a command and a query never return a value of this route (MCP-004).

**Container types (version 0.4).** *Two new purposes.* | Purpose | Work type | What it is | Life |
| --- | --- | --- | --- |
| `compose_file` | `application_apply` | The Compose file of the application, at most 256 KiB as the hub holds it | The application |
| `environment_file` | `application_apply` | The environment file of the application, at most 64 KiB: the one source of the variables of the Compose file, and a secret of the operator (HOST-022) | The application |

"Each test of this section applies to the two purposes: the holder, the current attempt, the
state, the purpose that the item names, and one time for one attempt. The rule 'the operator
named the device for the project' is, for them, 'the device is the one machine of the
application'. The rules 'no file outside the isolation' and 'deletes the value when the step has
it' do not apply to them: the applications program keeps the two files in the folder of the
application (Section 6.4.5) for the life of the application, and `application_remove` deletes them.
The rule 'asks for a secret only after the isolation exists' does not apply to the kind `host`.
The rule that no MCP tool, command or query returns a value of this route applies to
`environment_file` only: the editor shows the Compose file. Until the key of the device exists
(task W7, Section 15), a person with the daemon token of a machine can claim its items and get its environment
file, on each machine, also on one that the operator does not own alone; the operator accepts this
(R-231). The values of an
environment file can also be read by each user of the machine who can use the engine."

## 9. Clean-up

- When an item ends, in each final state, the machine deletes the isolation, the checkout, the work folder, the runner program copy and its configuration, the secrets and, on a Mac, the keychain of the job (PRO-023, PRO-029, PRO-039).
- The machine does the same at the start of the daemon for each item that a stop of the daemon or of the machine left.
- The result says what was deleted (`cleanup`). If one thing cannot be deleted, the machine sets itself `unclean`, claims no item (for a container type: the paragraph at the end of this section), and says so in each claim. Only a clean-up that succeeds, or the operator at the machine, sets it back.
- The machine keeps its own log of the work that it took. It writes the entry of an item before the state `preparing`, and it also writes each item that it refused: the id, the type, the kind, the project, the repository, the commit and the recipe or the version and the SHA-256 of the runner program, the purposes of the secrets, the times and the outcome. It holds no secret. The log is outside the isolation; a job and the build user cannot write it, and the hub cannot delete it (SF-012).
- A job that makes the clean-up fail takes its machine out of work until the owner acts. With a warm runner on a public repository, one pull request from a fork can do that for each machine. The operator accepts this (R-187, 2026-11-18: "A: accept"): a machine that is not clean must not take the next job. The controls are the isolation of task W2 and the approval rule of GitHub (F18) (SF-013).

**Container types (version 0.4).** "The machine deletes each secret at the end of an item, except the two purposes of
a container type (Section 8). An item of the kind `host` has no isolation to delete and never
makes a machine `unclean`. For a container type the entry of the log of the machine has: the type;
the container identifier and the action; the application or the project; `fileSha256`,
`environmentSha256` and the SHA-256 of the final form; `pull`, `keep`, `volumes`, `images`, `what`;
the code of a refusal; the digest of each image that was started; the counts of what was removed.
For `container_follow`: the container and the time, never a line. On a system engine the
applications program writes this log where the daemon and the hub cannot change it. On an engine
of a user the log is a file of that user: a program of that user, also the daemon, can change it."

## 10. What the hub records

- Each item, each attempt with its device, each stop with its reason and each final state is in the audit log (LOG-005) with the actor kind: `User` for an act of the operator, `Hub` for the hub, `Agent` for a call through an API key (LOG-012).
- Each release of a secret is in the audit log (Section 8).
- Each refusal of a route is in the event log with its code and the device, never with the token, at most once a minute for each device (as K8 Section 6).

## 11. Refusals

For the agent thread work type, apply the [Section 6.5 amendments](#65-agent-threads-th30).

The body of each refusal is `{ "error": "<CODE>" }` and nothing else.

| Status | Code | When | Daemon does |
| --- | --- | --- | --- |
| 400 | `MALFORMED` | The body is not valid by this contract | Logs the code; for a report, sends the state again without the log part |
| 401 | `TOKEN_REFUSED` | As K8 Section 6 | As K8. To a report: ends the job at once (Section 7). For a container item: the paragraph at the end of Section 7 |
| 403 | `WRONG_DEVICE` | `device` is not the device of the token | As `TOKEN_REFUSED` |
| 403 | `WORK_OFF` | The operator set this device off for work in the hub (USE-004), or the device refused or lost 5 items in 1 hour and the hub gives it none for 1 hour (SF-011). To a claim whose `applications` is `on` the hub answers 204 or an item in place of this code (Section 7) | Ends each item that it holds; claims again in 1 hour |
| 401 | `SIGNATURE_REFUSED` | Section 15.6 (version 0.7): the signature of the key of the device is missing or not valid, or the device has no `confirmed` key (Section 15.8) | Section 15.6 |
| 409 | `NOT_HOLDER` | Section 7 | Ends the job, deletes each thing, sends no later report of that attempt. For a container item: the paragraph at the end of Section 7 |
| 409 | `SECRET_REFUSED` | Section 8 | Fails the attempt with `secret_failed` |
| 413 | `TOO_LARGE` | The body exceeds its limit | Sends a smaller log part |
| 403 | `TERMINAL_REFUSED` | (version 0.10) The terminal is unknown, used, of a different device, or no longer waits (Section 6.4.14) | Ends the exec of that terminal and sends nothing more |
| 503 | `UNAVAILABLE` | The hub cannot store now, or is busy | Tries again with the waits of K8 Section 7 |

## 12. With the update of machines (K8 Section 8)

- A machine that holds an item sends `busy: true` in the `update` member of K8 (ROL-028). For the container types (version 0.4): a machine is busy while it holds an item that changes Docker, and not for a `container_follow` item or a `container_action` item alone. The hub stops each `container_follow` item of a machine before the step of a rollout that includes it (`stop.reason` is `update`), as for a waiting `runner`, and gives that machine no container item other than `container_action` with `stop` until its update ends.
- A `runner` item that waits for a job would keep a machine busy with no end. Thus the hub stops each waiting `runner` item of a machine before the step of a rollout that includes it (`stop.reason` is `update`), and gives that machine no item until its update ends. The one exception is `container_action` with `stop`, as the point above says.
- (version 0.10) An update of the daemon ends each live container terminal of the machine (the daemon leg closes: `GATEWAY_ERROR`). The hub gives no opening of Section 6.4.14 to a machine during the step of a rollout that includes it. A live terminal does not make the machine busy.

## 13. Open points of this text

| Point | Question | Proposal |
| --- | --- | --- |
| W1-P1 | The runner program and the checkout come from GitHub. MET-020 says that the daemon connects only to the hub | The job gets them inside the isolation, with the network of the job. The part of the daemon that speaks to the hub makes no request to GitHub. Task W2 must show it |
| W1-P2 | How the runner program takes the JIT configuration with no command line that a different user can read | Task B1 must prove one way (a file inside the isolation, or the environment of the one process) |
| W1-P3 | One contract for results that the model work shares ([jobs.md](../docs/proposals/jobs.md), "Needs") | Not in this version. `result` has only fixed codes, so a later contract can add members |
| W1-P4 | A work token that is not the daemon token | Not proposed: one token proves one device. The security review (SF-006) proposes a different thing: a key of the device that signs each claim and each request for a secret, so that a stolen token alone gets no secret. Not in this version. The operator decided (R-186, 2026-11-18: "A: device list, key later"): the device list now; the key is task W7 of the plan, before a machine that he does not own alone takes work, and it will change this contract with a ruling. Decided by R-750 (2026-12-05): Section 15 |
| W1-P5 | The work types of the model service (OD-C9, R-165) | Each is one more type of the fixed list, added with a ruling. Not in this version |

**Container types (version 0.4).** Point W1-P6 is decided (R-226, R-246): the applications program.

## 14. Acceptance

The operator accepted this contract, version 0.3, on 2026-11-19 (R-209; CON-001). The sentence that he selected:

> I accept the work route contract K10, version 0.3, as written in `contracts/work-route.md`, and for each open finding of its security review I accept the state that `docs/security-findings.md` gives.

Before the ruling this section said what comes after it; that is done or stands as follows. The status line of this file is changed. The table "Contracts" of [rulings.md](../docs/rulings.md) is not changed (it is the state of Phase 1). K8 has its one changed sentence. The proposal said "tasks W3 and W4 can start when task W2 is also accepted": the chain of [projects-and-builds-plan.md](../docs/plans/projects-and-builds-plan.md) asks that only of task W4, which runs the job on the machine; task W3, the queue of the hub, needs this contract and no isolation, and it starts now. The rule of Section 2 for a machine whose daemon reaches the hub through the local port of the link said that it goes when K8 has its correction: K8 has it since task W0 (R-172; the check is HT-037), and a daemon sends no request to that port, so the rule applies to no machine. A change of this text needs a ruling and raises the version.

Version 0.4 (2026-11-19) is the second part of the same ruling, R-209, with the condition that it gives; the status line says how the condition was met. The rulings that decide its points are R-226 to R-238 and R-246. Two of them change an earlier ruling: R-228 changes R-210 (no profile `full`), and R-246 changes R-226 for a machine whose Docker belongs to a user. No code of a container work type exists; tasks H28, H31 and H32 of [hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md) build it, after the queue of task W3 and the daemon part of task W4.

Version 0.5 (2026-11-19) is the text in force by R-251. It has the corrections of the fourth read (SF-070 to SF-089) and the two changes that the owner of this file asked for. The reviewer was a separate agent of the session that wrote Section 6.4; the owner of this file (the session of the runner path) agreed to the nine points outside Section 6.4 and did not review the security of Section 6.4.

Version 0.10 (2026-12-10) is R-822. It adds Section 6.4.14, the terminal in a container, and the rows and sentences of Sections 2, 3, 6.4.2, 6.4.13, 11, 12 and 15.9 that it needs, with K4 Section 14. It reverses the answer of 2026-12-05 in Section 15.9. No code of it exists; task H12 of [hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md) builds it after steps 1 and 3 of Section 15.11, and after a reviewer separate from the writer reads this text.

Version 0.7 (2026-12-05) is R-750. It adds Section 15, the key of a device, and changes the sentences that named task W7 so that they point to it. It changes R-292 item (8) for two items only (Section 15.9). No code of it exists; task W7 of [projects-and-builds-plan.md](../docs/plans/projects-and-builds-plan.md) builds it in the order of Section 15.11.

Version 0.9 (2026-12-04, renumbered from 0.6 on 2026-12-10 after versions 0.6 and 0.7 of R-689 and R-750, and 0.8 of the public ports of task H21) adds the adopted list (Section 7, with one sentence in Sections 2 and 4) for task H16 of [hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md). It is R-823 (operator, 2026-12-10). It changes no rule of `adopted_apply`, no actor of Section 6.4.12 and no setting of Section 6.4.2. A reviewer separate from the writer read the change (R-251); its findings are SF-497, SF-496, SF-495, SF-498, SF-492, SF-493 and SF-494 of [security-findings.md](../docs/security-findings.md), and this text has the change of each.

## 15. The key of a device (version 0.7, task W7)

**Accepted by R-750** (operator, 2026-12-05; CON-001; OD-W55 of [decisions.md](../docs/plan/decisions.md)). This
section closes point W1-P4 (Section 13). It is the text of the section "The key of a device" of
[projects-and-builds-plan.md](../docs/plans/projects-and-builds-plan.md), version 2.17, with the answer of the operator
to each of its five questions: a, b, d and e option A; c option C. K8 Section 12
([daemon-push.md](daemon-push.md#12-the-key-of-a-device-task-w7)) holds the changes of the messages of K8. Nothing of
this section is built yet. Section 15.11 gives the order of the build and Section 15.12 the separate read.

### 15.1 Why, and what the key does not do

R-186 asks for "a key of the device that signs each claim and each request for a secret, so that a daemon token alone
gets no secret", before a machine that the operator does not own alone takes work. R-230, R-231, R-236 and R-460 wait
for the same task. SF-006, SF-026 and SF-039 name it as the planned control.

| A person who has | Before this section | With a key of kind `file` | With a key of kind `hardware` |
| --- | --- | --- | --- |
| The daemon token only (a log, a screen, a copy of the Keychain item or of the token file alone) | Each request of the device | No signed request | No signed request |
| A copy of the folder of the daemon (a backup, a disk image, a stolen disk) | Each request of the device | Each request of the device: the key file is in the copy | No signed request: the key cannot leave the chip |
| A program that runs as the user of the daemon on the machine, now | Each request of the device | Each request of the device | Each request of the device, while it runs there: it can ask the chip to sign |
| Control of the hub | Section 3 | The same | The same |

Thus the key of the device does not protect a machine from a program on that machine, and it does not protect a machine
from its hub. It makes a stolen token useless away from the machine, and a key of kind `hardware` also makes a copy of
the files useless. Section 15.9 gives the two keys that the key of the device cannot replace.

### 15.2 The algorithm

ECDSA with the curve P-256 and SHA-256 (ES256), on each system. It is the one algorithm that the Secure Enclave of a
Mac, a TPM 2.0 and the TPM provider of Windows each have. A key of kind `file` uses the same algorithm, so the hub has
one way to check a signature.

### 15.3 Where the key is made and kept

The daemon makes the key itself, at its first enrolment or at its first start with this section. No person types a
value and no person moves a file. The private part never leaves the machine and never goes to the hub, to a log or to a
command line (LOG-007). The daemon uses the hardware when the machine has it, else a file (R-750, a).

| System | Kind `hardware` | Kind `file`, when there is no such hardware |
| --- | --- | --- |
| Linux, also AnimaOS | A key of the TPM 2.0 (`/dev/tpmrm0`), a child of the standard storage key of the owner hierarchy. The daemon keeps the wrapped key (the blob that only this TPM can load) in the file `device-key.tpm` in its folder, mode `0600`, written to a temporary file and renamed, as the token. The user of the daemon must be able to open `/dev/tpmrm0` (on most distributions: the group `tss`); the installer and AnimaOS add it. When the owner hierarchy has an authorization value, or the TPM refuses, the daemon uses kind `file` | A PKCS#8 file `device-key` in the folder of the daemon, mode `0600`, written as the token is (K8 Section 2) |
| macOS | A key of the Secure Enclave (a Mac with Apple silicon or the T2 chip), made with no condition of user presence, because the daemon runs with no person. The daemon keeps the wrapped form of the key in one Keychain item beside the token | The private key in one Keychain item beside the token (an Intel Mac with no T2 chip) |
| Windows | A key of the Microsoft Platform Crypto Provider (the TPM), stored by name for the account that runs the daemon, marked not exportable | A key of the Microsoft Software Key Storage Provider. "Not exportable" there is only a policy: DPAPI protects the key and an administrator can take it out, so it is kind `file` |
| iOS, iPadOS | No daemon runs there, and no such device takes work. The key of the device does not apply | — |

- The daemon says the kind of its key to the hub. The hub cannot prove it: there is no attestation of a TPM or of the
  Secure Enclave. The hub shows the kind with the words "said by the machine".
- The build proves on real machines, each with an entry in
  [need-human-testing.md](../docs/need-human-testing.md) (PLN-014): (1) on macOS, the way that the daemon, a program in
  Rust that runs with no person, makes and uses a key of the Secure Enclave (a small Swift part that calls CryptoKit
  `SecureEnclave.P256`, or `SecKeyCreateRandomKey` with `kSecAttrTokenIDSecureEnclave`), with the code signature and
  the entitlements that it needs, a development build that is not signed, and a daemon that runs as root; (2) a TPM
  key for the user of the daemon on AnimaOS and on a Linux distribution of the one-line installation.

### 15.4 How the hub learns the public part

The messages are in K8 Section 12: the identity of the hub in `Enrolled`, the member `key` of the enrolment and of
the renewal, and the route `POST /daemon/v1/device-key`. The rules:

- **The identity of the hub** is a UUID that the hub makes one time and keeps in its database. A hub that is restored
  from its database keeps it. It is the same for each kind of origin of K8 Section 1, so a signature names one hub. The
  hub refuses a signature that names a different value.
- **A key and its states.** The hub keeps, with the device: the public part, the key identifier (the base64url of the
  SHA-256 of the DER SubjectPublicKeyInfo), the kind, the time, the address that sent it, and one state: `waiting`,
  `confirmed` or `retired`. A device has at most one `confirmed` key and at most one `waiting` key.
- **At the enrolment.** The proof of the key is checked in the transaction that uses the code. A wrong proof is the
  same refusal as a wrong code, and the code is used. The key is `confirmed` at once: the operator made the code. A new
  enrolment replaces the key, as it replaces the token; the replaced key becomes `retired`.
- **A device that enrolled before this section, or that lost its key**, sends a key to `POST /daemon/v1/device-key`.
  - The hub refuses a key that was `confirmed` or `retired` for that device before, so an old key file from a backup
    cannot come back. It never replaces a `confirmed` key by itself.
  - A new key replaces the earlier `waiting` key of the device and writes a new event.
  - **The first key, in the first 7 days (R-750, c).** For a device that enrolled before the hub had this
    section, and that never had a key, the hub takes the first key as `confirmed` with no person when it arrives in
    the first 7 days after the hub first started with this section. The device page shows it as "accepted on first
    use". This is trust on first use: a person who has the token of such a device and sends a key first gets the
    device. Only machines that the operator owns alone take work before this section (R-186), and the operator accepts
    this risk.
  - **Each other key** is `waiting` until the operator confirms it. The hub writes an event and a notification: "A new
    device key for <device> waits for you". The device page shows the key identifier, the kind, the time, the address
    that sent it, and the last time that the `confirmed` key signed a request. The machine shows its key identifier
    with `anima-daemon device-key show`. The operator compares the two (at the machine, or through a session) and
    confirms with a login (Section 15.10). The mutation takes the key identifier that the operator compared, and the
    hub refuses it when the `waiting` key is a different one. Then the key is `confirmed`, and the key that was
    `confirmed` before is `retired`. An operator who confirms with no comparison can confirm the key of a thief.

### 15.5 What is signed

After the enrolment, each request of the daemon to the hub carries the header `Anima-Signature` (R-750, e): each
route of this contract (Sections 2, 6.5 and the private artifact route `POST /work/v1/artifact`) and each route of K8
other than the enrolment. One rule for each route leaves no route that a thief with the token can still use.

```text
Anima-Signature: v1; key=<key identifier>; time=<RFC 3339 UTC, seconds>; nonce=<base64url of 16 random bytes>; sig=<base64url of r and s, 64 bytes>
```

The signed text is these seven lines, joined with a line feed, in UTF-8:

```text
anima-work-signature-v1
<the identity of the hub>
<the method> <the path, with no query>
<the device>
<time>
<nonce>
<the SHA-256 of the exact bytes of the body, as 64 lower-case hex characters>
```

- For `POST /work/v1/artifact` the last line is the five values of the headers `Anima-Artifact-Job`,
  `Anima-Artifact-Attempt`, `Anima-Artifact-Bytes`, `Anima-Artifact-Archive` and `Anima-Artifact-Manifest`, joined with
  a space, in place of the hash of the body. The hub checks the signature before it reads the body, and it checks the
  body against these digests as it does now.
- The body is in the signature, so a changed body fails. The identity of the hub is in it, so a request for one hub is
  not valid at a different hub.
- The hub checks the token first (K8), then the signature, then the body. The signature must be by the `confirmed`
  key of the device of the token, with the exceptions of Sections 15.7 (a renewal) and 15.8 (the routes that stay
  open).
- The daemon signs at most a few requests in 10 seconds (a claim each 10 seconds, reports, a push each minute). A key
  in a TPM signs in some tens of milliseconds.
- The answer of the hub is not signed by the device key. It comes over HTTPS or the link, as before.

### 15.6 Replay

- The hub refuses a `time` more than 120 seconds before or after its own clock.
- The hub keeps each pair of device and `nonce` for 300 seconds and refuses a pair that it has. A daemon makes a new
  `nonce` for each request, also for a request that it sends again.
- The daemon takes the time from its clock, corrected by the `Date` header of the last answer of the hub.
- Each failure gets one refusal, `401 SIGNATURE_REFUSED` (Section 11; K8 Section 6), with no word on which test
  failed: no header, an unknown key, a bad signature, a time out of the window, a nonce that was used. The daemon sends
  the request one more time with a new time and nonce. When it gets the code again, it does what Section 11 says for
  `401 TOKEN_REFUSED`: it ends each item that it holds and sends no claim for one hour. For an `agent_thread` item it
  follows Section 6.5, which does not kill a local thread that already started. It shows "This machine's device key is
  not accepted".
- Each `SIGNATURE_REFUSED` is in the event log with the device, at most once a minute (as K8 Section 6). The first in
  an hour also makes a notification: it can be a thief with the token.

### 15.7 Rotation and loss

- **Rotation.** The daemon makes a new key with each renewal of its token (K8 Section 5). It stores the new key before
  it sends the renewal. The renewal carries the new key (K8 Section 12) and is signed by the current key. The hub keeps
  the new key beside the new token, as K8 Section 5 keeps the new token beside the current one. A request with the
  current token is checked with the current key; a request with the new token is checked with the new key. The first
  use of the new token makes the new key `confirmed` and the old key `retired`, in the transaction that stops the old
  token. A lost answer to the renewal costs nothing: the daemon sends the renewal again with the same new key.
- **A rotation at once.** The operator can ask for a rotation from the device page (Section 15.10). The next
  `Accepted` of the push carries the flag of K8 Section 12, and the daemon renews at once, with a new key.
- **Loss.** The key is lost when the disk is cleared, the TPM is cleared, the Keychain item goes, or the system goes to
  a different computer (a key of kind `hardware` does not move with a backup). The daemon then has a token and no key.
  It sends a new key to `POST /daemon/v1/device-key` (Section 15.4) and takes no work until that key is `confirmed`.
  The first 7 days of Section 15.4 do not apply to a loss.
- **Removal.** The operator can remove the key of a device with a login (Section 15.10). The device then gets what
  Section 15.8 says. The removal of a device, and a change of its metrics source away from `daemon`, remove its key. A
  new enrolment replaces it (Section 15.4).
- The hub writes an audit entry for each key that is added, confirmed, replaced, retired or removed, with the actor,
  the device and the key identifier (LOG-005).

### 15.8 What a daemon without a key gets

A daemon of a version before this section, a daemon whose key is `waiting`, and a daemon whose key was removed each
have no `confirmed` key. They get nothing that needs one (R-750, b):

- Each claim gets `204`, with no item, of each work type. The hub shows the machine as "Needs a device key" for work,
  as it shows "Needs an update" (USE-008).
- Each secret request gets `409 SECRET_REFUSED`. Each report gets `409 NOT_HOLDER`, because such a device holds no
  item.
- The push of K8 still works for metrics, but the hub keeps no `agentThreads` summary, no thread entry and no result of
  the screen sharing of such a device. The renewal and the fetch of an operational key get `401 SIGNATURE_REFUSED`.
  The route `POST /daemon/v1/device-key` and the two routes of the update stay open with the token alone, so the
  daemon can get its key confirmed and can update.
- A request of a device whose key is `confirmed` and that has no signature gets `401 SIGNATURE_REFUSED`. There is no
  way back to the token alone for that device.
- With step 1 of Section 15.11, R-186 is met, and the accepted risks R-231 (for a stolen token) and R-460 end. SF-006
  and SF-026 can close when the code exists. SF-039 closes only with step 3 (the key of the hub).

### 15.9 The key of the hub and the key of the operator (R-750, d)

R-230 asks for the signature of the operator on `application_remove` with `volumes` true; Section 6.4.9 asks the same
for `application_back` with `data` true. R-236 asks for "a signature of the hub or of the operator" on each request on
the socket of the applications program (SF-039). The key of the device cannot give these: the applications program
checks a request that comes from the daemon, and the daemon has that key.

**The key of the hub (R-236).**

- The hub makes one ES256 key at its first start with this section. It keeps the private part in its database,
  encrypted with the key of SEC-004, as it keeps its other secrets. A change of that key by SEC-012 does not change
  this key. A hub that is restored from its database keeps it.
- The hub signs each container item. The signed text is `anima-item-signature-v1`, the identity of the hub, the device,
  the item identifier, the attempt, the end of the lease, and the SHA-256 of the item as JSON in the canonical form of
  RFC 8785, one value on each line.
- The daemon gives the item and its signature to the applications program on the socket. The applications program
  checks the signature with the key of the hub that it recorded. It checks that the end of the lease is not past when
  it starts the item. It refuses a pair of item identifier and attempt that it saw before (`member_unknown`); a new
  attempt has a new pair. It keeps these pairs in its own state file, across a restart, until the end of each lease.
- The public part of the key of the hub is recorded with the pair of Section 6.4.2. The program that the administrator
  runs to set "Manage applications" on shows the key identifier that the daemon reports. The administrator compares it
  with the settings screen of the hub, and the program writes it into the settings.
- A new key of the hub (a new hub, or a hub whose database is lost) is a new hub for the machine: the applications
  program refuses each container item until the administrator sets "Manage applications" on again, as Section 6.4.2
  says for a different pair.
- Requests on the socket that stay with no signature: the read of the settings and of the state, which changes nothing
  (Section 6.4.1). Each request that runs an item, and each opening of a container terminal, needs the signature of the
  hub (version 0.10).

**The key of the operator (R-230).** R-750 changes R-292 item (8) ("no keys of clients are planned") for these two
items only: `application_remove` with `volumes` true, and `application_back` with `data` true.

- The client of the person makes one ES256 key on its own device: on macOS and iOS in the Secure Enclave with the
  condition of user presence (Touch ID, Face ID or the code of the device at each signature); on Linux and Windows as
  in Section 15.3, with the confirmation of the dialog only. The client registers the public part at the hub with a
  login (Section 15.10).
- When the person confirms such a removal or way back, the client signs the text `anima-operator-signature-v1`, the
  identity of the hub, the device, the application, the type, `volumes` or `data`, an intent identifier and an expiry
  10 minutes later, one value on each line. The mutation carries the signature; the hub puts it in the item.
- The applications program checks it with the keys of the operator that the administrator accepted at the machine. It
  checks the expiry with its clock, and keeps each intent identifier until its expiry. With no valid signature it
  refuses with `not_at_machine`.
- The administrator accepts a key of the operator when they set "The hub may delete volumes" on. They compare the key
  identifier that the program shows with the one that the client computes from its own local key (`anima operator-key
  show`, or the settings of the desktop application, which read the key on that device). They do not compare it with a
  screen of the hub: a hub under the control of a different person can show its own key.
- To remove the key of a lost client, the administrator removes it at each machine. The hub cannot remove it there.

**The terminal of a container (version 0.10; R-795, D2; R-822).** This paragraph replaces
the text of version 0.7, which recorded the answer of 2026-12-05 that the terminal does not wait for task W7; the
operator reversed that answer on 2026-12-10. The hub signs each opening of Section 6.4.14 with the key of the hub. The
signed text is these lines, joined with a line feed, in UTF-8: `anima-terminal-signature-v1`, the identity of the
hub, the device, `terminal`, `container`, `operator`, `tokenKind`, `notAfter`. The applications program checks the
signature with the key of the hub that it recorded, checks that `notAfter` is not past by its clock with a tolerance of
120 seconds for a difference of the clocks (as Section 15.6), and refuses a `terminal` that it saw before; it keeps each
`terminal` until 120 seconds after its `notAfter`, across a restart. With no
recorded key of the hub, it refuses each opening (`signature_refused`). The size is not signed: it changes nothing
that the machine permits. Thus no container terminal opens before steps 1 and 3 of Section 15.11 are built.

What these do not stop: a person who controls the hub can still sign each item with the key of the hub (Section 3). The
key of the operator stops that for the two items that delete data, because the hub does not have it.

### 15.10 What it adds for a person (CMD-030)

- Mutations of K1, each with an `anima` command, each closed to an API key, and none with an MCP tool, because each is
  a trust decision (MCP-005; Section 7 of [cli-mcp-plan.md](../docs/plans/cli-mcp-plan.md)): confirm the `waiting`
  key of a device (with its key identifier); ask for a rotation; remove the key of a device; register and remove a key
  of the operator at the hub.
- `anima operator-key show` reads the key on the device of the person and makes no request.
- Fields of a device in K1 and in `anima device show`: the kind, the key identifier, the state, "accepted on first
  use", and the time of the last signed request. They are not secret, so the MCP device tool can show them (MCP-004 is
  not touched).
- R-750 rules what these fields and mutations do, not their exact names. K1 takes their exact text in the
  commit of the hub code that serves them (step 2 of Section 15.11): CON-002 keeps K1 equal to the schema that the hub
  serves, and K1 takes no `@pending` mark for them.

### 15.11 The order of the build

(1) The key of the device, its enrolment, the signature of the routes of this contract and of K8, the refusal, the
first 7 days, the rotation and the loss (Sections 15.2 to 15.8). (2) The functions for a person (Section 15.10). (3)
The key of the hub and the key of the operator for the applications program (Section 15.9). Step 1 is what R-186
needs before a machine that the operator does not own alone takes work.

### 15.12 The separate read

A reviewer agent separate from the session that wrote the draft read its first form on 2026-12-05 against this
contract, K8, R-186, R-230, R-231, R-236, R-292, R-460, the H12 decision D2 and SF-006, SF-026, SF-039 and SF-407. It
found 2 High, 4 Medium, 4 Low and 1 Note, and the draft that the operator ruled has the change for each (routes with no
signature, a `waiting` key that could change before the confirmation, a lost answer to a renewal, the gaps of the key
of the hub and of the key of the operator, the identity of the hub for each kind of origin, and changes of the text).
The two points that it said needed the operator are questions c and e of OD-W55, which R-750 answers. No second
read of the corrected form was done.

## AnimaOS source-build placement amendment, 2026-11-24

The operator's autonomous AnimaOS implementation direction requires source-image builds to use this job owner. Before any source-image executor is advertised, claims may include optional `buildRecipes`: a list of at most eight unique recipe identifiers, each 1–64 lowercase ASCII letters, digits or underscores. Invalid lists fail request decoding. Omission (or null) supports no build recipe, as an explicit empty list does (R-809; before it, omission meant the legacy `desktop_release` capability). Non-build work types do not use this field.

The hub persists this capability with the machine's last claim and applies it to both immediate placement and the comparison with other recently available machines. A build without a matching recipe remains queued with the `recipe` placement reason. Having more memory, a project pin or an explicit target does not override recipe eligibility. Existing limits, exclusion, repository checks, switch and lease behavior remain in force. This is an execution-capability advertisement, never repository permission or permission to deploy an output image.

No daemon in this amendment advertises `source_image_v1`; its recipe parameters, local executor, source preparation, secret handling, lease reconciliation and result/hosting handoff remain implementation work. Merely accepting a claim field does not enable a new work type or an arbitrary command. Older hubs ignore the optional field and cannot provide this placement guarantee; source-image job submission must require the corresponding new hub/daemon implementation before activation.


### Source-image recipe parameters

The source-image executor uses `source_image_v1` with exactly `recipe`, `commit`, `target`, `strategy`, `trigger` and `origin`. The commit is a 40-digit hexadecimal Git revision; target is `linux-x86_64` or `linux-aarch64`; strategy is `auto`, `dockerfile` or `railpack`. Trigger and origin retain the desktop-build rules (`operator`/`push`, `default_branch`/`other`). Source-image work requires container isolation. It accepts neither a shell command nor a path, image tag, environment map or desktop release version. The existing repository allow-list, work switch, policy and secret-purpose rules still apply; a non-default-branch build cannot request project secrets.

At queue entry, a source-image target binds placement to Linux and its named architecture. Omitted outer OS/architecture requirements are filled from that target; conflicting requirements, unsupported targets and non-container isolation are refused before persistence. A node capability alone never overrides these target requirements.

This parameter validation is an implementation step, not an advertised executor. Repository checkout, resource enforcement, lease recovery, scoped secrets, immutable artifact reporting and separately authorized hosting handoff remain required before source-image work is offered by a node. Automatic strategy selection follows the captured source (Dockerfile when present, Railpack otherwise); explicit selection must not silently change strategies.

### Private source checkout capability

A daemon with isolated private checkout advertises
`source_image_private_checkout_v1` alongside `source_image_v1`. The item
keeps the existing recipe and declares only `repository_token`. The Hub
queues private builds for a project with an operator pin to a capable node.
Placement and secret release both require the current pin. The release
binds the attempt to the repository and connection named at submission.

The Hub reserves the one release before contacting GitHub. Daemon reports
can renew or end the lease during minting. The Hub reauthenticates the
daemon and checks the current lease, pin and repository again before it
commits the release and its audit. A token that cannot be released is
retained in sealed form for revocation. The revocation queue also clears
credentials for ended attempts and retains the one-use record.

The AnimaOS supervisor opens its checkout rendezvous after the isolated
workspace starts. The daemon records the credential request after a
preparing report has been accepted. It transfers the token once over the
authenticated owner socket while lease reports continue. The owner
requires the exact enrollment, job, attempt and waiting supervisor, and
caps the credential's effective lifetime at its local grant. The Git
fetch reads it through a pipe and closes that pipe before the checkout is
captured. The token is absent from request JSON, durable node records,
process arguments and Git configuration. An interrupted request with a
supervisor still waiting settles as `secret_failed` after cleanup.


### AnimaOS local build lease enforcement

Routed source builds must carry the hub job identity, attempt number and lease end into the root execution owner. A new local grant may cover at most 90 seconds. The owner persists its boot identity and uptime deadline before launch, rejects renewal of expired or terminal work, and binds renewal to the original job/attempt. Repeating an unchanged grant never extends its uptime deadline. Wall-clock rollback cannot extend an existing grant; reboot invalidates it. The node watchdog cancels expired work through the normal cgroup termination proof before reclaiming resources. Leased build units depend on the watchdog so its exit stops their process groups. Root-local qualification builds without a hub lease retain their existing bounded runtime. This local mechanism does not authorize a hub job or replace the coordinated daemon claim/lease journal.


### Private source-artifact delivery amendment (implementation in progress)

The private source-artifact route uses the existing daemon token and permitted-network boundary. It is unavailable unless the hub has explicitly configured private artifact storage, a byte quota and a free-space reserve. This route is separate from public release uploads, registry publication and deployment. It does not enable source-image recipe advertisement by itself.

An artifact offer contains exactly `job`, `attempt`, `bytes`, `archiveDigest` and `manifestDigest`. The job is a non-nil UUID; attempt is a positive 32-bit integer; bytes is between 1 and 8 GiB inclusive; both digests are `sha256:` followed by 64 lowercase hexadecimal digits. No destination path, filename, registry, URL or command comes from the caller. The authenticated enrollment supplies the device identity.

Authorize only the current holder of a `build`/`container`/`source_image_v1` job in `finishing`, with the matching attempt, a live lease, no stop order and a machine permitted to work. Repeat authorization after verification and before retention acknowledgement. A receipt replay requires the same authorization and exact device/job/attempt/length/digests; it cannot replace the identity or let an old holder recover a new attempt's receipt.

Streaming, rehashing and syncing the staged receipt leave the device request turn and database locks free for lease reporting. Final authorization holds the job and machine rows across the archive rename and directory sync. The storage owner checks lease expiry before the rename and after the sync. If it observes expiry during publication, it moves the newly published directory back to incoming storage and syncs the withdrawal before releasing those locks. Expiry or ownership uncertainty prevents acknowledgement. A failed or interrupted filesystem operation may leave retained bytes. The daemon releases its local artifact only after an exact, authorized receipt, and replay verifies retained bytes again.

A retained receipt contains version 1, a stable receipt UUID, the authenticated device UUID and the exact offer. The daemon must check every identity and persist the receipt before requesting root cleanup. The receipt proves private retention of verified archive bytes, not execution provenance, OCI graph validity, permission to publish, or permission to deploy. Hosting must verify and consume the exact image under its separately authorized deployment operation.

On a configured Unix hub, send `POST /work/v1/artifact` with the daemon bearer token. The five offer fields are the single-valued headers `Anima-Artifact-Job`, `Anima-Artifact-Attempt`, `Anima-Artifact-Bytes`, `Anima-Artifact-Archive` and `Anima-Artifact-Manifest`, respectively. The body is the raw archive. If present, `Content-Length` equals the declared archive length for an upload. An exact receipt replay may send an empty body and a zero content length. A matching revalidated receipt returns HTTP 200 with its JSON representation. An empty body without a matching receipt cannot create one.

Set all three variables to enable the route. `ANIMA_ARTIFACTS_DIR` names a dedicated absolute directory under an existing parent. It must be owned by the hub and inaccessible to other users. `ANIMA_ARTIFACTS_QUOTA_BYTES` and `ANIMA_ARTIFACTS_RESERVE_BYTES` are positive decimal byte counts for stored archives and free space to preserve. An unconfigured hub answers `UNAVAILABLE`. Configure the private directory on storage for which the reserve is meaningful. The receiver verifies byte count and digest and the daemon must still persist the receipt before asking for cleanup.

A source-image node can repeat an accepted final report without a log part when it loses the response. The hub returns the original end time as the closed lease and the existing log offset for a matching authenticated device, attempt, terminal state and validated result. A replay writes no state or audit event and cannot renew the lease.

For node cleanup, the daemon presents the saved receipt to the enrolled root broker. The broker checks the device, attempt, byte count and both digests against the verified output it owns, then records the release intent before an independent root worker deletes the local copy. A failed, expired or cancelled source job can queue cleanup without a receipt if it has no retained output. The daemon reports final completion after observing the root-owned released state and, for success, the matching receipt.

An AnimaOS daemon offers the source-image recipe only when its root broker reports one free slot and owner repository permission is configured. A hub without private artifact storage returns `UNAVAILABLE` to a source-capable claim and leaves the build queued. The daemon validates the returned repository, architecture, public-source policy, lease and resource limits. It journals the attempt before contacting the root executor and starts only after an accepted report confirms the hub still holds it. An expired unstarted intent can retire after a complete root inventory proves absence. A confirmed `NOT_HOLDER` stops local work. Cleanup or a root-owned retained artifact must be established before the daemon clears the hold.

For a public source-image job over the installed private link, the daemon
records the authenticated Hub fingerprint for that enrollment. Claims,
reports and artifact uploads use a Unix peer that matches the relay's
control socket and the saved fingerprint. An unconfirmed or changed Hub
pauses source work under the existing node lease deadline. Jobs that
require provider checkout credentials use the HTTPS enrollment path.

Once a coordinated execution is settled and its last lease has expired, the daemon may ask the local source broker to retire the execution metadata. The request and its acknowledgement carry the exact execution, job and attempt IDs. The root owner checks the enrollment and the released phase before removing a present record, then syncs its directory. An absent record with no pending write permits acknowledgement replay. The daemon removes its own settled entry only after an exact reply. Ready output without a delivery receipt remains under root ownership.

The hub accepts the first successful source-image report only when private storage confirms the retained receipt for that device, job and attempt. The report must declare a succeeded outcome and completed checkout and isolation cleanup. A premature or incomplete success report is malformed and leaves the job held. Exact replay of an accepted terminal report still returns its stored acknowledgement.

### Completed source-build downloads

On a hub with private artifact storage, `GET /builds/v1/source-artifacts/{job}/{attempt}` streams the retained OCI archive. Pass a signed-in operator bearer on a permitted network. The route denies daemon credentials, API keys and requests that declare an agent. The job must be a completed source-image job with that attempt, and the receipt must belong to its last holder. An absent receipt, an unavailable attempt or an attempt that has yet to finish returns 404. Unreadable or corrupt storage and exhausted download slots return 503.

HTTP 200 carries exact `Content-Length`, `Anima-Artifact-Job`, `Anima-Artifact-Attempt`, `Anima-Artifact-Receipt`, `Anima-Artifact-Archive` and `Anima-Artifact-Manifest` headers. The hub checks the archive hash, rechecks the login and streams the same open file descriptor. The response is a private, non-cacheable attachment. The hub records the download against the job before sending the body. Downloads use separate slots from intake, and deployment requires separate hosting authorization.

### Inspect the image of a completed source build

`GET /builds/v1/source-artifacts/{job}/{attempt}/image` uses the operator and network checks for the archive download. The hub opens the retained receipt for the completed attempt and independently verifies the archive length, digest and OCI graph. The response names the job, attempt, receipt and archive digest, with the exact image digest, its OCI or Docker media type and the runtime platforms of that descriptor. The image digest can name a runnable manifest or an index with runnable images. An attached attestation alone is not a runnable image.

A retained archive that cannot be verified as a runnable image returns 422. The response holds only verified image metadata and is private and non-cacheable. Registry publication and deployment use separate authorization.

### Check the stored image of an exact request (A2s)

On a Unix Hub with private artifact storage, `POST /builds/v1/retained-summary` accepts
one JSON object of at most 4096 bytes. Require `Content-Type: application/json`.
Use the K7 operator bearer checks. Never log the request, response, inputs or identifiers.

- `input` contains the original A2r source request. Require the nonzero request and repository
  UUIDs, full nonzero commit and target (`LINUX_X86_64` or `LINUX_AARCH64`). Use A2r strategy
  and memory limits (`strategy` defaults to `AUTO`, `memoryMib` to 2048).
- `job` is the recovered job UUID. `attempt` is the positive unsigned 32-bit attempt number.
  Reject unknown or duplicate fields. Never infer a latest attempt or accept a job ID alone.

Use the K3 observations before and after blocking file work. Refuse any change.
Check the exact device, receipt, archive length and digest, OCI graph and selected descriptor.
Require one OCI image manifest with one matching Linux platform and no variant.
The receipt can select a manifest in an index by digest. Never select by platform from
an index. An index digest, Docker manifest or attestation is insufficient. Keep the existing
archive bounds and two-reader limit. Bound the request to 30 seconds. A cancelled blocking
reader holds its permit until the file work ends.

On success return HTTP 200 with exactly these JSON fields.

| Field | Value |
| --- | --- |
| `status` | `retained-bytes-verified` |
| `source` | `unproven` |
| `target` | `linux/amd64` or `linux/arm64` for the requested target |
| `archiveBytes` | Decimal string from 1 to 8589934592 without leading zeros |
| `selectedDigest` | `sha256:` and 64 lower-case hexadecimal digits |

Send `Cache-Control: private, no-store` on this read, including failures. Reject malformed
or oversized requests with 400, unsupported media with 415, missing authentication with 401
and unauthorized callers with 403. Use a common 404 for missing, stale, incompatible or
corrupt evidence. Use 503 for temporary unavailability, timeout or busy readers. Return no
storage details on failure. A successful observation proves neither source execution nor
continued possession. It cannot authorize any later action. The other artifact routes keep
their existing access rules.

### Publish a completed source-build image

On a Unix hub with private artifact storage, set `ANIMA_ARTIFACT_REGISTRY_ORIGIN` to the HTTPS origin of an OCI Distribution registry and `ANIMA_ARTIFACT_REGISTRY_REPOSITORY` to one private repository. When the registry requires a write credential, `ANIMA_ARTIFACT_REGISTRY_AUTHORIZATION_FILE` names a private file containing a single `Basic …` or `Bearer …` authorization value. The hub loads it at startup. Use a credential scoped to read and write that repository. The registry must accept digest-addressed writes, serve uploads from the same origin and repository, and accept the configured authorization directly.

When the registry uses an internal certificate authority, set
`ANIMA_ARTIFACT_REGISTRY_CA_FILE` to an absolute path to its PEM trust bundle.
The Hub uses that bundle for this registry connection and still checks the
registry hostname. Configure the Docker host to trust the same CA when it pulls
the published image by digest.

`POST /builds/v1/source-artifacts/{job}/{attempt}/publish` requires a signed-in operator on a permitted network. Send JSON with the exact `receipt` UUID and `imageDigest` returned by image inspection. The hub checks the completed attempt, verifies the archive on its retained handle, rechecks operator authority, and audits the request before sending bytes. A mismatch returns 409. An unsupported publication graph returns 422. A disabled or busy writer returns 503. A registry failure returns 502. A subsequent request with the same confirmation can verify objects left by a previous request.

The hub copies only the selected manifest or index and its dependencies, with their original bytes and digests. It writes dependencies first and reads the manifest bytes back by digest before confirming success. The writer accepts indexed BuildKit attachments. It refuses a selected graph with an OCI `subject` reference, which can require maintaining a referrers tag. HTTP 200 returns the job, attempt, receipt, image digest and repository reference by digest. The result is private and non-cacheable. The hub audits verified publication separately from the request.

The operator can put that reference in a Compose `image` field and submit an apply through Hosting. The target device must already have pull access to that registry. The hub's write credential stays with the hub. The applications service still authorizes and checks the apply according to Section 6.4.

### TH232 personal Windows claims

A Windows personal daemon sends `os: "windows"` on a thread-only claim.
It offers the virtual folder `/Anima-Workspaces` for installed native programs.
The device maps it to the private directory of its enrolled interactive user.
A new supervised start must name one unused direct child. The device rejects
drive paths, streams, reserved names, folder reuse, existing session IDs,
unattended work, model overrides and modes other than Ask. A waiting launch
receipt permits publication. The public thread ID is assigned by the hub
after the summary arrives. Commands continue to use the runner ID.
A Windows claim does not advertise model, container or application work.
