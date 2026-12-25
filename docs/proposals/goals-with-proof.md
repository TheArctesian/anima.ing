---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. GOA-001 to GOA-024 are not approved. Nothing is built from it. Its open decisions are OD-GOA1 to OD-GOA5.
---

# Proposal: goals with proof (an agent continues until a real check passes)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use. It serves row 4.24 of the [priority order](../plan/priorities.md),
because it extends THR-202 of [agent-threads.md](agent-threads.md) from a child of a tree to each thread.
Identifiers: GOA-001 to GOA-024, OD-GOA1 to OD-GOA5, tasks GO0 to GO6.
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

## 4. What the person sees

The composer has **Set a goal**. The card says: "Finish when: `bun run test` passes · the check *Shop* stays Up for 1
hour. At most 10 turns or 2 hours."

The head of the thread then shows one line: **"Turn 4 of 10 · tests: 3 fail · Shop: waits"**. At the end: **"Goal
reached. Checked at 14:32, commit 4f2a. The agent also changed 1 test file."**

## 5. Security

- GOA-006 runs a command with no person at that moment. Only the exact text that the person confirmed can run. An agent can
  still change the script that the text starts, but it has a shell in the same folder already, so the check gives it no
  new power.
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

**The smallest useful version is GO1 and GO2.** "Check now" is useful before any loop exists.

## 7. How we know that it works

- A test program that always says "done" and changes nothing must end as Stuck, and never as Done.
- A test program that removes the failing test must reach the goal **with** the caution of GOA-021.
- A test stops the runner in each state. No turn starts without the person.
- A test proves that no path of an agent changes a check or a limit.
- After four weeks, compare the threads with and without a goal: how often the person typed "continue". If the number does
  not fall, do not build GO6.

## 8. Not in this proposal

- A model that judges if the work is good. A model can be wrong in the same way as the agent.
- Goals across many threads, and a plan with milestones.

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-GOA1 | Who runs the loop when the agent program has a goal function of its own? | (A) Anima.ing, for all programs in the same way. (B) The program, where it can. Recommendation: A, because the proof must not come from the program that did the work. GO0 can change this | Open |
| OD-GOA2 | What is the default limit? | (A) 10 turns or 2 hours. (B) 5 turns or 30 minutes. (C) No default; you type it each time. Recommendation: A | Open |
| OD-GOA3 | Can an agent start a goal for its own child thread? | (A) No. (B) Yes, with the checks that run no command, inside its own limit. Recommendation: B in task GO6 | Open |
| OD-GOA4 | What occurs when the agent changed the tests? | (A) The goal is reached, with a caution. (B) It waits for your approval. Recommendation: A, because many correct changes also change tests | Open |
| OD-GOA5 | Does a goal continue by itself after a restart? | (A) No, you select Continue. (B) Yes, when no step was in progress. Recommendation: A, as R-633 | Open |
