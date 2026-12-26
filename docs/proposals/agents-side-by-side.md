---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. SBS-001 to SBS-025 are not approved. Nothing is built from it. Its open decisions are OD-SBS1 to OD-SBS5.
---

# Proposal: agents side by side (a warning before two agents collide, and one heavy command at a time)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use. It serves row 4.24 of the [priority order](../plan/priorities.md).
Identifiers: SBS-001 to SBS-025, OD-SBS1 to OD-SBS5, tasks SS0 to SS6.
Language: STE (design specification Section 0).

## 1. The proposal in short

A person who runs ten agents has two problems that one agent does not have:

1. **Two agents change the same code.** Each works in its own worktree, so nobody sees it until the merge.
2. **Two agents start a heavy build.** Then the computer is slow for all, and tests fail for no real reason.

This proposal gives Code two small functions: a **warning** when the work of two threads touches the same place, and a **line** for heavy commands. Neither stops an
agent by force. R-289 stays.

## 2. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25).

| Part | Today | Where |
| --- | --- | --- |
| A worktree for each thread | Built | `crates/daemon/src/threads/git/worktree.rs`; THR-271 for bots |
| The changed files of a thread | Built: the runner reads the Git state of each thread | `crates/daemon/src/threads/git/{changes,status}.rs`, `runner/git_reads.rs` |
| Threads that know of each other | Only in one tree (THR-069) | |
| A line for work of the hub | Built for jobs, with placement | [jobs.md](jobs.md) |
| A line for a command in a thread | None | |
| A guard on the number of threads | Guidance at 3, 5 and 10 | THR-114 |
| The claims and the merge train of this repository | A habit of one repository, made with files and scripts | `docs/claims/`, `quality/bin/train.ts` |

### 2.1 Overlap (PLN-004)

[agent-threads.md](agent-threads.md) owns the worktree, the Git reads and the tree. This proposal reads them and adds no Git write. [jobs.md](jobs.md) owns work that the hub places on
a machine. The line of Section 4 is for commands that an agent starts by itself in its own shell. A merge line for all repositories is not here (Section 9).

## 3. Requirements: the warning

- **SBS-001.** The runner must compare the threads of one repository on one computer. For each thread it takes the files that changed since the point where its branch left the
  base branch, with the changes that are not committed.
- **SBS-002.** The compare runs when a turn ends and when a commit is made. It must not run during a turn more than one time each minute.
- **SBS-003.** There are three words:

| Word | Meaning | What occurs |
| --- | --- | --- |
| **Same file** | Two threads changed one file in different places | A quiet line in the panel Changes |
| **Will conflict** | A trial merge of the two in memory fails | A mark on both rows of the list, and a message to both agents |
| **Same task** | Two threads have the same issue or the same branch | A question to the person when the second starts |

- **SBS-004.** The trial merge must write nothing in a worktree, a branch or the index of the person. Its limit is 5 seconds. After that the word is "Same file".
- **SBS-005.** Generated files and lock files are left out. The list comes from the Git attributes of the repository and a short default list. The person can add a path.
- **SBS-006.** A thread that is settled or archived is in the compare only if its branch is not merged.
- **SBS-007.** The message to an agent is a fixed text of Anima.ing with facts: the files, the lines and the title of the other thread. It has no text of the other agent. It arrives at the end of the
  turn (as THR-200).
- **SBS-008.** The same pair and the same files give one message. A new message comes only when a new file joins.
- **SBS-009.** An agent can ask "who else works here?" with a read tool. It gets the titles, the files and the states of the other threads of the repository.
- **SBS-010.** The person sees the pair, the two changes side by side, and three actions: **Tell one to wait**, **Open both**, **Ignore this pair**.
- **SBS-011.** Nothing is locked. An agent can continue. The warning is a fact and not a permission.
- **SBS-012.** Work of a person outside Anima.ing in the main checkout is shown as "You", when the checkout is in the list of folders of the runner.

### 3.1 More than one computer

- **SBS-013.** Two computers can compare through the hub. Each sends the names of the changed files of a repository and the commit, and never the content. This happens only when the switch of the
  device for its threads is on (OD-THR19).
- **SBS-014.** Across computers there is only "Same file" until both branches are pushed. After that the trial merge can run on a computer that has both.

## 4. Requirements: the line for heavy commands

- **SBS-015.** `anima heavy -- <command>` runs a command when there is a free place. Until then it waits and says its place in the line. It gives the output and the exit status of the command without a change.
- **SBS-016.** A computer has one heavy place by default. The person can set 1 to 4.
- **SBS-017.** The place is held by the process. When the process ends in any way, also by a crash or a kill, the place is free. No file that stays can block the line.
- **SBS-018.** The line is in the order of arrival. The person can move a command to the front, run it now beside the others, or cancel it.
- **SBS-019.** A command that waits for 30 minutes asks the person. A command that runs for more than 2 hours is shown, and is not stopped.
- **SBS-020.** Code shows one line: "**Heavy:** tests of *Fix login* · 2 wait". A thread that waits has the state "Waits for the computer" and not "Working".
- **SBS-021.** How the agent knows: the person adds the commands to an instruction ([layered-instructions.md](layered-instructions.md)), for example "run `bun run gates` with `anima heavy`". Anima.ing changes no
  command of an agent by itself.
- **SBS-022.** The command works with no hub and no network. A person in a terminal and a program that is not an agent can use it too.
- **SBS-023.** When a job of the hub runs on the same computer, it takes the place too, so that the two lines do not fight (USE-004).

### 4.1 Both

- **SBS-024.** The daemon keeps no content of a file and no command text in a log (LOG-007). The line keeps the command in memory only.
- **SBS-025.** Each function has its `anima` command, then its MCP read tool, then the client (CMD-030).

## 5. What the person sees

In the list of threads, two rows have a small mark. The person points to it: **"Will conflict with *New sign-in page*: `auth.rs`, lines 40 to 62."** They select
**Tell one to wait**. That agent finishes its turn and stops, with the reason. When the other branch is merged, the thread says: "The other work is merged. Continue?"

## 6. Security

- A title of a thread can hold a private name. It goes to an agent of a different vendor through SBS-009. The title is cleaned and capped, as THR-018 does.
- `anima heavy` runs a command as the user who called it, in the same folder. It gives no new right, and it must not use a shell to build the command.
- A program of the same user could hold the place forever. SBS-018 lets the person go around it.

## 7. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| SS0 | A count on old branches of this repository: how many pairs were open at the same time, and how many had a real conflict. It tells if the warning is useful or only noise | Nothing | Not started |
| SS1 | `anima heavy`, alone, with the line and its display in the terminal | OD-SBS1 | Not started |
| SS2 | The compare as a pure function, and the trial merge, with tests on made repositories | SS0, OD-SBS2 | Not started |
| SS3 | The marks and the pair in Code, after a mockup | SS2 | Not started |
| SS4 | The message to the agents and the read tool | SS3 | Not started |
| SS5 | The line in Code, and the place for the jobs of the hub | SS1 | Not started |
| SS6 | More than one computer | SS4, a contract text and its ruling | Not started |

**The smallest useful version is SS1.** It is one command, it needs no contract, and the operator can use it on the same day.

## 8. How we know that it works

- SS0 sets the bar. If more than half of the "Same file" pairs merged with no work, "Same file" must never notify.
- A test kills the holder of the place in ten ways. The next command must start in less than 2 seconds.
- A test starts 20 commands at one time. Only one may run, and the order must be correct.
- A test compares the worktrees before and after 1,000 trial merges. No byte may change.
- After four weeks: how many conflicts at a merge had no warning before. The target is less than 1 of 10.

## 9. Not in this proposal

- A lock on a file, and an agent that is stopped by force.
- An automatic solution of a conflict.
- A merge line that tests and lands branches for each repository. It is a large function with an owner of its own; this repository has its train.

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-SBS1 | Is the heavy line something that the agent asks for, or is it automatic? | (A) The agent calls `anima heavy`, by your instruction. (B) Anima.ing finds heavy commands and puts them in the line. Recommendation: A. B must change commands of an agent, and will be wrong at times | Open |
| OD-SBS2 | What does a warning do? | (A) It tells the agents and you, and stops nothing. (B) It stops the second agent. Recommendation: A, as R-289 | Open |
| OD-SBS3 | How many heavy commands can run at one time? | (A) 1, and you can change it. (B) By the free memory and processor. Recommendation: A | Open |
| OD-SBS4 | Can computers send the names of changed files to the hub? | (A) Yes, with the switch that shares the threads. (B) No, only one computer. Recommendation: A, as the last task | Open |
| OD-SBS5 | Do agents get the titles of other threads? | (A) Yes, cleaned and short. (B) Only the file names. Recommendation: A, because "who and why" lets an agent decide to wait | Open |
