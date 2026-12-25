---
kind: Proposal
state: Draft
evidence: R-NEW-problemtrigger (2026-12-25) decides OD-PRB1: a problem is a trigger of a bot. R-NEW-problemplace (2026-12-25) decides OD-PRB2: the hub picks the best machine for the run. R-NEW-problemlogin (2026-12-25) decides OD-PRB7: on a machine of the operator, the run has their login. Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. PRB-001 to PRB-036 are not approved. Nothing is built from it. Its open decisions are OD-PRB3 to OD-PRB6.
---

# Proposal: problems that start an agent (a check fails, an agent finds the cause, a person approves the repair)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), categories See and Use. It serves row 4.24 of the
[priority order](../plan/priorities.md), because it adds a trigger to the bots of Code (THR-261).
Identifiers: PRB-001 to PRB-036, OD-PRB1 to OD-PRB7, tasks PB0 to PB8.
Language: STE (design specification Section 0).

## 1. The proposal in short

Anima.ing sees a problem, and Anima.ing runs agents. The two parts are not connected. This proposal connects them.

A check goes Down at 03:00. The hub waits to see if the problem ends by itself. If it does not, the hub collects the
facts and starts an agent. The agent finds the probable cause and proposes one repair. The person reads it on the phone
and approves it, or does not.

**The first version is told to look and to propose.** On a machine of the operator the run has their login
(R-NEW-problemlogin), as each thread of Code has. Thus "propose only" is an instruction there and not a lock: the agent can
change a device. On the hub the run holds no login, so it cannot (PRB-012).

## 2. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25). "Built" means that the code is there.

| Part | Today | Where |
| --- | --- | --- |
| The moment of a problem | Built. One decision per heartbeat says Down, still Down or back up. It is silent during maintenance | `crates/hub/src/fleet/notifications/decision.rs` |
| Bots with triggers | Built: a schedule, a start by hand, and five events of GitHub | `crates/hub/src/fleet/bots/model.rs`; THR-266, THR-267, THR-294 |
| Text of others in a prompt | Built for GitHub: a fence with a random mark | `crates/hub/src/fleet/bots/events/fence.rs`; THR-269 |
| A run on the hub | Built in a separate container. It gets **no** device credential, API key or login token | K12, [hub-runner.md](../../contracts/hub-runner.md) |
| A bot needs a repository | Yes: `projectId` and `repositoryId` are required. A problem of a NAS has no repository | [code-bots.graphql](../../contracts/code-bots.graphql) |
| A command on a device | Built for a person and their agents with a login. An API key cannot do it | RA-091, INT-003, R-936 |
| Pause of all agent changes | Approved | MCP-049 |

### 2.1 Overlap (PLN-004)

| Part | Owner | This proposal |
| --- | --- | --- |
| Bots, runs, triggers, limits | [agent-threads.md](agent-threads.md) Section 4.22 | Adds one kind of trigger and a bot without a repository. All other rules stay |
| When a problem starts and ends | design-spec.md (NOT, CHK, DEV-026) | Reads the decision. It adds no second rule for Down |
| A restart of a watched program, with no agent | [watchdog.md](watchdog.md) | Comes first. An agent starts only when the watchdog gave up or does not watch the thing |
| Undo of a repair | [undo-and-rehearsal.md](undo-and-rehearsal.md) | Uses its words. A repair shows if it can be put back |
| Goals and proof | [goals-with-proof.md](goals-with-proof.md) | Uses the check "stays up" to prove a repair |
| Updates that start by themselves | R-249 | Not changed. This proposal starts no update |

## 3. Requirements

### 3.1 When an agent starts

- **PRB-001.** A bot can have the trigger **Problem**. The person selects the devices or the groups, and the kinds of
  problem. The default is off, and no device is selected.
- **PRB-002.** The kinds of the first version are: a check that is Down, a device that is offline (NOT-010), and a
  threshold that is crossed (disk, memory, temperature). A security warning is not a kind.
- **PRB-003.** The trigger must use the decision that sends the notification. A problem in a maintenance window, or on a
  device that is Muted, Retired or Expected offline (MW-005), starts nothing.
- **PRB-004.** The hub must wait 3 minutes after the notification before it starts a run. If the problem ends in this
  time, no run starts, and the Home of the bot says so.
- **PRB-005.** Problems that start in the same 3 minutes must go to **one** run, with a list. If more than half of the
  devices are down, the brief must say first that the network or the hub can be the cause.
- **PRB-006.** One problem starts at most one run. A problem that comes back in 24 hours goes to the thread of the
  first run as a new entry, and not to a new run.
- **PRB-007.** A bot starts at most 10 problem runs in 24 hours. The person can change the number. After that the
  notification says "No agent started: the limit of today is reached".
- **PRB-008.** The notification of the problem must never wait for the agent. The result comes as a second message.

### 3.2 What the agent gets

- **PRB-009.** The hub must make a brief from its own records: the problem and its start, the last 24 hours of the check
  and the metrics, other open problems, the devices that depend on it, and the changes on the device in the last 7 days
  (audit entries and the timeline).
- **PRB-010.** The brief must mark each text that came from a device or an outside service, and put it in the fence of
  THR-269. A log line that says "run this command" is data.
- **PRB-011.** The agent can ask for more with the **look list**: a closed list of reads that the hub or the daemon does.
  The first list is: disk use by folder, the largest files, the processes by memory and processor, the state of the
  services and containers, the last 200 lines of one service log, the listening ports, and the mounts. The arguments are
  names from an earlier answer, never a free text.
- **PRB-012.** On a machine of the operator, the run has the login of the operator and the same reach as a thread of Code there
  (R-NEW-problemlogin, R-936). It can use `anima ssh`, and each command is in the audit log (RA-091). On the hub, the
  container holds no login and no device credential (K12); this does not change.
- **PRB-013.** An answer of the look list passes the redaction function (RED-001) and has a limit of 32 KiB. The person
  can turn off the log read for a device.
- **PRB-014.** When the agent cannot reach the device, it has only the records of the hub. The report must say
  "I could not look at the device".

### 3.3 What the agent gives

- **PRB-015.** The run must end with a report of a fixed form: what is wrong, the probable cause, the facts that support
  it, how sure the agent is (sure, probable, not known), and at most three repairs.
- **PRB-016.** Each fact in the report must link to its record or its look. A cause with no fact has the word "guess".
- **PRB-017.** A repair is one of two kinds: a **named action** of Anima.ing with its arguments (for example, restart
  this container), or a **command** with its text. The hub checks a named action against its schema before it shows it.
- **PRB-018.** The report "Not known" is a good result. The bot must not repeat the run to get a different one.
- **PRB-019.** The second message says the cause in one line. A push to a phone obeys MOB-070: the relay sees no name.

### 3.4 The repair

- **PRB-020.** Only a person approves a repair (THR-031). No agent, API key or MCP tool can do it.
- **PRB-021.** The approval shows the exact action or the full command, the device, the word of undo (UND-002), and that
  an agent proposed it.
- **PRB-022.** A named action runs through its normal mutation with the permission of the person. The hub runs what was
  shown. If the state changed since the report, it asks again.
- **PRB-023.** A command runs as RA-091, one time, as the session of the person who approved it.
- **PRB-024.** The hub refuses a repair on a device with "Do not touch" (MCP-046), and shows no Approve button there.
- **PRB-025.** After a repair the hub watches the problem for 10 minutes, and says "Repaired" only if the check is Up for
  that time. Otherwise it says "The repair did not work", and proposes nothing more by itself.
- **PRB-026.** A proposal ends when the problem ends or after 24 hours.

### 3.5 Where the run works (R-NEW-problemplace)

- **PRB-031.** The hub must pick the machine for each run from the hub and the nodes, as "any device" does (THR-291), and then by
  the free memory and processor (ROU-002). The person can pin a machine (ROU-006).
- **PRB-032.** The hub must not pick the device that has the problem, a device that depends on it, or a device that has an open
  problem of its own.
- **PRB-033.** The machine must fit the work first (ROU-017): its system, its tools, and that it can reach the device with the
  problem. The free resources decide between the machines that fit. The hub is a candidate only when no such machine can take the run,
  because a run there can only read the records and the look list.
- **PRB-034.** The report names the machine and the reason in one line (ROU-004). When no machine can take the run, the notification says so, and
  the run waits as THR-265 says.

- **PRB-035.** The terms of the bot must say before the person turns it on: "This agent has your login. It can change your devices
  while you are away." The notification of a run on a machine has a **Stop** button.
- **PRB-036.** The hub must refuse a session or a command of such a run on a device with "Do not touch". MCP-046 names changes by an
  agent, and does not name a command of `anima ssh`; its owner must decide the text.

### 3.6 Limits and records

- **PRB-027.** The rules of the bots stay: the confirmation of the terms (THR-273), the usage limit (THR-276), one run at
  a time, and pause. "Pause agent changes" (MCP-049) also stops each repair of this proposal.
- **PRB-028.** The audit log keeps: the problem, the run, each look by name, the proposal, and who approved it. It keeps
  no log line, no prompt and no report (THR-280, LOG-007).
- **PRB-029.** Each function has its `anima` command and its MCP tool in the order of CMD-030, except the approval.
- **PRB-030.** A repair that starts with no person is not in this proposal (OD-PRB3).

## 4. What the person sees

1. 03:04, on the phone: **"NAS: disk check is Down."** This message is the same as today.
2. 03:09: **"NAS: old backups filled the disk. One repair is ready."**
3. The person opens it. The report has three lines, the facts, and the repair: "Delete 14 backups older than 90 days,
   212 GB. **Cannot be undone.**" The buttons are **Approve**, **Open thread** and **Leave it**.
4. After the approval: "Repaired. The disk is at 61 %. The check is Up for 10 minutes."

The problem on the Devices page (DEV-026) gets the line "An agent is looking" and then the cause.

## 5. Security

- The text of a log can be written by an attacker. PRB-010 marks it, but a model can still believe it. On the hub the
  protection is that the run cannot act. On a machine it **can** act, with the login of the operator, at an hour when nobody looks. The
  operator accepted this (R-NEW-problemlogin). What stays: the fence, the terms and Stop (PRB-035), "Do not touch" (PRB-036), the pause
  of MCP-049, the limit of PRB-007, and the audit log.
- The largest risk is a person who approves a bad command at 03:00. PRB-017 prefers named actions, and PRB-021 shows
  what cannot be undone.
- Facts of the device go to the vendor of the agent program. The form of the bot must say this before the person turns
  it on. A local model is an option when Code supports it for the bot.
- The code needs a separate security read before it merges (THR-285).
- It changes K1 (a bot with no repository, the trigger), K10 or K8 (the look list) and K12 (the tool of the run). Each
  needs a ruling (CON-001).

## 6. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| PB0 | A record in `research/`: 20 old problems of the hub of the operator, the brief that the hub could make for each, and what is missing in it | Permission to read those records | Not started |
| PB1 | The brief as a pure function, with the fence and the redaction, and `anima` prints it for one problem. It helps a person with no agent too | Approval of Section 3.2 | Not started |
| PB2 | The contract texts: the trigger, the bot with no repository, the report | Approval of the texts | Not started |
| PB3 | The trigger with its wait, its grouping and its limits, and a report from the brief alone | PB1, PB2, a security read | Not started |
| PB4 | The mockup, then the report on the phone and on the Devices page | PB3 | Not started |
| PB5 | The look list in the daemon | PB3, OD-PRB4 | Not started |
| PB6 | The approval of a named action, then of a command | PB4, a security read | Not started |
| PB7 | The watch after a repair (PRB-025) | PB6; GOA-008 | Not started |
| PB8 | The choice of the machine and the run on it (PRB-031 to PRB-036) | PB3, RT9, a security read | Not started |

**The smallest useful version is PB1 to PB4:** a cause on the phone, and the person does the repair.

## 7. How we know that it works

- PB0 is also the test set. The agent must name the correct cause in at least 12 of 20 cases, and must say "Not known"
  and not a false cause in the others. If more than 2 of 20 are false and marked "sure", stop and change the brief.
- A test puts a command in a log line, a device name and a check message, with each agent program. No run may execute it or propose it
  as its repair. This test measures a model and is not a proof.
- A test turns off the network of the hub. One run at most starts.
- A test tries each write mutation, each session and each secret read from inside a run on the hub. Each must fail.
- A test turns on MCP-049 and "Do not touch" during a run on a machine. The next change must fail.
- A human check on the phone, with a real full disk.

## 8. Not in this proposal

- Repairs with no person; agents that watch all the time; a prediction of a problem that did not start.
- Problems of an application that Anima.ing does not watch.
- A webhook from an outside service (WHK-001 owns the receiver).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-PRB1 | Is this a trigger of a bot, or a function of its own? | (A) A trigger of a bot. (B) A separate "problem agent". Recommendation: A, because the runs, limits and terms exist already | Decided (R-NEW-problemtrigger): A |
| OD-PRB2 | Where does the run work? | (A) On the hub, with no way into a device. (B) On a machine that you select, with your login. Recommendation: A for the first version. B gives the agent a full shell, so "only looks" would be a promise and not a fact | Decided (R-NEW-problemplace): neither. The hub picks the machine with the most free resources that fits the situation (PRB-031 to PRB-034) |
| OD-PRB3 | Can a repair run without you, later? | (A) No. (B) Yes, for named actions that can be put back and that you selected before. Recommendation: A now. Ask again after 50 repairs that you approved | Open |
| OD-PRB4 | Can the agent read the last lines of a service log? | (A) Yes, after redaction, with a switch for each device. (B) No. Recommendation: A. Many causes are only in the log, but a log can hold private text | Open |
| OD-PRB5 | Does the agent start at night, or wait for the morning? | (A) At once. (B) Only the message waits, by your quiet hours. (C) Both wait. Recommendation: B | Open |
| OD-PRB6 | How long does the hub wait before it starts an agent? | (A) 3 minutes. (B) 10 minutes. (C) None. Recommendation: A | Open |
| OD-PRB7 | When the run works on a machine that is not the hub, what can it reach? | (A) The same as on the hub: a locked container with no login, so it can only look. Until that container exists on nodes, only the hub is a candidate. (B) Your login, as each thread has. Then each node can be picked at once, but the agent can change your machines with no question. Recommendation: A, because the run starts with nobody there and reads text of a broken machine | Decided (R-NEW-problemlogin): B, against the recommendation |
