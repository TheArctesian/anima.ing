---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-28) is the first form, written at the word of the operator in chat after the comparison with Factory AI. WKS-001 to WKS-032 are not approved. Nothing is built from it. Its open decisions are OD-WKS1 to OD-WKS6.
---

# Proposal: workstreams (one goal that stays, a lead agent, and one page that shows where the work is)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-28.
From: the operator, 2026-12-28. They asked for a look at Factory Workstreams and at all the work of Factory, and then for plans.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use. It serves row 4.24 of the [priority order](../plan/priorities.md).
Identifiers: WKS-001 to WKS-032, OD-WKS1 to OD-WKS6, tasks WK0 to WK9.
Language: STE (design specification Section 0).

## 1. The proposal in short

A thread is one conversation. A bot is one instruction that runs again and again. Neither one is a **piece of work that takes three weeks**.

Today the person keeps that work in their head: what is the purpose, what is next, what waits for me, what did we decide, and why.

A **workstream** keeps it. It has a purpose, a list of work, a list of decisions and a **lead**. The lead is a bot of Code. It proposes the next work, starts agents for it, reads
their reports, and asks the person when a decision is necessary. The person opens one page and sees where the work is.

Example: *"Make the mobile app ready for the store."* The lead proposes six pieces of work. The person accepts four. Two agents work on two computers. One pull request waits for the
person. One question is open: "Do we support iOS 17?"

## 2. What exists

Read on `origin/dev` at `3c31545c93` (2026-12-28).

| Part | Today | Where |
| --- | --- | --- |
| Agents on each computer, with children | Built for the trees of one computer | agent-threads.md THR-066 to THR-072, THR-200 to THR-202 |
| A start on a different computer | Built through the hub | agent-threads.md Section 6.4 |
| A standing agent with a schedule and events | Built in part | agent-threads.md Sections 4.22 and 4.24 |
| Pull requests, issues and builds of a project | Built | projects-and-builds-plan.md |
| A finish line with checks | Draft | [goals-with-proof.md](goals-with-proof.md) |
| How a run ended, the loop of a pull request, a review | Draft | agent-threads.md Sections 4.26, 4.27 and 4.30 |
| A purpose, a list of work and decisions over many threads | None | |

### 2.1 Overlap (PLN-004)

This proposal owns only the record that connects threads to one purpose, and its page. It does not own a thread, a bot, a run, a check, a review or the choice of a computer. Goals with proof excludes
"goals across many threads" (its Section 8), so that subject is here. TH152 owns workflows with fixed steps; a workstream has none. [agent-memory.md](agent-memory.md) owns facts that each agent can read;
the decisions here belong to one workstream. [jobs.md](jobs.md) owns the placement of work.

## 3. Requirements

### 3.1 The workstream

- **WKS-001.** A workstream has a name, a **brief**, one or more projects, a lead or no lead, a level (Section 3.4) and the state Active, Paused or Finished. Only the person makes, changes, resumes, finishes or deletes one.
- **WKS-002.** The brief has four parts: the purpose, what is not part of it, how we know that it is finished, and open questions. An agent can propose a text for a part. The person saves it.
- **WKS-003.** The hub keeps the record. The conversations and the code stay where they are (R-767, THR-287). The brief and the decisions are text of the person, so they can go to the vendor of the agent program. The editor
  says so, and it refuses a secret (RED-001). It also refuses a save when the text changed on a different device after the person opened it, and it shows both texts.
- **WKS-004.** The person can add an existing thread, issue or pull request. Work that started by hand is not outside the workstream. A thread that started at the desk is shown but not controlled: only the person can stop it or write to it, at its computer (R-458).

### 3.2 The work

- **WKS-005.** A **piece of work** has a title, a short description, a finish line, and links to its threads and its pull request. Its state is one of: Proposed, Accepted, Working, In review, Waits for you, Done or Dropped.
- **WKS-006.** The hub sets the state from facts, and never from the words of an agent. Working: a thread of it has a turn. In review: its pull request is open. Waits for you: a thread asks, or a level stops it. Done: its pull
  request is merged, or its goal is reached with checks (GOA-012). For work with neither, the person selects Done.
- **WKS-007.** When an agent says that the work is done and the facts do not agree, the row says "Says it is done", with the fact that is missing.
- **WKS-031.** When all threads of a piece ended and there is no pull request, no question and no reached goal, the row says "Stopped, nothing to show". The lead gets this one time. The piece never stays Working because an agent stopped.
- **WKS-008.** A piece can wait for one or more other pieces. There is no graph to draw and no milestone. The order of the list is the order of the work.
- **WKS-009.** Two pieces run at one time by default. The person can set a different number. It is a choice for this workstream and not a limit of Anima.ing (R-766). Above 16 agents the caution of THR-272 shows.
- **WKS-010.** Work that an agent finds and that is not in the brief becomes a new piece with the state Proposed. It never becomes part of the piece that is in work.

### 3.3 The lead

- **WKS-011.** The lead is a bot (THR-261), with its sign-in, its access and its confirmation. The rules of Section 4.22 of agent-threads.md apply, and those of its Section 4.26 when they are approved. Two things are new and need a ruling: the causes of
  WKS-012, because a bot has only a schedule and events of GitHub today, and a start on a different computer (WKS-016), because a worker of a bot is on the computer of the bot (THR-272).
- **WKS-012.** The lead wakes when a piece ends, a pull request changes its state, the person writes to it, or its schedule comes. Events that come at the same time make one run. When nothing changed since the last run, no run starts. When the person wrote to the agent of a piece directly, the next run of the lead gets that fact with a link.
- **WKS-013.** Each run of the lead is a new thread. The hub gives it the brief, the pieces with their states, the open decisions, and the reports since the last run. The lead does not depend on a long conversation, so it can
  run on a different computer or with a different program.
- **WKS-014.** A run of the lead has a set of tools that is bound to its workstream: read it, propose a piece, start an accepted piece, put a piece in a different place in the list, propose Dropped, ask a question, propose a decision, and write the
  summary. Each call that makes something has an identifier from the caller, so that a repeated call makes nothing new.
- **WKS-015.** The hub refuses a call of these tools that the level does not permit, and says why. The rule is in the hub and not in the prompt. WKS-021 says what this rule cannot stop.
- **WKS-016.** The lead can name facts that a piece needs, such as "needs macOS". The hub selects the computer with THR-291 and the rules of [jobs.md](jobs.md). Free text of the lead or of a device does not select it (USE-003).
- **WKS-017.** The lead must not answer a question or an approval of a different agent (THR-031, R-315). It can add a recommendation, which the person sees.

### 3.4 How much the lead does alone

- **WKS-018.** There are two levels:

| Level | The lead can | It stops for the person |
| --- | --- | --- |
| **1. Propose** (default) | Propose pieces | Before each start, and for the merge |
| **2. Work** | Start pieces that the person accepted | To accept a piece, and for the merge |

- **WKS-019.** Anima.ing never merges for a workstream. The person merges. The hub takes a merge only with a login or browser token (`mergePullRequest` in the contract), and no MCP tool merges. No level changes this (OD-WKS1).
- **WKS-020.** Only the person raises a level, with a login or browser token. The hub never proposes it. The hub can pause a workstream but never raises it.
- **WKS-021.** The page must be honest about the wall. The level controls the tools of the lead. An agent with Full access has a shell and can use each sign-in of its computer: it can push or merge with `gh`, and it can use the `anima` login of the person. The text of a
  level says what the lead is told and what its tools refuse. It must not say "cannot". A computer with no such sign-in, or the runner of the hub, is the stronger choice, and the page says so.

### 3.5 Decisions

- **WKS-022.** A question to the person has the question, two to four answers, a recommendation and the pieces that wait for it. Other pieces continue.
- **WKS-023.** A decision keeps the question, the answer, the answers that were not selected, the reason, the date and who decided. Only the person closes a question. An answer is used one time, and it goes to each piece that waits for it.
- **WKS-024.** A decision goes to each later run of the lead and to each new piece. When the person changes a decision, the pieces that used the old one show "A decision changed".
- **WKS-032.** When the person changes the brief, each piece that is Working shows "The brief changed". The person selects for each one if its agent gets the new text now. New pieces always get it.

### 3.6 The result

- **WKS-025.** The page shows, for changes that merged 14 or more days ago: how many there are, how many were reverted, and how many the person marked as "Needed a fix". A later change of the same lines shows as "Look at this", and it is not counted
  by itself. Below 10 changes there is no percentage.
- **WKS-026.** The page shows the use that the programs report, for each piece. A thread with no report shows "Not known", and never zero. A price is not shown for a subscription.
- **WKS-027.** The person can set a limit for the workstream: runs in one day, or tokens where the program reports them. It is off by default. At the limit no new run starts, and the page asks the person.
- **WKS-028.** One summary comes each day when something changed: what was finished, what waits for you, what is next. There is no notification for each run.
- **WKS-029.** **Stop everything** pauses the workstream, stops the lead and stops each thread that the hub started for it. A stop for a computer that is off is kept until the computer is back. This is a change of K10, because a command to a thread ends after 10 minutes
  today. The page names each thread that still runs, also the ones of the desk, which only their computer can stop.
- **WKS-030.** Each function has its `anima` command (`anima code stream`), then its MCP tool, then the client (CMD-030). An MCP tool can read and propose. It cannot make a workstream, accept a piece, close a question or raise a level. The tools of
  the lead are the tools of its own run, bound to its workstream.

## 4. What the person sees

The page has the name and one line at the top: **"2 working · 1 waits for you · 4 of 9 done"**.

1. **Waits for you**: the open questions, the pieces to accept, and the pull requests to merge. When it is empty, it says "Nothing waits for you."
2. **Work**: the list, in order. A row has the title, the state, the computer and the last fact.
3. **Decisions**: the newest first.
4. **Brief**: closed by default after the first week.

On the phone the first part is the full page, and the other parts are behind one button.

## 5. Security

- A lead starts agents with Full access when no person is there. This is the power of a bot today (Section 4.22.3 of agent-threads.md). Text from outside can change what the lead proposes, and the hub cannot
  know where the words of a proposal came from. For that reason the person accepts **each** piece at both levels, and sees its full text. There is no level at which the lead starts its own idea.
- A stolen login can make a workstream at level 2 and accept its pieces. It can start Full access threads today (R-459). The audit log has an entry for each change of a level, each start and each accepted piece, with no text of the brief.
- The report of an agent is data for the lead (THR-110). A bad report can cause a bad proposal. The person accepts each piece, so it cannot cause a start.
- The tools of the lead are not a wall (WKS-021). An agent on a computer with the login of the person can call the hub as the person. A bot has this power today.
- WK3 to WK5 and WK9 need a separate security read before they merge, as THR-285.

## 6. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| WK0 | A trial by hand: one real purpose of the operator for two weeks, with bots and threads that exist and one Markdown file as the page. A record in `docs/research/workstreams/`: what was read each day, what was lost, what was not used | The word of the operator; the use of their accounts | Not started |
| WK1 | The mockup of the page, desktop and phone | WK0 | Not started |
| WK2 | The states of a piece as a pure function of facts, with its tests (WKS-005 to WKS-008, WKS-031) | WK0; approval of Section 3.2 | Not started |
| WK3 | The contract text, the store, the audit entries and `anima code stream`: the workstream with no lead, its pieces, threads that exist and its decisions (WKS-001 to WKS-004, WKS-009, WKS-010, WKS-022 to WKS-024, WKS-032) | WK2; TH238 (the link of a pull request); OD-WKS2, OD-WKS4; a ruling (CON-001) | Not started |
| WK4 | The tools of the lead at level 1, the check of the level in the hub, the identifiers of the calls (WKS-011, WKS-013 to WKS-015, WKS-017 to WKS-021) | WK3; TH234 (the result of a run); a security read | Not started |
| WK5 | The wake of the lead, one run for many events, and level 2 with a start on a different computer (WKS-012, WKS-016) | WK4; TH235; a ruling for the two new things of WKS-011; a security read | Not started |
| WK6 | The page on the desktop, then the phone, and the summary of the day (WKS-028) | WK1, WK3 | Not started |
| WK7 | The result and the limit: merged, reverted, needed a fix, use (WKS-025 to WKS-027) | WK3; TH238 | Not started |
| WK8 | The human check with two computers, one of them off for a night | WK5, WK6, WK9 | Not started |
| WK9 | Stop everything, with a stop that waits for a computer (WKS-029) | WK4; a change of K10 with its ruling; a security read | Not started |

**The smallest useful version is WK0 to WK3 and WK6, with no lead**: a page that shows the work, the decisions and what waits. The person writes the pieces and starts the threads.

A piece is Done by a merge or by the word of the person until goals with proof is built (GO3). Then a reached goal counts too.

The classes of failure of the [record](../research/workstreams/factory-and-humanlayer.md) that WK3 to WK9 must test: message, run, question, restart, permission and sleep.

## 7. How we know that it works

- WK0 decides if we build it. If the operator opens the file on fewer than 7 of 14 days, stop.
- A property test makes random facts. The state must never be Done with no merge, no reached goal and no word of the person.
- Two events at the same time and a repeated call start one run and one thread. A test stops the hub between the two steps.
- A test calls each tool of the lead at each level. Each call that Section 3.4 does not permit is refused in the hub.
- A computer goes off while a piece works. Its row says so, no second agent starts for the piece, and the work continues when it is back.
- A test proves that an answer to an old question changes nothing.
- An agent stops with no result. Its piece says "Stopped, nothing to show" in one minute, and the lead wakes one time.

## 8. Not in this proposal

- A merge with no person, and a level at which the lead starts work that the person did not accept.
- A graph of tasks, milestones, estimates or a chart of time.
- A folder that agents share. OD-WKS5 asks about it.
- A model on the hub that selects work or computers.
- Many persons in one workstream (R-111).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-WKS1 | Can a workstream merge by itself at some later level? | (A) No. (B) Later, for one project that you name, when Section 3.6 has 20 or more changes and you turn it on. (C) Yes, now. Recommendation: A. It needs a ruling that changes D-23 and R-100 | Open |
| OD-WKS2 | What is the name? | (A) Workstream. (B) Track. (C) Mission. Recommendation: A, because it says what it is | Open |
| OD-WKS3 | Can there be a later level at which the lead starts work that you did not accept? | (A) No. (B) Later, only for a lead that reads no text from outside, with its own proposal and security read. Recommendation: A now. The hub cannot know if a proposal came from the text of a stranger | Open |
| OD-WKS4 | Where is the page? | (A) A section of Code beside Bots. (B) A tab of a project. Recommendation: A, because a workstream can have more than one project; the project shows a link | Open |
| OD-WKS5 | Do the agents of a workstream share notes other than the brief and the decisions? | (A) No. (B) A folder in the repository. (C) The shared memory, after OD-MEM1. Recommendation: A for the first version | Open |
| OD-WKS6 | Do you want the trial WK0 before anything is built? | (A) Yes, two weeks. (B) No, start with WK2. Recommendation: A, because Factory replaced its first design after use | Open |
