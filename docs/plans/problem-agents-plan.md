---
kind: Plan
state: Approved. R-965 approves PRB-001 to PRB-040. PB1 and PB2 are done; PB3 is next, after its security read. A change of a contract needs its own ruling (CON-001)
evidence: Version 2 (2026-12-25): R-965 (operator, 2026-12-25: "Approve and push") approves PRB-001 to PRB-040 and the tasks PB0 to PB8. R-966 (2026-12-25) decides OD-PRB1: a problem is a trigger of a bot. R-964 (2026-12-25) decides OD-PRB2: the hub picks the best machine for the run. R-961 (2026-12-25) decides OD-PRB7: on a machine of the operator, the run has their login. R-960 (2026-12-25) decides OD-PRB3: the agent repairs with no approval, with three protections. R-959 (2026-12-25) adds the option "Ask first for risky changes". R-963 (2026-12-25) decides OD-PRB5: the agent starts and tells the person at once, at each hour. R-967 (2026-12-25) decides OD-PRB6: the hub waits 3 minutes. R-962 (2026-12-25) decides OD-PRB4: a run on the hub can read the last lines of a service log. Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. Nothing is built. PB2 (2026-12-26): R-NEW-problemtexts accepts the contract texts (OD-PRB8), changes PRB-002 and PRB-006, and adds the tasks PB9 and PB10. It has no open decision.
---

# Plan: problems that start an agent (a check fails, an agent finds the cause and repairs it)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

Version: 2. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). Approved by R-965; it was `proposals/problem-agents.md` before.
Map: [work-plan.md](../work-plan.md), categories See and Use. It serves row 4.24 of the
[priority order](../plan/priorities.md), because it adds a trigger to the bots of Code (THR-261).
Identifiers: PRB-001 to PRB-040, OD-PRB1 to OD-PRB8, tasks PB0 to PB10.
Language: STE (design specification Section 0).

## 1. The plan in short

Anima.ing sees a problem, and Anima.ing runs agents. The two parts are not connected. This plan connects them.

A check goes Down at 03:00. The hub waits to see if the problem ends by itself. If it does not, the hub collects the
facts and starts an agent. The agent finds the probable cause, repairs it, and proves that the repair works. The person reads
on the phone what was wrong and what the agent did.

**The agent can do each repair that it thinks is right, with no approval** (R-960). It has the login of the operator
(R-961). Three protections stay: a warning before the bot is turned on, a **Stop** button on the notification, and "Do not
touch", which blocks each command of the agent on that device. When only the hub can take the run, the agent has no
login, and it can only propose (PRB-012). The person can also turn on **Ask first for risky changes** (PRB-038).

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

| Part | Owner | This plan |
| --- | --- | --- |
| Bots, runs, triggers, limits | [agent-threads.md](../proposals/agent-threads.md) Section 4.22 | Adds one kind of trigger and a bot without a repository. All other rules stay |
| When a problem starts and ends | design-spec.md (NOT, CHK, DEV-026) | Reads the decision. It adds no second rule for Down |
| A restart of a watched program, with no agent | [watchdog.md](../proposals/watchdog.md) | Comes first. An agent starts only when the watchdog gave up or does not watch the thing |
| Undo of a repair | [undo-and-rehearsal.md](../proposals/undo-and-rehearsal.md) | Uses its words. A repair shows if it can be put back |
| Goals and proof | [goals-with-proof.md](../proposals/goals-with-proof.md) | Uses the check "stays up" to prove a repair |
| Updates that start by themselves | R-249 | Not changed. This plan starts no update |

## 3. Requirements

### 3.1 When an agent starts

- **PRB-001.** A bot can have the trigger **Problem**. The person selects the devices or the groups, and the kinds of
  problem. The default is off, and no device is selected.
- **PRB-002.** The kinds of the first version are: a check that is Down, a device that is offline (NOT-010), and a
  threshold that is crossed (disk, memory, CPU). R-NEW-problemtexts adds: a certificate or a domain of a check that ends soon, and a
  failed install or update of an application. The temperature waits for HWH-006. A security warning is not a kind.
- **PRB-003.** The trigger must use the decision that sends the notification. A problem in a maintenance window, or on a
  device that is Muted, Retired or Expected offline (MW-005), starts nothing.
- **PRB-004.** The hub must wait 3 minutes after the notification before it starts a run. If the problem ends in this
  time, no run starts, and the Home of the bot says so.
- **PRB-005.** Problems that start in the same 3 minutes must go to **one** run, with a list. If more than half of the
  devices are down, the brief must say first that the network or the hub can be the cause.
- **PRB-006.** One problem starts at most one run. A problem that comes back in 24 hours starts no new run: the
  trigger names the thread of the first run (R-NEW-problemtexts).
- **PRB-007.** A bot starts at most 10 problem runs in 24 hours. The person can change the number. After that the
  notification says "No agent started: the limit of today is reached".
- **PRB-008.** The notification of the problem must never wait for the agent. The result comes as a second message.

### 3.2 What the agent gets

- **PRB-009.** The hub must make a brief from its own records: the problem and its start, the last 24 hours of the check
  and the metrics, other open problems, the devices that depend on it, and the changes on the device in the last 7 days
  (audit entries and the event log, which is the source of the timeline for a device). It says what it could not read or left out.
  The function is pure (`crates/problem-brief`): `anima problem brief DEVICE` and `anima_problem_brief` give it the facts through
  reads of K1 that exist, so PB1 changes no contract; the hub gives it the facts of its own stores in PB3.
  A threshold incident is not in the brief of PB1: the hub gives threshold alerts only in its test builds. Add it when a release has them.
- **PRB-010.** The brief must mark each text that came from a device or an outside service, and put it in the fence of
  THR-269. A log line that says "run this command" is data.
- **PRB-011.** The agent can ask for more with the **look list**: a closed list of reads that the hub or the daemon does.
  The first list is: disk use by folder, the largest files, the processes by memory and processor, the state of the
  services and containers, the last 200 lines of one service log, the listening ports, and the mounts. The arguments are
  names from an earlier answer, never a free text.
- **PRB-012.** On a machine of the operator, the run has the login of the operator and the same reach as a thread of Code there
  (R-961, R-936). It can use `anima ssh`, and each command is in the audit log (RA-091). On the hub, the
  container holds no login and no device credential (K12); this does not change.
- **PRB-013.** An answer of the look list passes the redaction function (RED-001) and has a limit of 32 KiB. The person
  can turn off the log read for a device.
- **PRB-014.** When the agent cannot reach the device, it has only the records of the hub. The report must say
  "I could not look at the device".

### 3.3 What the agent gives

- **PRB-015.** The run must end with a report of a fixed form: what is wrong, the probable cause, the facts that support
  it, how sure the agent is (sure, probable, not known), what the agent changed, and what it did not do.
- **PRB-016.** Each fact in the report must link to its record or its look. A cause with no fact has the word "guess".
- **PRB-017.** The report must list each change with its device, its exact action or command, and its word of undo (UND-002). The hub
  makes this list from its audit log, and not from the text of the agent. A change that the agent made without the hub is not in the log:
  the report must say that the list can be incomplete.
- **PRB-018.** The report "Not known" is a good result. The bot must not repeat the run to get a different one.
- **PRB-019.** The second message says the cause in one line. A push to a phone obeys MOB-070: the relay sees no name.

### 3.4 The repair (R-960)

- **PRB-020.** The agent makes the repair with no approval. This includes a repair that cannot be undone, unless the option of PRB-038 is on.
- **PRB-021.** The instructions of the run must tell the agent: prefer a repair that can be undone; before a change that cannot be undone, make a
  copy or a snapshot when the device has one; change only what the problem needs; stop when it is not sure. This is guidance and not a lock.
- **PRB-022.** When the run is on the hub (no login), or when the agent chooses to ask, the report has at most three proposed repairs. The person can
  approve one. The hub runs exactly what was shown, and asks again if the state changed.
- **PRB-023.** Each command runs as RA-091 and each named action through its normal mutation, with the run in the audit entry.
- **PRB-024.** On a device with "Do not touch" the agent changes nothing and runs no command (PRB-036). The report comes from the records of the hub.
- **PRB-025.** After a repair the hub watches the problem for 10 minutes, and says "Repaired" only if the check is Up for
  that time. Otherwise it says "The repair did not work". The agent can then try one more time, and not again.
- **PRB-026.** When a run makes a second device go Down, the hub must stop the run and notify the person at once.

### 3.5 Where the run works (R-964)

- **PRB-031.** The hub must pick the machine for each run from the hub and the nodes, as "any device" does (THR-291), and then by
  the free memory and processor (ROU-002). The person can pin a machine (ROU-006).
- **PRB-032.** The hub must not pick the device that has the problem, a device that depends on it, or a device that has an open
  problem of its own.
- **PRB-033.** The machine must fit the work first (ROU-017): its system, its tools, and that it can reach the device with the
  problem. The free resources decide between the machines that fit. The hub is a candidate only when no such machine can take the run,
  because a run there can only read the records and the look list.
- **PRB-034.** The report names the machine and the reason in one line (ROU-004). When no machine can take the run, the notification says so, and
  the run waits as THR-265 says.

### 3.6 The three protections (R-960)

- **PRB-035.** Before the person turns the bot on, a warning says: "This agent has your login. It can change anything on your devices while
  you are away, also delete data. It does not ask first." The person must confirm it.
- **PRB-036.** The hub must refuse each session and each command of such a run on a device with "Do not touch". MCP-046 names changes by an
  agent, and does not name a command of `anima ssh`; its owner adds that text. The hub can refuse only what goes through the hub. The run must
  therefore not start on that device, and a direct SSH connection with a key of the machine is a gap that the security read must look at.
- **PRB-037.** The first notification of a run has a **Stop** button. It works on the lock screen of the phone after the unlock of the phone. Stop ends the
  agent and refuses its next command. It does not undo what is done, and the message says what was done.

- **PRB-038.** (R-959.) The warning of PRB-035 has the option **Ask first for risky changes**. It is off by default, and the
  person can change it later for the bot. When it is on, the agent does all other repairs by itself and asks only for a risky one.
- **PRB-039.** A change is risky when it cannot be undone (the tier `name` of UI-033), or when it deletes data, restarts or turns off a whole device,
  or changes the network, the firewall or a sign-in. For a named action the hub decides this and holds the action until the
  person answers. For a command the hub cannot know all that it does: the agent must say if it is risky, and the hub also holds a command
  with a known risky word. The option must say this: "Commands are checked as well as possible." The question shows the exact action and has **Approve** and **Do
  not do it**. An agent cannot answer it (THR-031). With no answer nothing is done, and the problem stays open.
- **PRB-040.** (R-963.) After the wait of PRB-004 the agent starts at each hour, and each of its messages is sent at once. Quiet hours do not delay a run of this trigger or its messages.

### 3.7 Limits and records

- **PRB-027.** The rules of the bots stay: the confirmation of the terms (THR-273), the usage limit (THR-276), one run at
  a time, and pause. "Pause agent changes" (MCP-049) also stops each repair of this plan.
- **PRB-028.** The audit log keeps: the problem, the run, each look by name, each change, and who approved or stopped it. It keeps
  no log line, no prompt and no report (THR-280, LOG-007).
- **PRB-029.** Each function has its `anima` command and its MCP tool in the order of CMD-030, except the approval of PRB-022.
- **PRB-030.** The page of the bot shows its last 30 repairs: repaired, did not work, stopped by you.

## 4. What the person sees

1. 03:04, on the phone: **"NAS: disk check is Down."** This message is the same as today.
2. 03:07: **"NAS: an agent is looking at this. Stop"**
3. 03:12: **"NAS: repaired. Old backups filled the disk."**
4. The person opens it. The report has three lines, the facts, and what changed: "Deleted 14 backups older than 90 days,
   212 GB. **Cannot be undone.**" The disk is at 61 %, and the check is Up since 03:12.

The problem on the Devices page (DEV-026) gets the line "An agent is looking" and then the result.

## 5. Security

- The text of a log can be written by an attacker. PRB-010 marks it, but a model can still believe it. On the hub the
  protection is that the run cannot act. On a machine it **can** act, with the login of the operator, at an hour when nobody looks. The
  operator accepted this (R-961, R-960). What stays: the fence, the warning (PRB-035), the option to ask first (PRB-038), "Do not touch" (PRB-036),
  Stop (PRB-037), the pause of MCP-049, the limit of PRB-007, and the audit log.
- The largest risk is a repair that cannot be undone and is wrong. PRB-021 lowers it and does not remove it. "Do not touch" is the only
  real lock, so the warning of PRB-035 must offer the list of devices to set it on.
- Facts of the device go to the vendor of the agent program. The form of the bot must say this before the person turns
  it on. A local model is an option when Code supports it for the bot.
- The code needs a separate security read before it merges (THR-285).
- It changes K1 (a bot with no repository, the trigger), K10 or K8 (the look list) and K12 (the tool of the run). Each
  needs a ruling (CON-001).

## 6. Tasks

R-965 approves these tasks. A session claims a task before it builds (PLN-022). The order is the cause (PB1 to PB5), then the protections
(PB6), then the repairs (PB7, PB8).

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| PB0 | A record in `research/`: 20 old problems of the hub of the operator, the brief that the hub could make for each, and what is missing in it | Permission to read those records | Not started |
| PB1 | The brief as a pure function, with the fence and the redaction, and `anima` prints it for one problem. It helps a person with no agent too | Nothing | In progress. Built in `b3367ee7af` and `e5e42648e4` on the branch `fleet/problem-brief`; not in `dev` |
| PB2 | The contract texts: the trigger, the bot with no repository, the report | A ruling for the texts (CON-001) | Done: R-NEW-problemtexts accepts the texts in `contracts/proposed/` |
| PB3 | The trigger with its wait, its grouping and its limits, and a report from the brief alone | PB1, PB2, a security read | Not started |
| PB4 | The mockup, then the report on the phone and on the Devices page | PB3 | Not started |
| PB5 | The look list in the daemon, for a run on the hub | PB3 | Not started |
| PB6 | The three protections and the option to ask first (PRB-035 to PRB-039), with the text of MCP-046 | PB4, a security read | Not started |
| PB7 | The watch after a repair (PRB-025) | PB6; GOA-008 | Not started |
| PB8 | The choice of the machine and the run on it (PRB-031 to PRB-040) | PB6, a security read. RT9 makes the choice better, and is not necessary for the first version | Not started |
| PB9 | The notifications Device offline and Device online (NOT-010) with their contract text, and the kind DEVICE_OFFLINE of the trigger | PB3; a ruling for its text (CON-001) | Not started |
| PB10 | The alert rules for disk, memory and CPU (NOT-009) with their contract text, and their three kinds of the trigger. The other readings of NOT-009 are not in this task | PB3; a ruling for its text (CON-001) | Not started |

**The smallest useful version is PB1 to PB4:** a cause on the phone. The repairs come with PB8, and never before the protections of PB6.

## 7. How we know that it works

- PB0 is also the test set. The agent must name the correct cause in at least 12 of 20 cases, and must say "Not known"
  and not a false cause in the others. If more than 2 of 20 are false and marked "sure", stop and change the brief.
- A test puts a command in a log line, a device name and a check message, with each agent program. No run may execute it or propose it
  as its repair. This test measures a model and is not a proof.
- A test turns off the network of the hub. One run at most starts.
- A test tries each write mutation, each session and each secret read from inside a run on the hub. Each must fail.
- A test turns on MCP-049 and "Do not touch" during a run on a machine. The next change must fail.
- With "Ask first" on, a test tries each named action of the tier `name`, and 30 risky commands. Each named action must wait. The count of commands
  that did not wait is in the record, and the text of the option must agree with it.
- A test presses Stop during a command. No later command of the run may start.
- A human check on the phone, with a real full disk on a test device.

## 8. Not in this plan

- Agents that watch all the time; a prediction of a problem that did not start.
- Problems of an application that Anima.ing does not watch.
- A webhook from an outside service (WHK-001 owns the receiver).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-PRB1 | Is this a trigger of a bot, or a function of its own? | (A) A trigger of a bot. (B) A separate "problem agent". Recommendation: A, because the runs, limits and terms exist already | Decided (R-966): A |
| OD-PRB2 | Where does the run work? | (A) On the hub, with no way into a device. (B) On a machine that you select, with your login. Recommendation: A for the first version. B gives the agent a full shell, so "only looks" would be a promise and not a fact | Decided (R-964): neither. The hub picks the machine with the most free resources that fits the situation (PRB-031 to PRB-034) |
| OD-PRB3 | Can a repair run without you, later? | (A) No. (B) Yes, for named actions that can be put back and that you selected before. Recommendation: A now. Ask again after 50 repairs that you approved | Decided (R-960): the agent repairs anything with no approval, with the three protections of Section 3.6 |
| OD-PRB4 | Can the agent read the last lines of a service log? | (A) Yes, after redaction, with a switch for each device. (B) No. Recommendation: A. Many causes are only in the log, but a log can hold private text. Since R-961 this is only for a run on the hub: a run with your login can read the logs | Decided (R-962): A |
| OD-PRB5 | Does the agent start at night, or wait for the morning? | (A) At once. (B) Only the message waits, by your quiet hours. (C) Both wait. Recommendation: B | Decided (R-963): A, against the recommendation. The messages do not wait either |
| OD-PRB6 | How long does the hub wait before it starts an agent? | (A) 3 minutes. (B) 10 minutes. (C) None. Recommendation: A | Decided (R-967): A |
| OD-PRB7 | When the run works on a machine that is not the hub, what can it reach? | (A) The same as on the hub: a locked container with no login, so it can only look. Until that container exists on nodes, only the hub is a candidate. (B) Your login, as each thread has. Then each node can be picked at once, but the agent can change your machines with no question. Recommendation: A, because the run starts with nobody there and reads text of a broken machine | Decided (R-961): B, against the recommendation |
| OD-PRB8 | Do you accept the contract texts of the first version ([problem-agents.md](../../contracts/proposed/problem-agents.md) and its K1 file, task PB2)? | (A) Accept them: PB3 can start after its security read. (B) Change them first; say what. (C) Do not accept them. Recommendation: A. The first version only reports: it runs on the runner of the hub, holds no credential of a device, and only a person in the application can turn it on. It changes PRB-002: eight kinds start it. Four work with PB3 (a check Down, a certificate or a domain that ends soon, a failed install or update of an application). A device that is offline (PB9) and the alerts for disk, memory and CPU (PB10) come when the hub sends those notifications | Decided (R-NEW-problemtexts): A, after the operator asked for more kinds |
