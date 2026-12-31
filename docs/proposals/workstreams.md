---
kind: Proposal
state: Draft
evidence: Version 5 (2026-12-30) adds Section 3.9 (WKS-054 to WKS-058) for Stop everything, approved by R-NEW-stopall; WK9 is built in 14d30c8ebd and waits for HT-NEW-stopall. Version 4 (2026-12-30) adds Section 3.8 (WKS-044 to WKS-053) for the wake of the lead and a start on a different computer, approved by R-989; WK5 is built in 198790a76d and waits for HT-549. Version 3 (2026-12-28) records the start of the build with no trial (R-982); WK2, WK3 and the merge rule of WK10 are built in 1dde14297c; the check of WK3 with the real GitHub is HT-539. Version 2 (2026-12-28) adds Full auto (Section 3.7) at the word of the operator: the lead starts its own work and the hub merges (R-980 decides OD-WKS1 and OD-WKS3). Version 1 (2026-12-28) is the first form, written at the word of the operator in chat after the comparison with Factory AI. WKS-001 to WKS-043 are in build by R-982. Its open decisions are OD-WKS4 and OD-WKS5.
---

# Proposal: workstreams (one goal that stays, a lead agent, and one page that shows where the work is)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 5. Date: 2026-12-30.
From: the operator, 2026-12-28. They asked for a look at Factory Workstreams and at all the work of Factory, and then for plans.
Status: the header of this document holds the state (PLN-020). R-982 names the tasks that can be built (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use. It serves row 4.24 of the [priority order](../plan/priorities.md).
Identifiers: WKS-001 to WKS-058, OD-WKS1 to OD-WKS6, tasks WK0 to WK11.
Language: STE (design specification Section 0).

## 1. The proposal in short

A thread is one conversation. A bot is one instruction that runs again and again. Neither one is a **piece of work that takes three weeks**.

Today the person keeps that work in their head: what is the purpose, what is next, what waits for me, what did we decide, and why.

A **workstream** keeps it. It has a purpose, a list of work, a list of decisions and a **lead**. The lead is a bot of Code. It proposes the next work, starts agents for it, reads
their reports, and asks the person when a decision is necessary. In **Full auto** it also starts its own work, makes the branches, corrects the checks and gets the work merged. The person opens one page and sees where the work is.

Example: *"Make the mobile app ready for the store."* The person selects Full auto and goes to bed. The lead makes six pieces of work and starts them on two computers. In the morning four are merged, one is in review, and one
question is open: "Do we support iOS 17?"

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
- **WKS-010.** Work that an agent finds and that is not in its piece becomes a new piece with the state Proposed. In Full auto the lead can start it. It never becomes part of the piece that is in work.

### 3.3 The lead

- **WKS-011.** The lead is a bot (THR-261), with its sign-in, its access and its confirmation. The rules of Section 4.22 of agent-threads.md apply, and those of its Section 4.26 when they are approved. Two things are new and need a ruling: the causes of
  WKS-012, because a bot has only a schedule and events of GitHub today, and a start on a different computer (WKS-016), because a worker of a bot is on the computer of the bot (THR-272).
- **WKS-012.** The lead wakes when a piece ends, a pull request changes its state, the person writes to it, or its schedule comes. Events that come at the same time make one run. When nothing changed since the last run, no run starts. When the person wrote to the agent of a piece directly, the next run of the lead gets that fact with a link.
- **WKS-013.** Each run of the lead is a new thread. The hub gives it the brief, the pieces with their states, the open decisions, and the reports since the last run. The lead does not depend on a long conversation, so it can
  run on a different computer or with a different program.
- **WKS-014.** A run of the lead has a set of tools that is bound to its workstream: read it, propose a piece, start a piece, ask the hub to merge a piece (WKS-034), put a piece in a different place in the list, propose Dropped, ask a question, propose a decision, and write the
  summary. Each call that makes something has an identifier from the caller, so that a repeated call makes nothing new.
- **WKS-015.** The hub refuses a call of these tools that the level does not permit, and says why. The rule is in the hub and not in the prompt. WKS-021 says what this rule cannot stop.
- **WKS-016.** The lead can name facts that a piece needs, such as "needs macOS". The hub selects the computer with THR-291 and the rules of [jobs.md](jobs.md). Free text of the lead or of a device does not select it (USE-003).
- **WKS-017.** The lead must not answer an approval of a different agent, and must not answer a request of the runner (THR-031, R-315). At levels 1 and 2 it can add a recommendation. In Full auto an agent brings a question about the work to the lead first (WKS-039).

### 3.4 How much the lead does alone

- **WKS-018.** There are three levels. The person selects one when they make the workstream and can change it at any time:

| Level | The lead can | It stops for the person |
| --- | --- | --- |
| **1. Propose** | Propose pieces | Before each start, and for the merge |
| **2. Work** | Start pieces that the person accepted | To accept a piece, and for the merge |
| **3. Full auto** (selected in the form) | Make and start its own pieces and branches, answer the questions of its agents, and get the work merged | Only for the cases of WKS-040 |

- **WKS-019.** At levels 1 and 2 the person merges. In Full auto the hub merges (Section 3.7).
- **WKS-020.** Only the person raises a level, with a login, browser or command-line token (R-983). An API key and a request that declares an AI agent are refused. The hub never raises it. When the person selects Full auto, one page, or the question of the command, shows the projects, the branches that it can merge into and what a merge starts there. One press confirms all of it.
- **WKS-021.** The page must be honest about the wall. The level controls the tools of the lead. An agent with Full access has a shell and can use each sign-in of its computer: it can push or merge with `gh`, and it can use the `anima` login of the person. The text of a
  level says what the lead is told and what its tools refuse. It must not say "cannot". A computer with no such sign-in, or the runner of the hub, is the stronger choice, and the page says so.

### 3.5 Decisions

- **WKS-022.** A question to the person has the question, two to four answers, a recommendation and the pieces that wait for it. Other pieces continue.
- **WKS-023.** A decision keeps the question, the answer, the answers that were not selected, the reason, the date and who decided. At levels 1 and 2 only the person closes a question. In Full auto the lead can close one too, and the row says "Decided by the lead" (WKS-039). An answer is used one time, and it goes to each piece that waits for it.
- **WKS-024.** A decision goes to each later run of the lead and to each new piece. When the person changes a decision, the pieces that used the old one show "A decision changed".
- **WKS-032.** When the person changes the brief, each piece that is Working shows "The brief changed". The person selects for each one if its agent gets the new text now. In Full auto each agent gets it at once. New pieces always get it.

### 3.6 The result

- **WKS-025.** The page shows, for changes that merged 14 or more days ago: how many there are, how many were reverted, and how many the person marked as "Needed a fix". A later change of the same lines shows as "Look at this", and it is not counted
  by itself. Below 10 changes there is no percentage.
- **WKS-026.** The page shows the use that the programs report, for each piece. A thread with no report shows "Not known", and never zero. A price is not shown for a subscription.
- **WKS-027.** The person can set a limit for the workstream: runs in one day, or tokens where the program reports them. It is off by default. At the limit no new run starts, and the page asks the person.
- **WKS-028.** One summary comes each day when something changed: what was finished, what waits for you, what is next. There is no notification for each run.
- **WKS-029.** **Stop everything** pauses the workstream, stops the lead and stops each thread that the hub started for it. A stop for a computer that is off is kept until the computer is back. This is a change of K10 (R-NEW-stopall), because each other command to a thread ends after
  10 minutes. The page names each thread that still runs, also the ones of the desk, which only their computer can stop.
- **WKS-030.** Each function has its `anima` command (`anima code stream`), then its MCP tool, then the client (CMD-030). An MCP tool can read and propose. It cannot make a workstream, accept a piece, raise a level or merge. The tools of
  the lead are the tools of its own run, bound to its workstream.

### 3.7 Full auto

**The start of work**

- **WKS-033.** The lead makes a piece and starts it with no question to the person. Each piece has a new branch and a worktree of its own, from the newest commit of the target branch. The lead writes one sentence that says which part of the brief it serves. The person can stop or drop
  a piece at any time.

**The merge**

- **WKS-034.** **The hub merges, and no agent does.** The person gives a permission one time, with a login, browser or command-line token (R-983): these projects, and for each one the branch to merge into. The lead can only ask the hub to merge a piece. No API key and no MCP tool gets the right to merge,
  so the closed roots of D-23 and R-100 stay closed. `mergePullRequest` is not changed.
- **WKS-035.** The hub merges when all of these are true, and it reads each one from GitHub or from its own record:
  1. The pull request belongs to a piece of this workstream, is not from a fork, and goes to a branch of the permission.
  2. Each required check passed for the head commit that is merged. With no required checks, each check that ran passed. With no checks at all, the finish line of the piece passed on a clean copy (GOA-028).
  3. There is no conflict, and GitHub permits the merge.
  4. The review of a second agent (THR-328) found nothing that blocks. The person can turn this off.
- **WKS-036.** The hub merges one pull request at a time for each branch. When the branch moved and the project requires a new test, the hub updates the pull request and waits for the checks. It gives GitHub the head commit that it examined, so a later commit is never merged.
- **WKS-037.** A project can have a merge procedure of its own, such as a merge train. Then the hub does not merge. The agent pushes its branch, and the piece is Done when the target branch has its commits.
- **WKS-038.** When the checks of the target branch fail after a merge of the workstream, the hub stops further merges into that branch. The lead starts a repair at once, or a pull request that takes the change back. Merges start again when the branch passes. The person gets one notification.

**With no person there**

- **WKS-039.** An agent asks the lead about the work, and the lead answers from the brief and the decisions. The answer is a decision with the words "Decided by the lead" and the reason. The person can change it later, and WKS-024 then applies.
- **WKS-040.** Full auto stops a piece for the person only in these cases, and all other pieces continue:
  - it needs a sign-in, a secret, a payment or a computer that only the person can give;
  - the brief says that the person decides this subject;
  - a review blocked it after two rounds of corrections, or it was started three times with no result;
  - the pull request changes a file that defines its own checks, such as a workflow. The person can permit these too.
- **WKS-041.** These are on in Full auto with no other setting: the loop of a pull request (THR-306 to THR-312, THR-339), the review of a second agent and its correction, and the post of that review to GitHub. This is the exception to THR-336.
- **WKS-042.** Four pieces run at one time in Full auto until the person sets a different number. There is no upper limit (R-766). When a program is at its limit, a piece waits, or uses a different program that the person permitted.
- **WKS-043.** By default the lead and its agents get the text of an issue or a comment only from the accounts in "Who may ask" (THR-268). Other text is a count with a link. The person can open this to each account. This makes an attack harder and does not stop it: an agent
  can also read a web page or a file.

### 3.8 The wake of the lead and a start on a computer (task WK5)

- **WKS-044.** The hub keeps, for each workstream, the **facts that the lead knows**. A fact has fixed words and identifiers, never a text of a person or of an agent. The facts are: an accepted, dropped or finished piece; a piece that
  ended, that waits for the person or that stopped with nothing to show; the state of the pull request of a piece; the answer to a question; the version of the brief and of each piece that the person wrote; a message of the person; and
  a start that did not work. The lead wakes when a fact is true that it does not know. A fact that stops to be true is forgotten, so it wakes the lead again when it comes back. An open pull request whose checks run gives no fact, and an answer of GitHub that is not ready is not read as a change.
- **WKS-045.** What the lead does itself is not a fact: its proposal, its order, its question, its summary and the start of a piece do not wake it. So a run of the lead never causes the next one by itself.
- **WKS-046.** The hub looks each 30 seconds. It writes one trigger for one workstream, and only when the bot is not paused, has no active run and has no waiting trigger of that workstream. The facts count as known when the run starts,
  and not when the trigger is written, so each fact that comes during the wait is in the same run. A fact that comes during a run makes one more run after it. Two wakes of one workstream are five minutes apart or more, and one hour after a run that no computer started. When no
  program ran for a run, the lead does not know its facts, and its messages wait again. When the hub cannot prove that, a message stays given, so no instruction is done two times; the person then writes it again.
- **WKS-047.** The schedule of a lead starts a run of the lead for a workstream that has a new fact. With no new fact the time is Skipped with "Nothing changed". A bot that leads no active workstream has its schedule as before. A
  mention, a label and the other events of GitHub start an ordinary run of the bot, with no tools of a lead.
- **WKS-048.** The person writes to the lead with `anima code stream tell`. The next run gets the text one time. It is text of the person, so no log and no audit entry has it (LOG-007). An API key, an MCP tool and a declared AI agent
  cannot do this: the text would be an instruction with the authority of the person.
- **WKS-049.** A lead runs on a computer, not on the runner of the hub: the runner cannot give it its tools yet. For a bot on the hub the trigger is Refused with that reason. For a bot on any computer the hub selects only computers. A
  computer whose Anima.ing is too old for the tools gets no run of a lead, and the trigger says "The computer needs an update".
- **WKS-050.** The hub binds the run to its workstream before the computer can see the launch. A launch of a lead whose workstream is gone never starts. The launch of an agent of a piece never starts when, before a computer claimed it, the
  person deleted, dropped or paused the work or set the level Propose.
- **WKS-051.** In the levels Work and Full auto the lead can start a piece with the tool `anima_workstream_start_piece`. The hub refuses it unless: the workstream is Active; the person accepted the piece (in Work and, until WK11, also in Full auto);
  the piece has a repository, no agent works on it or waits to start, and it has no open pull request; fewer than three agents of the piece stopped with nothing (WKS-040), and a start of the last 24 hours that ended with no agent counts as one; the bot is not paused; each piece that it waits for is Done; and fewer pieces run than the number of WKS-009.
- **WKS-052.** The lead names what the piece needs only from a fixed list: `macos` or `linux`. The hub selects from the computers that offer a folder of the project of the piece for the program of the lead, that take work, that report and
  whose account is not at its limit (THR-291). With no such computer the hub starts nothing and says why. The lead never names a computer, a folder, a program or a mode.
- **WKS-053.** The agent of a piece is an ordinary unattended thread, with no tools of the lead. Its prompt has the brief, the piece, its finish line and the decisions of the piece. The hub links the thread to the piece. A repeat of the
  call with the same key starts nothing again. The prompt tells the agent to make its own branch and worktree from the newest commit of the default branch, to open a pull request and not to merge. The hub does not make the worktree yet:
  this is an instruction and not a rule (WK11 has the worktree of WKS-033).

### 3.9 Stop everything (WK9, R-NEW-stopall)

The hub keeps the stop. A computer gets the stop command of today, so an older daemon obeys too. Only the end of the threads below (WKS-058) needs a daemon that says that it can do it.

- **WKS-054.** `stopWorkstream` does these things in one transaction: it pauses the workstream, so nothing new starts; it refuses each launch of the workstream that no computer claimed; and it writes one **standing stop** for each other launch that the hub started for the workstream and that did not end: the run of
  the lead now, and the agent of each piece. A repeat changes nothing. It does not pause the bot, which can lead other workstreams.
- **WKS-055.** A standing stop has no end time. When the computer shows the hub a live process of that launch, the hub queues the ordinary command `stop` with the target `end` for that process. When the command expires or its target is old, the hub queues a new one for the process that is live then. A computer that got the stop and says nothing for one minute gets a new one. The standing stop
  ends when the computer records the end, when the thread stopped, when the launch ended with no thread, or when the device leaves the hub.
- **WKS-056.** While a standing stop is there, the hub gives the thread no prompt, also not its first one, gives the launch no permission to start, and gives its run no tools of a lead. When the person makes the workstream active again, the standing stops stay: they are for the old agents, and a new agent has a new launch.
- **WKS-057.** The answer names three lists: the threads whose computer has the stop, the threads that work on a computer that is off, and the linked threads that work and that the hub did not start or cannot control, which only their computer can stop. A thread that rests is in none of them, and gets its stop too. An agent that starts at that moment has no thread yet, and a repeat names it. `anima code stream stop` shows them, and the page of WK6 shows them until they end.
  Only a person can call it. No MCP tool has it, and the reason is in Section 7 of the plan of the command line.
- **WKS-058.** The stop of an agent also ends each thread that this agent started with the tools of its tree, and each one below those. The computer also drops the starts that still wait, and it says that the stop is done only when each of them ended. The stop reaches the threads below also when the agent itself ended before it. This applies only to Stop everything: the stop of one thread keeps the threads Today the runner gives the tools of a tree only to a thread that was started at its computer, so an agent of a workstream has no thread below it yet; TH193 gives them to a run, and this rule holds from then.
  below it. A computer with an older Anima.ing ends only the agent. The answer then names each thread below that works as one that only its computer can stop. After an update of that computer, a repeat of the command stops them.

**Limits that stay:**

- An agent on a computer that is off, or that has no connection, works until the computer is back. The hub cannot end a program that it cannot reach.
- An agent whose computer told of it for the first time more than 10 minutes after its start is not under the control of the hub. The answer names it as one that only its computer can stop.
- When an agent ended while its computer had no connection, and the person started the same thread again there, the stop can end that thread one time.
- The hub learns of a thread below from the entries that the computer shares. When the computer does not share them, the answer cannot name it. A computer that can end the threads below ends it all the same.
- A thread below that is under a stopped thread which the computer no longer lists (it keeps the newest 50 stopped threads) is not found, and works on.
- When a program ended but a process that it started did not, the computer gives no answer to the first stop. The hub asks again, and the computer then says that the stop is done, because the program is not there any more. The computer ends such a process at the next start of its holder.
- A program that an agent started with no tool of Anima.ing, for example a server that it left in the background, is no thread. The end of the agent ends it only when it is in the group of processes of the agent.
- A start that waited for its computer when the person stopped everything does not count as a failed start of its piece.

## 4. What the person sees

The page has the name and one line at the top: **"2 working · 1 waits for you · 4 of 9 done"**.

1. **Waits for you**: the open questions, the pieces to accept, and the pull requests to merge. In Full auto only the cases of WKS-040 are here. When it is empty, it says "Nothing waits for you."
2. **Work**: the list, in order. A row has the title, the state, the computer and the last fact.
3. **Decisions**: the newest first. Those of the lead have a mark.
4. **Merged**: what the hub merged, with a button **Take it back**, which makes the pull request that reverts it.
5. **Brief**: closed by default after the first week.

On the phone the first part is the full page, and the other parts are behind one button.

## 5. Security

- A lead starts agents with Full access when no person is there. This is the power of a bot today (Section 4.22.3 of agent-threads.md). Full auto adds two powers: the lead starts its own ideas, and their code is merged.
- **The largest risk of Full auto:** text from outside changes what an agent does, and the result is merged with no person. The hub cannot know where an idea came from. The operator accepts this risk with R-980. These things make it smaller: WKS-043, the checks and the
  review of WKS-035, the rule for the files that define checks (WKS-040), and the list of branches. None of them is a wall.
- A merge into a branch that releases a product reaches its users. The page of WKS-020 shows the workflows that a push to that branch starts. The person selects the branch, and the form does not select one that starts a release.
- A stolen login can make a workstream in Full auto. It can start Full access threads and merge today (R-459). The audit log has an entry for each change of a level or a permission, each start and each merge, with the workstream and the commit, and with no text of the brief.
- The report of an agent is data for the lead (THR-110). A bad report can cause bad work. It cannot cause a merge by itself, because the hub reads the facts of WKS-035 and not the report.
- The tools of the lead are not a wall (WKS-021). An agent on a computer with the login of the person can call the hub as the person. A bot has this power today.
- A fact that comes and goes, for example a pull request that GitHub reads as ready, then not ready, can wake a lead each five minutes. WKS-027 (WK7) sets the limit of the use. When the database fails between the queue of a launch and its record, one
  trigger can start two runs of a bot; the log of the hub says it.
- WK3 to WK5 and WK9 to WK11 need a separate security read before they merge, as THR-285.

## 6. Tasks

R-982 names WK2, WK3, WK4, WK5, WK9, WK10 and WK11. The conditions in "Needs" stay: a ruling for each contract (CON-001) and a security read. R-981 approves the K1 text of [workstreams-k1.graphql](../../contracts/proposed/workstreams-k1.graphql).

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| WK0 | A trial by hand: one real purpose of the operator for two weeks, with bots and threads that exist and one Markdown file as the page. A record in `docs/research/workstreams/`: what was read each day, what was lost, what was not used | The word of the operator; the use of their accounts | Not done: R-982 skips it |
| WK1 | The mockup of the page, desktop and phone | None | Not started |
| WK2 | The states of a piece as a pure function of facts, with its tests (WKS-005 to WKS-008, WKS-031) | None | Done (1dde14297c) |
| WK3 | The contract text, the store, the audit entries and `anima code stream`: the workstream with no lead, its pieces, threads that exist and its decisions (WKS-001 to WKS-004, WKS-009, WKS-010, WKS-022 to WKS-024, WKS-032) | WK2. The contract is approved (R-981). The person links a pull request by its number; the automatic link waits for TH238 | Built (1dde14297c), with its security read of 2026-12-28. It waits for HT-539 |
| WK4 | The tools of the lead at level 1, the check of the level in the hub, the identifiers of the calls (WKS-011, WKS-013 to WKS-015, WKS-017 to WKS-021) | WK3; TH234 (the result of a run); a security read. The contract is approved (R-985) | Built (4646c0b094): the six tools, the route, and the tool server of the daemon, with its security read and the corrections of its findings. It waits for HT-541, which waits for WK5 |
| WK5 | The wake of the lead, one run for many events, and level 2 with a start on a different computer (WKS-012, WKS-016) | WK4; TH235; a security read. The causes of a wake and the start on a different computer are approved (R-989). From WK4: stop a launch whose workstream was deleted before the claim, or it starts as an ordinary run with no tools; show "The computer needs an update" when a daemon that does not know the member `tools` drops the claim, because it sends no refusal; start a new session for a Codex lead, which cannot resume with tools; permit the six tools in the mode `ask`, or an unattended lead waits for a person | Built (198790a76d): the wakes, the message to the lead, the tool that starts a piece, and what a computer says of the tools. Its security read is done, with the corrections of its findings. It waits for HT-549. These limits stay: a lead with a local model asks the person before each tool; the lead does not see the last message of an agent; the person links a pull request until TH238; the worktree of an agent is an instruction until WK11 |
| WK6 | The page on the desktop, then the phone, and the summary of the day (WKS-028) | WK1, WK3 | Not started |
| WK7 | The result and the limit: merged, reverted, needed a fix, use (WKS-025 to WKS-027) | WK3; TH238 | Not started |
| WK8 | The human check: Full auto for one night on a real project with a test branch, with two computers, one of them off | WK5, WK6, WK9 to WK11 | Not started |
| WK9 | Stop everything, with a stop that waits for a computer (WKS-029, WKS-054 to WKS-058) | WK4; a change of K10 with its ruling; a security read | Built in 14d30c8ebd: the hub and `anima code stream stop`. The page is WK6. Waits for HT-NEW-stopall |
| WK10 | The merge by the hub: the permission, the facts of WKS-035 as a pure function with its tests, one merge at a time, a project with its own procedure, a target branch that fails, and "Take it back" (WKS-034 to WKS-038) | WK3; TH238; a ruling for the contract (CON-001); a security read | In part: the rule of WKS-035 is built (1dde14297c). No code calls it yet |
| WK11 | Full auto: the lead starts its own pieces, answers questions, and stops only for the cases of WKS-040; the loop and the review are on (WKS-033, WKS-039 to WKS-043) | WK5, WK9, WK10; the tasks of the loop (Section 6.19 of agent-threads.md) and of the review (its Section 6.22); a security read | Not started |

**The way to Full auto** is WK2, WK3, WK4, WK5, WK9, WK10 and WK11. The stop button (WK9) comes before Full auto.

**The smallest useful version is WK2, WK3 and WK6, with no lead**: a page that shows the work, the decisions and what waits. The person writes the pieces and starts the threads.

A piece is Done by a merge or by the word of the person until goals with proof is built (GO3). Then a reached goal counts too.

The classes of failure of the [record](../research/workstreams/factory-and-humanlayer.md) that WK3 to WK11 must test: message, run, question, restart, permission and sleep.

## 7. How we know that it works

- There is no trial (R-982). After two weeks of use, the operator says if the page helps. If not, change it before more is built.
- A property test makes random facts. The state must never be Done with no merge, no reached goal and no word of the person.
- Two events at the same time and a repeated call start one run and one thread. A test stops the hub between the two steps.
- A test calls each tool of the lead at each level. Each call that Section 3.4 does not permit is refused in the hub.
- A property test makes random facts for WKS-035. The hub must never merge with a failed or missing check, for a fork, into a branch with no permission, or a commit that it did not examine.
- An agent asks the hub to merge a pull request of a different workstream. The hub refuses.
- The checks of the target branch fail after a merge. No other merge goes in before a repair passes.
- A computer goes off while a piece works. Its row says so, no second agent starts for the piece, and the work continues when it is back.
- A test proves that an answer to an old question changes nothing.
- An agent stops with no result. Its piece says "Stopped, nothing to show" in one minute, and the lead wakes one time.

## 8. Not in this proposal

- A right to merge for an agent, an API key or an MCP tool. Only the hub merges (WKS-034).
- A graph of tasks, milestones, estimates or a chart of time.
- A folder that agents share. OD-WKS5 asks about it.
- A model on the hub that selects work or computers.
- Many persons in one workstream (R-111).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-WKS1 | Can a workstream merge by itself? | (A) No. (B) Later, for one project that you name. (C) Yes | Decided (R-980, operator, 2026-12-28): C. The hub merges in Full auto (Section 3.7) |
| OD-WKS2 | What is the name? | (A) Workstream. (B) Track. (C) Mission | Decided (R-981, operator, 2026-12-28): A |
| OD-WKS3 | Can the lead start work that you did not accept? | (A) No. (B) Later, only for a lead that reads no text from outside. (C) Yes | Decided (R-980, operator, 2026-12-28): C. In Full auto the lead makes its own pieces and branches |
| OD-WKS4 | Where is the page? | (A) A section of Code beside Bots. (B) A tab of a project. Recommendation: A, because a workstream can have more than one project; the project shows a link | Open |
| OD-WKS5 | Do the agents of a workstream share notes other than the brief and the decisions? | (A) No. (B) A folder in the repository. (C) The shared memory, after OD-MEM1. Recommendation: A for the first version | Open |
| OD-WKS6 | Do you want the trial WK0 before anything is built? | (A) Yes, two weeks. (B) No, start with WK2 | Decided (R-982, operator, 2026-12-28): B |
