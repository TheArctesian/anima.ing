---
kind: Proposal
state: Draft
evidence: Version 2 (2026-12-28) adds evidence and a separate checker (Section 3.5). Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. GOA-001 to GOA-034 are not approved. Nothing is built from it. Its open decisions are OD-GOA1 to OD-GOA8.
---

# Proposal: goals with proof (an agent continues until a real check passes)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 2. Date: 2026-12-28.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Version 2 is from the comparison with Factory AI and HumanLayer, 2026-12-28 ([record](../research/workstreams/factory-and-humanlayer.md)).
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use. It serves row 4.24 of the [priority order](../plan/priorities.md),
because it extends THR-202 of [agent-threads.md](agent-threads.md) from a child of a tree to each thread.
Identifiers: GOA-001 to GOA-034, OD-GOA1 to OD-GOA8, tasks GO0 to GO10.
Language: STE (design specification Section 0).

## 1. The proposal in short

An agent often says "done" when the work is not done. The person reads the answer, finds the fault and types "continue".

A **goal** has a finish line that Anima.ing checks. When a turn ends, Anima.ing runs the checks. If one fails, the agent
gets the result and continues. If all pass, the thread is **Done (checked)**. A goal always has a limit of turns, time
and use, so it cannot run without end.

Anima.ing has checks that a coding tool does not have: "the site is up for one hour" is one of them.

## 2. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25).

| Part | Today | Where |
| --- | --- | --- |
| Checks of "done" | Built for a child thread of a local tree: the checks of a pull request, a merged branch, a commit after a base, a file that holds a text, and the approval of the person. The runner does not read GitHub, so the first one says "not checked" | `crates/agent-threads/src/tree/done.rs`; THR-202, TH84 |
| The words | "done (checked)" and "done (claimed)" | THR-202 |
| No command from an agent | A check never runs a command that an agent wrote | The header of `done.rs` |
| Uptime and checks | Built on the hub | `crates/hub/src/fleet/checks` |
| Queue and restart | After a restart, a queue stays stopped until the person sends | THR-196, R-633 |
| Durable workflows | Approved as a task, not built | TH152 |
| A loop that continues by itself | None | |

### 2.1 Overlap (PLN-004)

THR-202 owns the closed list of checks. This proposal adds kinds to **that** list and adds the loop. It makes no second
list. TH152 owns workflows with steps; a goal has no steps. Claude Code, Codex and Grok can have a goal function of
their own; OD-GOA1 asks which one is used.

## 3. Requirements

### 3.1 The goal

- **GOA-001.** A thread can have one active goal: one sentence, 1 to 8 checks, and a limit.
- **GOA-002.** Only the person starts a goal, changes its checks or raises its limit. An agent can propose a goal, which
  the client shows as a card (as THR-295 does for a bot).
- **GOA-003.** An agent must not change, remove or skip a check of its own goal. It can say "this check cannot pass",
  with the reason. Then the goal stops and waits for the person.
- **GOA-004.** A goal must have at least one check that a machine does. A goal with only "a person approves" is a
  normal thread.

### 3.2 The checks

- **GOA-005.** The five checks of THR-202 apply.
- **GOA-006.** **A command of the person.** The person types it, for example `bun run test`. It passes with exit
  status 0. The runner runs it in the worktree of the thread, with a time limit that the person sets (10 minutes by default).
  The person confirms the exact text. This is the only check that runs a command.
- **GOA-007.** **A build of the project** passes for the commit of the thread ([jobs.md](jobs.md)).
- **GOA-008.** **A check of Anima.ing stays Up** for a time of 1 minute to 24 hours. Unknown and Maintenance do not
  count as Up. While the time runs, no agent runs and no use is spent.
- **GOA-009.** **A number is on the correct side:** one metric of one device is below or above a value for a time.
- **GOA-010.** Each check answers with one of three words: passed, failed, or not checked. "Not checked" never counts as
  passed. After three "not checked" the goal stops and waits.
- **GOA-011.** The output of a failed check goes to the agent as data in a fence (THR-200), cut to the last 8,000 bytes
  after redaction.

### 3.3 The loop

- **GOA-012.** When a turn ends, the runner does the checks, the fast ones first. If all pass, the thread is Done (checked).
- **GOA-013.** If a check fails, the runner sends one prompt of a fixed form: the goal, the failed checks with their output,
  and the rest of the limit. The runner writes this prompt. No model writes it. The timeline shows it as "Anima.ing".
- **GOA-014.** The default limit is 10 turns or 2 hours, whichever comes first. The person can also set a token limit where the
  program reports its use (TH103).
- **GOA-015.** The loop must stop as **Stuck** when the same check fails in three turns and the files did not change, or
  when the same files go back to an earlier state two times.
- **GOA-016.** The loop must stop when the agent asks a question, waits for an approval, or meets a usage limit
  (THR-191). It continues after the answer. It never answers for the person.
- **GOA-017.** When the person sends a prompt, the loop waits for that turn and then continues with the checks.
- **GOA-018.** After a restart of the computer or the runner, the goal is **Interrupted**. It continues only after the person
  selects Continue. This follows R-633.
- **GOA-019.** Stop ends the goal and the turn at once.

### 3.4 An honest result

- **GOA-020.** The result must say what was checked, when, and at which commit. If the files change later, it says
  "Changed since the check".
- **GOA-021.** When the work changed a file that a check reads, the result must have a caution. Examples are the tests, the
  test configuration and the script of the command: "The agent also changed 3 test files". An agent can make a test pass
  when it removes the test.
- **GOA-022.** A goal that stops at its limit is **Not reached**, and never Done. It says which checks passed.
- **GOA-023.** One notification comes at the end: reached, not reached, stuck or waits for you. There is none for a turn.
- **GOA-024.** Each function has its `anima` command, then its MCP tool, then the client (CMD-030). An MCP tool can read and
  propose a goal. It cannot start one, because a command check runs a program.

### 3.5 Evidence, and a separate checker

- **GOA-025.** Each answer of a check makes a **receipt**. The runner or the hub writes it, and never the agent. It has the check, the commit, a mark of the changes that are not committed, the start, the time that it took, the exit status,
  and the end of the output after redaction (GOA-011). For work that a person can see, a receipt can also have a picture of the screen or the terminal. The picture stays on the computer. It helps the person, and it does not make a check pass.
- **GOA-026.** A receipt is Old when a file of the worktree changed after it. An Old receipt cannot make a goal reached. The runner does the check again.
- **GOA-027.** When the goal starts, the runner does each check one time. A check that passes before the work shows: "This already passes. It does not prove the new work."
- **GOA-028.** The person can select **Check a clean copy**. The runner makes a new worktree at the commit and does the command there. It finds a file that was not committed. Only a clean copy at a commit can give "Checked at commit 4f2a" with no caution.
- **GOA-029.** The checks and the statements are written **before** the work starts, from the result that the person wants. A goal can have 1 to 8 **statements** in words beside its checks, for example "The old address still opens the page". The person confirms them before the work starts. An agent can propose them and cannot change them.
- **GOA-030.** A separate **checker** can read the statements. It is a new thread, by default with a different program or model than the author. It gets the goal, the statements, the diff and the receipts. It does not get the conversation of the author. It
  has the access Plan and starts only after all checks pass.
- **GOA-031.** For each statement the checker says Holds, Does not hold or Not sure, and names a file with its line or a receipt. The runner examines that the file, the line and the receipt exist. An answer with no valid evidence is Not sure.
- **GOA-032.** The checker can **only stop** a goal. "Does not hold" sends the statement and the evidence to the author one time as a failed check (GOA-013). A second "Does not hold" for the same statement waits for the person. "Holds" never takes the
  place of a check, and the result says "Read by a second agent", never "Proven".
- **GOA-033.** The person can hide the command and the output of a check from the author. The author then sees only the name and the number of failures. The card says: "This makes it harder to work only for the test. It is not a wall, because the agent can
  read this computer."
- **GOA-034.** When a limit is near, the agent can ask for more, with what is done and what is not done. Only the person raises it (GOA-002). Work that the agent finds and that is not in the goal goes to a list "Also found", and not into the goal.

**Why the finish line comes first.** Factory compared one agent with a system of separate roles on 24 large tasks. One role first wrote a standard that a computer can run. The median went from 56.7 to 89.3 for one model, from 45.1 to 75.4 for a second and from 48.6 to 66.2 for a third,
with one run for each task. The time went from 8.5 to 96 hours for the first one. The test did not measure the separate checker alone, so it supports GOA-029 more than GOA-030. GO9 measures the checker.

## 4. What the person sees

The composer has **Set a goal**. The card says: "Finish when: `bun run test` passes · the check *Shop* stays Up for 1
hour. At most 10 turns or 2 hours."

The head of the thread then shows one line: **"Turn 4 of 10 · tests: 3 fail · Shop: waits"**. At the end: **"Goal
reached. Checked at 14:32, commit 4f2a. The agent also changed 1 test file."**

## 5. Security

- GOA-006 runs a command with no person at that moment. Only the exact text that the person confirmed can run. An agent can
  still change the script that the text starts, but it has a shell in the same folder already, so the check gives it no
  new power.
- The checker reads text that a different agent wrote, which can hold instructions. It has the access Plan and can only stop a goal, so the worst result is a goal that waits.
- A loop can spend a subscription quickly. GOA-014 to GOA-016 limit it.
- An unattended loop on a subscription has the terms risk of THR-274. The card shows the same caution.

## 6. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| GO0 | A record: do the installed versions of Claude Code, Codex and Grok have a goal or a stop hook, and what does Anima.ing see of it | Nothing | Not started |
| GO1 | The checks of THR-202 for each thread, by hand: the button **Check now**, with no loop | Approval of Section 3.2 | Not started |
| GO2 | The command of the person (GOA-006) | GO1, a security read | Not started |
| GO3 | The loop with its limits and its stops, on this computer | GO0, GO2, OD-GOA1 | Not started |
| GO4 | The mockup, then the card, the line and the notification | GO3 | Not started |
| GO5 | The checks of the hub: stays Up, the number, the build | GO3 | Not started |
| GO6 | A goal for a bot and for a child of a tree | GO5 | Not started |
| GO7 | The receipts, Old, the check before the work, the hidden check, the request for more and "Also found" (GOA-025 to GOA-027, GOA-033, GOA-034) | GO2; GO3 for the request for more | Not started |
| GO8 | The clean copy (GOA-028) | GO7 | Not started |
| GO9 | A record: 20 finished pieces of work, 10 of them with a known fault, read by a checker of the same program and by one of a different program. Count the faults found, the false alarms and the use | GO7; the word of the operator; the use of their accounts | Not started |
| GO10 | The statements and the checker (GOA-029 to GOA-032) | GO9, OD-GOA6 to OD-GOA8, a security read | Not started |

**The smallest useful version is GO1, GO2 and GO7.** "Check now" with a receipt is useful before any loop exists.

## 7. How we know that it works

- A test program that always says "done" and changes nothing must end as Stuck, and never as Done.
- A test program that removes the failing test must reach the goal **with** the caution of GOA-021.
- A test stops the runner in each state. No turn starts without the person.
- A test proves that no path of an agent changes a check or a limit.
- A test changes one file after each receipt. The goal is never reached with the Old one.
- A checker that always says Holds changes no result of a check. A checker that gives a false line is Not sure.
- GO9 decides if GO10 is built. If the checker finds fewer than 5 of the 10 faults, or gives more than 2 false alarms in the 10 good ones, do not build it.
- After four weeks, compare the threads with and without a goal: how often the person typed "continue". If the number does
  not fall, do not build GO6.

## 8. Not in this proposal

- A model that says that a goal is reached. A model can be wrong in the same way as the agent. The checker of Section 3.5 can only stop a goal.
- Goals across many threads. [workstreams.md](workstreams.md) proposes them.
- A review of the quality of a change. Section 4.30 of [agent-threads.md](agent-threads.md) proposes it.

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-GOA1 | Who runs the loop when the agent program has a goal function of its own? | (A) Anima.ing, for all programs in the same way. (B) The program, where it can. Recommendation: A, because the proof must not come from the program that did the work. GO0 can change this | Open |
| OD-GOA2 | What is the default limit? | (A) 10 turns or 2 hours. (B) 5 turns or 30 minutes. (C) No default; you type it each time. Recommendation: A | Open |
| OD-GOA3 | Can an agent start a goal for its own child thread? | (A) No. (B) Yes, with the checks that run no command, inside its own limit. Recommendation: B in task GO6 | Open |
| OD-GOA4 | What occurs when the agent changed the tests? | (A) The goal is reached, with a caution. (B) It waits for your approval. Recommendation: A, because many correct changes also change tests | Open |
| OD-GOA5 | Does a goal continue by itself after a restart? | (A) No, you select Continue. (B) Yes, when no step was in progress. Recommendation: A, as R-633 | Open |
| OD-GOA6 | Can a second agent stop a goal (GOA-030 to GOA-032)? | (A) Yes, it can only stop it. (B) It only writes a note. (C) No second agent. Recommendation: A, if GO9 gives a good result | Open |
| OD-GOA7 | Which program is the checker? | (A) A different one when you have one, else the same in a new thread. (B) Always the same. Recommendation: A | Open |
| OD-GOA8 | Is the separate checker on by default? | (A) Off; you turn it on for a goal. (B) On for each goal with statements. Recommendation: A for a goal by itself, because it uses more of your account. In a workstream in Full auto the review of WKS-035 does this work | Open |
