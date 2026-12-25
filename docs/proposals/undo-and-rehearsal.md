---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-25) is the first form, written at the word of the operator in chat ("Write the proposal"). UND-001 to UND-024 and RHR-001 to RHR-015 are not approved. Nothing is built from it. Its open decisions are OD-UND1 to OD-UND8.
---

# Proposal: undo and rehearsal (put a change back, and try a change on a copy first)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for this proposal.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), categories Use and Foundation. It serves row 4.24 of the
[priority order](../plan/priorities.md), because it extends THR-109 of [agent-threads.md](agent-threads.md)
from threads to all changes. OD-UND1 asks if it gets a row of its own.
Identifiers: UND-001 to UND-024, RHR-001 to RHR-015, OD-UND1 to OD-UND8.
Language: STE (design specification Section 0).

## 1. The proposal in short

R-936 lets agents run commands on the machines of the operator without a question. R-289 says that the reach of an
agent is good. The answer to a wrong change must then be a way back, and not more questions. THR-109 says this already
for some actions of a thread: make the action "possible to undo, in place of a question, where that can be done".

This proposal makes two functions from that rule:

1. **Undo.** One list shows each change that a person, an agent or the hub made through Anima.ing. Each change says,
   before and after it runs, if it can be put back. One button puts it back.
2. **Rehearsal.** Anima.ing makes a change on a copy first and shows the result. The person then applies the same change
   to the real thing.

The first version is small: the list, the honest label on each change, and undo for six kinds of hub settings. It runs
nothing on a machine. The first rehearsal is the update of one hosted application. It waits for the copy of the
data, which is designed and not built.

The promise to the person is: **"Anima.ing tells you what it can put back before you need it."** The promise is not
"everything can be undone". That is false, and Section 4 says where.

## 2. The problem

- A person who lets an agent work on three machines has no one place that shows what it changed, and no one way back.
- Each part of Anima.ing has its own way back, or none. The parts do not use the same words.
- The audit log says what occurred. It cannot put anything back (Section 3).
- An update of an application is tried on the real application first.

## 3. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25). "Built" means that the code is there. It does not mean that a person
checked it.

| Part | Today | Where |
| --- | --- | --- |
| Files of a thread | Built in the runner: a checkpoint for each turn, a preview, a restore, and an undo of the restore. It works only in a worktree of the runner. The task table still says "Not started" for TH42 and TH44 | `crates/daemon/src/threads/git/{checkpoint,revert,restore}.rs`; THR-097, THR-099 |
| Images of an application | Built: `application_back` returns to the earlier images. It waits for HT-391 | Task H19; HOST-032 |
| Data of an application | Not built. The hub refuses `data` true. The H175 review found that the accepted way back empties the live data before it copies the old data back, so a failure can lose data | Tasks H61 and H189 to H192; OD-HOST-75 to OD-HOST-77; [H175 record](../research/hosting/h175-isolated-recovery.md) |
| Daemon and hub updates | A rollback of a rollout is built | [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) |
| Anima OS updates | A rollback action is built | `crates/anima-os-update/src/remote.rs` |
| Hub settings | No undo. The write of a check reads the earlier row under a lock, and then keeps only what the audit log may hold | `crates/hub/src/fleet/checks/graphql/{write,trail}.rs` |
| Audit log | Who, what, when, and the kind of actor. For an HTTP check it keeps the origin of the address and the header names, and it leaves out the full address, the body and the header values (LOG-007). Thus **it cannot be the source of an undo** | `events.audit_log`; LOG-005, LOG-012 to LOG-018 |
| A command on a machine | The audit log keeps the text of the command. The hub keeps no output and does not know what the command changed | RA-091, LOG-007 |
| Confirmation tiers | Approved: each mutation has one of three tiers, `none` (it can be undone), `confirm` or `name` (no action brings it back). A test must fail when a mutation has none. The words of Section 4 must live in **that** table and not in a second one | UI-033 (R-565); `crates/hub/src/fleet/access` |
| Cloud servers | The hub makes and deletes servers at the provider. The provider code has no snapshot function. R-294 asks for a snapshot before the delete of a machine of the pool | `crates/providers/cloud-servers`; CVM-030, CVM-032; OD-THR37 |

## 4. What can be put back, and what cannot

Each action of Anima.ing gets exactly one of four words. The word is a fact about the action, not a hope.

| Word | Meaning | Examples | What is lost |
| --- | --- | --- | --- |
| **Exact** | The earlier state is known in full and comes back | An edit of a check, a maintenance window, a place or a web interface; the files of a turn in a worktree of the runner | Nothing, if nothing changed it since |
| **From a copy** | A copy from a moment before comes back | The data of an application; the disk of a machine that has a restore point | Each change after the copy |
| **Opposite** | A second action answers the first one. The first one still occurred | Close an issue that an agent opened; start a container that was stopped | Time, and what other people saw |
| **None** | There is no way back | A notification that was sent; a secret that was shown; metrics that were deleted; a payment; a force push to a forge; a command in a shell with no restore point | All of it |

Three facts limit the design, and the interface must say them:

- **A shell command is None by default.** Anima.ing cannot know what a command changed. Only a restore point of
  the machine changes this word (Section 7).
- **A copy goes back in time for everything in it.** To put back a database from 09:00 also removes the orders of 09:05.
- **The outside world does not go back.** An undo in Anima.ing cannot recall an email or a webhook.

## 5. Undo: requirements

### 5.1 The list of changes

- **UND-001.** The hub must keep one change record for each action that a person, an agent or the hub makes through it
  and that changes state. The record names the audit entry, the actor kind (LOG-012), the target, the time, the word of
  Section 4 and the state of the undo.
- **UND-002.** Each mutation of the hub API and each work type must have its word in one table in the code, which is the table of UI-033. A test
  must fail when a mutation has no word. A new mutation that nobody judged is **None**.
- **UND-003.** The client must show the word before the action runs, where the action already has a dialog or a card.
  It must not add a dialog for this purpose (THR-109: "in place of a question").
- **UND-004.** The list of changes must show the changes of all devices in one order of time, with filters for the
  device, the actor and the word. The same list, with the filter set, shows on the page of a device and beside a thread.
- **UND-005.** The changes of one turn of an agent must show as one group, with one summary that the hub makes from the
  records. Text that an agent wrote is shown as text of the agent, and never as the fact (THR-110).
- **UND-006.** A change that Anima.ing did not make is not in the list. The page must say so in one line.

### 5.2 The earlier state

- **UND-007.** For an Exact action, the hub must keep the earlier state in the same transaction as the change. If it
  cannot keep the state, the change must fail.
- **UND-008.** The earlier state must be encrypted as SEC-003 says for credentials, in a table of its own. It must not
  go in the audit log, an event, a process log or an answer of the API.
- **UND-009.** The earlier state must not hold a password, a private key or a token that the change replaced or
  removed. An undo of such a change leaves the secret field empty and asks the person to type it. OD-UND5 asks this.
- **UND-010.** The hub must delete the earlier state after the time of OD-UND4. The word of the change then becomes
  None, with the reason "too old". The audit entry stays for its own period (LOG-006).

### 5.3 The undo itself

- **UND-011.** An undo must first show what it will change and what it will lose. For an Exact action with no loss,
  one press is sufficient, and the result has its own Undo.
- **UND-012.** An undo is a new change with its own audit entry and its own change record. It must not alter or remove
  the first entry (LOG-006). Thus an undo can be undone.
- **UND-013.** If the target changed after the change, the undo must stop and show the two versions. The person can put
  back only the fields that nothing changed since, or stop. The hub must never replace a later change in silence.
- **UND-014.** An undo must check the permission of the actor at the time of the undo. It needs the same permission as
  the action that it does. A permission that the actor had earlier is not sufficient.
- **UND-015.** An undo of a group goes from the newest change to the oldest one. It stops at the first change that it
  cannot put back, and shows which are done and which are not. The interface must not call a partial result complete.
- **UND-016.** The undo of a **create** removes the thing. It must first say what else goes with it, for example the
  results that a new check collected.
- **UND-017.** An undo must work without the agent that made the change and without a model.
- **UND-018.** Each function has the `anima` command and the MCP tool, in the order of CMD-030. For an MCP tool, the
  states allow, ask and off apply (MCP-002).

### 5.4 The first version

- **UND-019.** The first version must give Exact undo for the create and the edit of these six kinds: checks,
  maintenance windows, web interfaces, places, project groups and reminder rules. It includes the pause of a check.
- **UND-020.** The first version must show all other actions in the list, with their true word and no Undo button,
  unless a way back exists already. Then the row opens that way back (`application_back`, the restore of files, the
  rollback of a rollout).
- **UND-021.** The first version does not undo a **delete**. The delete of a device also deletes its credentials,
  checks, heartbeats and metrics (DEV-015), so its undo needs a delayed delete (Section 5.5).

### 5.5 After the first version

- **UND-022.** A delete of a device, a check or a bot becomes a removal: the thing stops at once and leaves the lists,
  and the hub deletes it after the time of OD-UND4. A credential is deleted at once, as today. This changes DEV-015,
  so it needs a ruling.
- **UND-023.** The undo of the data of an application is the switch to a verified copy of task H192. This proposal adds
  no second way. It adds only the row in the list.
- **UND-024.** A secret, a trust decision (a host key, a certificate) and a payment never get an Undo that acts by
  itself. Their row opens the page where the person can act.

## 6. Rehearsal: requirements

### 6.1 What a rehearsal is

- **RHR-001.** A rehearsal must make a copy of the target, do the change on the copy, check the copy, and give a report.
  It must not change the real target or a route to it.
- **RHR-002.** The report must hold facts that Anima.ing measured: the versions before and after, the health, the time
  of each step, the errors, the disk that it used, and what it did not test. A summary that a model writes is optional
  and is marked as such.
- **RHR-003.** The report must say "The copy passed", never "This is safe". A copy does not have the load, the visitors or
  the outside connections of the real thing.
- **RHR-004.** Apply must do exactly what was rehearsed: the same image digests, the same configuration and the same
  machine. If one of them changed, or the report is older than 24 hours, Apply must offer a new rehearsal.
- **RHR-005.** Apply is a normal change with its normal permission. A rehearsal that passed gives no permission.
- **RHR-006.** A person can apply without a rehearsal. A rehearsal is an offer, not a gate (OD-UND6).

### 6.2 The copy must not act on the world

A copy of a live application can send a real email, charge a real card or run a real scheduled job a second time. This
is the largest risk of this proposal.

- **RHR-007.** A copy must have no connection to the internet, the VPN, the local network or a different application.
  Its services can reach only each other. This is the default and has no switch in the first version.
- **RHR-008.** A copy must have no public or private route. Only Anima.ing can read its health.
- **RHR-009.** An application that cannot start without the internet gives the result "Cannot be rehearsed", with the
  reason. It must not get the internet as a fallback.
- **RHR-010.** The copy holds real data and real secrets. It must stay on the machine of the application, and it gets
  the same file permissions. An agent must not read its content through the rehearsal.
- **RHR-011.** Before it starts, the hub must check that the machine has the disk and the memory for the copy, with a
  reserve. If not, it refuses, and the real application is not touched.
- **RHR-012.** The copy must be deleted at the end, after a failure, and after a restart of the daemon in the middle. The
  report stays.

### 6.3 The first rehearsal: the update of an application

- **RHR-013.** The first rehearsal is `application_apply` of one application that Anima.ing installed, on its own
  machine, into the isolated places of the H175 design. It must show how long the application stops while its data is
  copied, before the person starts it.
- **RHR-014.** It must pass only when the new version starts on the copied data, its health is good for the wait of
  HOST-033, and it is still good after one restart.
- **RHR-015.** After an update that was rehearsed, the list of changes must link the report to the change.

## 7. Restore points for shell commands

This is the part that makes R-936 safer, and it is the hardest. It is a direction only, with no requirement yet.

| Machine | Possible restore point | Limit |
| --- | --- | --- |
| A virtual machine on Proxmox | A snapshot through its API | Needs the account of the person; memory and disk cost |
| A cloud server | A snapshot at the provider | Slow, and it costs money; each provider is different |
| Linux on Btrfs or ZFS | A snapshot of the file system | Only the volumes that are on it; the daemon has no such right today |
| Linux on ext4, macOS, Windows | None that is good enough to promise | The word stays None |

A restore point puts the full machine back, also the good changes of the same hour. Thus it is for a disaster and not
for a normal undo. For a normal undo of a command, the better answer is a rehearsal: the agent runs its commands on a
temporary machine, and the person sees the result. A spike (task UR8) must test this before anyone writes requirements.

## 8. What the person sees

1. An agent changes three checks and restarts one container. Below its answer is one line: **"4 changes on 2 devices. 3 can
   be undone."** The line opens the list.
2. The person presses **Undo** on one check. It goes back at once, and the button becomes **Redo**.
3. A second person changed the same check in the meantime. The undo stops and shows the two versions.
4. An update of an application waits. The card has **Try it on a copy** beside **Update**.
5. The report says: "The copy passed. It started in 14 seconds on your data. Not tested: email and sign-in with Google,
   because the copy has no internet." The person presses **Update**.

A mockup comes after the approval of the direction and before the build of a screen (PLN-018, PLN-019).

## 9. Security

- The table of earlier states is new and valuable: it holds old configurations. UND-008 to UND-010 limit it.
- An undo can remove a protection, for example put back an open web interface. UND-014 and the preview of UND-011 apply.
- An agent that makes a bad change could hide it with an undo. UND-012 keeps the two entries.
- The text of a device or an agent in the list is not trusted. It is shown as text only.
- The isolation of a copy (RHR-007 to RHR-010) needs a security review by a separate reviewer before the merge.
- The work changes K1 and K2 for undo, and K10 for a rehearsal. Each change needs its own ruling (CON-001).

## 10. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| UR0 | Correct the state of TH42 and TH44 in [agent-threads.md](agent-threads.md) from the code | Nothing | Not started |
| UR1 | The table of words for each mutation and work type, with its test (UND-002). It shows how much of Anima.ing is Exact today | Approval of Section 4 | Not started |
| UR2 | The text for K1 and K2: the change record and the encrypted earlier state | UR1, OD-UND4, OD-UND5 | Not started |
| UR3 | Undo for **checks** only, in the hub, the command and the MCP tool | UR2 and its ruling | Not started |
| UR4 | The other five kinds of UND-019 | UR3 | Not started |
| UR5 | The mockup, then the list of changes and the line below an answer of an agent | UR3 | Not started |
| UR6 | The rehearsal of an update of an application: the K10 text, then the code | H191, H189, H61, H190; OD-UND7 | Not started |
| UR7 | The delayed delete of UND-022 | UR4; a ruling on DEV-015 | Not started |
| UR8 | A spike: an agent rehearses commands on a temporary machine, on disposable machines only | OD-UND8 | Not started |

**The smallest useful version is UR1 to UR3 and the list of UR5.** UR1 has value by itself: it is the first true count
of what Anima.ing can put back.

## 11. How we know that it works

- For each of the six kinds, a test makes a random change and an undo, and compares each field with the first state.
- A test changes the target between the change and the undo. The undo must stop each time.
- A test searches each log and each API answer for a secret of an earlier state. It must find none.
- For a rehearsal, a test application tries to reach the internet, the VPN, the local network and a different
  application. Each try must fail.
- A test stops the daemon at each step of a rehearsal. The real application must be unchanged, and no copy stays.
- A human check: a person who did not build it finds and undoes a wrong change of an agent, with no help.

Stop the work after UR5 if the operator does not use Undo in four weeks of normal work. Then the list stays, and the
rehearsal must prove its value by itself.

## 12. Not in this proposal

- A full backup of a machine, and the scheduled copies of applications ([hosting-scheduled-copies.md](hosting-scheduled-copies.md)).
- The copy of the hub database ([coordinator-standby.md](coordinator-standby.md)).
- An undo of a change that a person made outside Anima.ing.
- Repairs that Anima.ing makes by itself. They can use the two functions later; R-249 has its own conditions.

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-UND1 | Does this work get a row of its own in the priority order? | (A) Yes, tier 3, after the device manager and Code; only UR0 and UR1 can start earlier. (B) No, it stays in row 4.24. (C) Yes, tier 1. Recommendation: A | Open |
| OD-UND2 | Do you approve the four words of Section 4 and the rule that each action must have one? | (A) Yes. (B) Two words only: "Can undo" and "Cannot undo". Recommendation: A in the code; the screen can use shorter text | Open |
| OD-UND3 | Can an agent undo without your press? | (A) Only the changes of its own thread. (B) Any change that its key permits. (C) Never. Recommendation: A, because an agent that finds its own error must be able to correct it | Open |
| OD-UND4 | How long does the hub keep an earlier state and a removed thing? | (A) 30 days. (B) 7 days. (C) As long as the audit log. Recommendation: A | Open |
| OD-UND5 | Does an undo bring back an old password or key? | (A) No, you type it again. (B) Yes, from an encrypted copy. Recommendation: A, because a replaced secret is often replaced for a reason | Open |
| OD-UND6 | Is a rehearsal an offer or a condition? | (A) An offer for each update. (B) A condition when an agent starts the update. (C) A condition always. Recommendation: A now; B for updates that no person starts, when they exist (R-249) | Open |
| OD-UND7 | Where does the data of a rehearsal come from? | (A) A new copy, with a short stop of the application that the screen names first. (B) The last scheduled copy, with its age shown, when scheduled copies exist. (C) A copy while the application runs. Recommendation: A first, B later; not C, because such a copy can be broken | Open |
| OD-UND8 | Can the spike UR8 rent machines on your own cloud account? | (A) Yes, with a cap that you name. (B) Only on your own hardware. Recommendation: B | Open |
