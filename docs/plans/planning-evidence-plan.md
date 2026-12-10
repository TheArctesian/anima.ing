---
kind: Plan
state: In progress
evidence: Version 2.0 (2026-12-10): R-NEW-driftchecks approves the deterministic checks against drift in the planning documents and decides OD-PE-1 to OD-PE-11 as recommended; tasks PE-T1 to PE-T13 are new. R-152 (operator, 2026-11-18) named PE-C1 and PE-C2 as read-only preparation; both are done.
---

# Plan: evidence that a task owner can use

Serves row 4.3 of [priorities.md](../plan/priorities.md). The rules stay in [rules.md](../plan/rules.md); this document owns only the tasks below and the design of the checks that they build.

Version: 2.0. Date: 2026-12-10. Version 2.0 records R-NEW-driftchecks: the operator approved the deterministic checks against drift in the planning documents (section "Checks against drift"), the tasks PE-T1 to PE-T13 and the decisions OD-PE-1 to OD-PE-11. Version 1 (2026-11-18 to 2026-11-23) held only PE-C1, PE-C2 and PE-DOC-CLEANUP (R-152).
Status: the header of this document holds the state (PLN-020). The rule texts in the section "Rule text for PE-T3" are approved by R-NEW-driftchecks. They are not rules until PE-T3 writes them in [rules.md](../plan/rules.md).

## Tasks

| Task | Work and acceptance | Depends on | State |
| --- | --- | --- | --- |
| PE-C1 | Reconcile the human-check index, detail headings, priority rows and generated queue by subject and owner. Record duplicated numbers, omitted entries and missing Results. A missing Result stays missing. Exclude the new report itself from repeated searches. Give each discrepancy to its check owner; do not renumber another branch or invent a pass. | Current main; [need-human-testing.md](../need-human-testing.md); the check owners | Done: [PE-C1 evidence record](../research/human-checks/evidence-2026-11-23.md), input dev `d6a73c7f0`; no checks changed (R-152) |
| PE-C2 | Prepare one interrupted-task handoff example: immutable branch commit, exact input main commit, changed files, task states, evidence paths, check result on that tree, remaining step and claim owner. Distinguish a past gate duration from current merge proof. List automatable prerequisites of manual checks separately from the operator's actual assertions. Do not add a probe, scheduling lock or gate-cache policy without a separate task and decision. | Current task owners; rules PLN-008, PLN-009 and PLN-022 | Done: [PE-C2 handoff evidence](../research/human-checks/interrupted-task-2026-11-23.md), after PE-C1 `49f87b1af`; no runner or acceptance changes (R-152) |

| PE-DOC-CLEANUP | Audit tracked documentation for stale guidance. Correct proven drift in place. Preserve approved requirements, historical evidence and open checks. Verify ownership and inbound references before consolidation or deletion. | PLN-011, PLN-013, PLN-016, PLN-022, R-198 | Done: scoped cleanup in commits `67c6bfc51`, `2df45f9e4` and `701db9892`. Independent review checked obligations, references and factual accuracy. The documents gate passed. |

### Tasks of the checks against drift (R-NEW-driftchecks)

Size: S is less than half a day, M is approximately one day, L is more.

| Task | Work and acceptance | Depends on | Size | State |
| --- | --- | --- | --- | --- |
| PE-T1 | Correct `humanChecks()` in `quality/src/documents/queue.ts`. It reads an entry under each h2. It accepts the two heading styles (`### HT-n: title` and `## HT-n — title`) and each form of the state line that the file has now (`Result:`, `State:`, `- State:`, `Status:`, `**State.**`). It lists an entry when its state is Open or Failed, or when the entry has no state line. A fixture test has the two styles, an entry after a `## HT-n —` heading, and a Passed entry under "Open". This is the correction of a defect (PLN-013). The commit gives the number of the checks that come back into the queue. | Nothing | S | In progress |
| PE-T2 | Before the conductor builds a train, it runs the documents gate on `dev`. If the gate fails, it builds no train, holds back no branch, and gives the first fault. The test is in `quality/tests/merge/`. | Nothing | S | Built: commit `f677ff52a`, branch `quality/pe-t2-dev-documents-gate`. The test `quality/tests/merge/dev-gate.test.ts` proves the check; a run of `merge-to-dev` on a `dev` that fails the gate has not been seen yet |
| PE-T3 | Write the rule texts of the section "Rule text for PE-T3" in [rules.md](../plan/rules.md), `AGENTS.md`, [claims/README.md](../claims/README.md) and `quality/README.md`. | R-NEW-driftchecks | S | Not started |
| PE-T4 | Human checks (section "Human checks: one entry format and a generated index"): the parser, the five signals, the generated index, and Section 4 of the operator queue from the same parse. A migration script, run one time and not kept: it writes each heading again, puts the state line first, moves the "Needs" cell of each row of the hand table into its entry, and writes Open for each entry that has no state line. It gives the operator a list of those entries. A person removes the duplicate entries (OD-PE-5, OD-PE-6). | PE-T1, PE-T2, PE-T3 | M | Not started |
| PE-T5 | The report `bun run quality:drift` (section "The report") and `bun quality/bin/landings.ts --audit` (step 1 of the migration). | Nothing (a report) | S | Not started |
| PE-T6 | The ledger `docs/plan/landings.md`, `settleClaims` in `finishMerge`, the field `continues`, `landings.ts --record`, and the signals of the section "Claims and landings". The backfill commit: the rows of the ledger from the audit, and the deletion of the claims of branches that are in `dev`. | PE-T3, PE-T5 | M | Not started |
| PE-T7 | The parser of task tables, the signals `task-id-twice`, `task-state-not-readable` and `claim-task-without-row`, and `docs/plan/known-drift.md` with its shrink-only count and its entry in `GENERATED` of `quality/src/merge/rules.ts`. | PE-T3 | M | Not started |
| PE-T8 | The derived state word in `quality:register` and the signal `task-state-stale`. The mechanical change of the state cells (step 3 of the migration) in the same commit. `AGENTS.md` tells of the two changes of habit in the same commit. | PE-T6, PE-T7 | M | Not started |
| PE-T9 | The pass by hand of the state cells, one plan for each session, until `known-drift.md` has no row for the two task signals (step 4 of the migration). Correct TH97 to TH99 of `agent-threads.md` and T1 to T4 of `extensions-plan.md`. | PE-T8 | L, in parallel | Not started |
| PE-T10 | The signal `approved-proposal-not-moved`. Move `watchdog.md` and `user-documentation.md` to `docs/plans/`. | PE-T3, PE-T7 (the file of counts) | S | Not started |
| PE-T11 | The two columns "Waits for" and "Note" in Section 4 of the priorities, the new text of its rows, and the three signals of the section "The priorities". | PE-T4, PE-T8 | M | Not started |
| PE-T12 | On a push of a work branch: when the branch changes a path that is not a document, no claim names the branch, and no commit of the branch has the trailer `Claim: none (<reason>)`, the gates say so. First a warning in the summary of the run; an error when the warning gives less than one false alarm in a week (OD-PE-9). It runs in `quality/bin/gates.ts`, not in the merge. | PE-T8, two weeks of the report | S | Not started |
| PE-T13 | The release record without a version that a person keeps (OD-PE-8). | OD-PE-8 | S | Not started |

Order: PE-T1, PE-T2 and PE-T5 now. Then PE-T3. Then PE-T4 and PE-T6 in either order, PE-T7, PE-T8, and PE-T9 to PE-T13.

## Checks against drift

### Where a check runs

A check of the documents is one of four kinds. PLN-026 (PE-T3) makes this table a rule.

| Kind | Reads | Runs in | Can stop a merge |
| --- | --- | --- | --- |
| Gate | The files of the commit and the history of that commit | `quality:documents`: in `gates`, `gates:fast`, the run on GitHub, and `finishMerge` on each merge commit | Yes. It holds back only the branch that brings the fault. |
| Generator | The files of the commit | `quality:register`, which `finishMerge` runs before it commits | No. It repairs. |
| Merge step | The files, the name and the tip of the merged branch | `finishMerge` | No. It writes; it does not refuse. |
| Report | The branches of origin and the clock | `bun run quality:drift`, by hand and at the start of a session | Never |

- A gate does not read a branch of origin, the clock or GitHub. A gate whose result changes with no commit to `dev` makes `dev` fail by itself. Then each branch of a train is held back until it moves.
- A fault that the generator can repair does not stop a merge: `finishMerge` runs the generator first.
- The merge path is `finishMerge` in `quality/src/merge/finish.ts`. The train (`quality/bin/train.ts`) and `quality/bin/merge.ts` both call it.

### The state of a task

Three sources give the state of a task. Each source is a file of the commit.

1. A claim (`docs/claims/<task>.md`, PLN-022): a session builds this task on this branch now.
2. A landing: one row in the ledger `docs/plan/landings.md`. Only `finishMerge` writes it.
3. A word that a person writes in the State cell of the row: Done, Cancelled or Parked.

`quality:register` writes the first word of the State cell of each task row:

| Word of a person in the cell | Claim for (plan, task) | Landing for (plan, task) | State word |
| --- | --- | --- | --- |
| Done, Cancelled or Parked | No | Any | Not changed |
| Done, Cancelled or Parked | Yes | Any | Not changed; the gate fails (`finished-task-has-claim`) |
| None | Yes | Any | In progress |
| None | No | One or more | Built |
| None | No | None | Not started |

Built means: the work is in `dev`, no session holds the task, and no person wrote Done.

Rules for a row:

- A task table is a table whose header starts with the cell `Task` and has a cell `State`.
- The first cell of a row is the identifier of the task: letters, digits and `-`, with optional `**`. A document uses an identifier for one row only. An identifier can be in two documents.
- The State cell is `Word`, `Word. note` or `Word: note`. `Word` is one of Not started, In progress, Built, Done, Cancelled and Parked. The note says what is built and what is not built. It does not say where a branch is.
- A claim binds to a row when its `plan` is the path of the document and its `task` is the first cell, with no difference of case. A claim for a defect with no row binds to no row; it still gets a landing.
- The generator changes only the first word, and only when the cell starts with Not started, In progress or Built. It does not change a different cell, and the gate gives `task-state-not-readable` for it.

### The ledger and the merge step

`docs/plan/landings.md` is a record. Its rows are `| Task | Plan | Branch | Commit |`. `Commit` is the tip of the merged branch. A row is added and never changed. The ledger is a file of the commit, so the generator and the gate give the same result for one tree.

`settleClaims` in `quality/src/merge/` runs first in `finishMerge`:

1. Read the claims of HEAD and of the worktree. Take each claim whose `branch` is the merged branch.
2. For each claim, add one row to the ledger.
3. For each claim that the worktree still has: if it has the line `continues: yes`, keep it. If not, delete it.
4. `quality:register` then writes the state words.

It never refuses. A branch with no claim merges as before. A merge by hand that does not use the script runs `bun quality/bin/landings.ts --record <branch>`, which runs the same code.

| Case | Result |
| --- | --- |
| One branch, more than one task | One merge writes one row for each claim, deletes each claim, and each row becomes Built. |
| A branch merges a part and continues | The claim of each task that is not finished has `continues: yes`. That task stays In progress. |
| One task on two branches, one after the other | Claim 1 merges: Built. A new claim: In progress. The second merge: Built, with two rows in the ledger. |
| The session stops before the end | It deletes its claim on `dev` (AGENTS.md step 8). The row becomes Not started, and the note says where the work is. |
| The claim names a branch that is not the pushed branch | Nothing binds. The report shows it; PE-T12 prevents it. |
| Work with no claim | The row stays Not started. Only PE-T12 closes this. |

### Migration of the rows that exist

1. Audit, one time, with the branches of origin (`bun quality/bin/landings.ts --audit`, a script, not a gate). It gives the proposed rows of the ledger, the claims to delete, and the rows whose words do not agree.
2. Add the rows of the ledger from that output in one commit, and delete the claims of merged branches in the same commit.
3. A script changes the cells where the change is mechanical: a cell that is only a word, or `Word (`, `Word,` or `Word on` and more text, becomes `Word. rest`.
4. A person changes the other cells, one plan in each session, and removes "not merged" and "on `main`" from the notes.
5. Rows that are Done do not change. Documents under `docs/archive/` and `docs/plans/phase-3/` are not read.

### Human checks: one entry format and a generated index

An entry of [need-human-testing.md](../need-human-testing.md) has this form:

```text
### HT-317: The switch "Takes work" at a real machine

Result: Open.
Needs: A Mac and a Linux computer with the daemon of this build.
```

- The heading is `### HT-nnn: title`. A suffix (`HT-188-code`) is permitted.
- The first line of text below the heading is `Result: ` and one of Open, Passed, Failed and Deferred. Passed and Failed have ` (operator, YYYY-MM-DD)` after them. Deferred has ` (R-nnn` after it.
- `Needs:` is optional, on the next line.
- The place of an entry in the file does not give its state. A new entry goes at the end. Nothing is moved. The union merge of the file stays.
- `quality:register` writes, between two marker comments at the top of the file, the index `| Entry | Subject | Needs | Result |` of each entry that is not Passed: Failed, then Open, then Deferred, then by number. Section 4 of the operator queue is the Open and Failed entries of the same parse. The tables "Open" and "Deferred" and the headings "Passed" and "Deferred" go. The section "Checks that other documents hold" does not change.

| Signal | Rule |
| --- | --- |
| `human-check-heading` | A line that starts with `#` and then names `HT-` first does not have the form of a heading. |
| `human-check-without-result` | The entry has no `Result:` line of the form above. |
| `human-check-number-twice` | Two headings have one identifier. |
| `human-check-title-twice` | Two entries have one title (case and spaces are not compared). |
| `human-check-index-stale` | The generated index is not the index that the entries give. |

### Claims and landings

| Signal | Rule |
| --- | --- |
| `claim-of-landed-branch` | A claim with no `continues: yes` whose task, plan and branch are a row of the ledger. |
| `finished-task-has-claim` | A claim binds to a row whose word is Done, Cancelled or Parked. |
| `claim-not-complete` (more) | `continues`, when it is there, is `yes`. |

The merge step has tests with a temporary repository, as `quality/tests/merge/commit.test.ts` has: one claim; a claim that the branch deleted; eight claims on one branch; `continues: yes`; a branch with no claim; a claim that names a different branch.

### Task rows

| Signal | Rule |
| --- | --- |
| `task-id-twice` | One identifier is the first cell of two rows of task tables in one document. |
| `task-state-not-readable` | A State cell of a task table does not start with one of the six words. |
| `task-state-stale` | The first word is Not started, In progress or Built, and it is not the derived word. |
| `claim-task-without-row` | The plan of a claim has task tables, and no row has the task as its first cell. |

`docs/plan/known-drift.md` is a generated table `| Signal | Document | Count |` for `task-id-twice`, `task-state-not-readable` and `approved-proposal-not-moved` only. `quality:register` makes a count smaller and never larger. The gate fails when a document has more faults than its count. A signal is an error for a document when its count is 0. The file is in `GENERATED` of `quality/src/merge/rules.ts`.

### An approved proposal is a plan

| Signal | Rule |
| --- | --- |
| `approved-proposal-not-moved` | A document in `docs/proposals/` has a `state:` that starts with Approved, In progress or Done (PLN-007, PLN-018). |

### The priorities

The last column of Section 4 of [priorities.md](../plan/priorities.md) becomes two columns:

- `Waits for` holds only identifiers: human checks, decisions, and tasks with the link to their document, or `Nothing.` A thing with no identifier is one short phrase in quotes. A range is written `G2 to G8`.
- `Note` holds the history and the reasons. No check reads it.

| Signal | Rule |
| --- | --- |
| `waits-for-settled-check` | An `HT-` in the cell is Passed. |
| `waits-for-settled-decision` | A decision in the cell has a row whose last cell is settled, or has no row. |
| `waits-for-finished-task` | A task in the `Agent:` part is not a row of its document, or its word is not Not started or In progress. |

### The report

`bun run quality:drift` (`quality/bin/drift.ts`) reads the branches of origin after `git fetch`. It is not a gate. It exits with 0 unless `--strict` is given. For each claim it gives the days since `started`, whether origin has the branch, the day of its last commit, and whether its tip is in `dev` with a commit after the claim. Its lines are: `merged, claim not deleted`, `never pushed, N days`, `no commit for N days`, and `continues: yes and no commit since the last landing`. A session reads it at step 4 of the start of a session in `AGENTS.md`.

### The release record

No check. The cell "Newest version" gives the command (`git rev-list --first-parent --count origin/main` and the `curl` of `latest.json`), not a number (OD-PE-8, PE-T13).

### What is not built

A gate on the age of a claim, on names of branches in text, on `OD-` near the word "open", on the release record, on the text "on `main`", or on version and date lines. A comparison of a hand table with the entries of the human checks: the table is generated. A check that a Done cell names evidence. A rule that a task identifier is unique in all documents. A deletion of old rows of `landings.md`.

## Rule text for PE-T3

R-NEW-driftchecks approves these texts. PE-T3 writes them in [rules.md](../plan/rules.md) with the number of that ruling. If a different session takes the numbers PLN-025 and PLN-026 first, PE-T3 uses the next free numbers.

New rule PLN-025, "The merge and the claim give the state of a task":

> A task is Not started, In progress, Built, Done, Cancelled or Parked. A person or an agent writes only Done,
> Cancelled and Parked. `bun run quality:register` writes the other three words. Not started: no claim holds the
> task and no work for it is in `dev`. In progress: a claim holds the task (PLN-022). Built: work for the task is in
> `dev`, no claim holds the task, and the task is not Done. landings.md has one row for each task of each branch that
> the merge into `dev` took: the task, the plan, the branch and the commit. Only the merge writes that row. The merge
> also deletes each claim that names the merged branch. If the branch lands in parts, the claim has the line
> `continues: yes`, and the merge keeps it; the session removes that line before the last part. The State cell of a
> task row starts with one of the six words. Text after the word is a note. The note says what is built and what is
> not built. It does not say where a branch is. Do not write Not started, In progress or Built by hand, and do not
> write a row of landings.md by hand. Done needs evidence (PLN-009). The gate fails when a State cell starts with a
> different word, when its word is not the word that the claims and the landings give, when one document uses a task
> identifier for two rows, and when a claim stays for a branch that landed.

New rule PLN-026, "A gate reads the commit only":

> The documents gate reads the files of a commit and the history of that commit. It does not read a branch of
> origin, the clock or GitHub. The result for one commit is the same on each computer and on each day. A check that
> needs a branch of origin or the time is a report (`bun run quality:drift`). A report does not stop a merge.

Changes to the rules that exist:

- PLN-006, the last sentence becomes: "The first cell of the row is the identifier of the task. A document uses an identifier for one row only. The row has a cell State (PLN-025) and gives the commits."
- PLN-007, the last paragraph becomes: "A task is Not started, In progress, Built, Done, Cancelled or Parked (PLN-025)." The sentence about a task that is In progress with no claim is deleted.
- PLN-008, the first sentence becomes: "The merge into `dev` moves the state of a task (PLN-025). A session writes Done, Cancelled or Parked in the commit that records the evidence or the decision."
- PLN-014, add: "An entry starts with the heading `### HT-nnn: title`. The first line below the heading is `Result:` and one of Open, Passed, Failed and Deferred. The place of an entry in the document does not show its state: do not move an entry. `bun run quality:register` writes the index of the entries that are not Passed. Two entries do not have one number or one title."
- PLN-017, add the signals of this plan to the list of failures, and: "The file known-drift.md gives, for each document, the number of faults that were there when a check started. A number in it can only get smaller."
- PLN-020, add: "`bun run quality:register` also writes the state word of each task row (PLN-025), the index of the human checks (PLN-014) and known-drift.md."
- PLN-022, "The commit that merges the work deletes the claim" becomes "The merge into `dev` deletes the claim (PLN-025). The session does not delete it on its branch." Add: "`branch` is the name of the branch that the session pushes." Add to the sentence about the gate: "or when a claim stays for a branch that landed."
- PLN-023, add: "In Section 4, the cell "Waits for" holds identifiers only: human checks, decisions, and tasks with the link to their document. The cell "Note" holds the reason. The gate fails when the cell names a check that is Passed, a decision that is decided, or a task that is Built, Done, Cancelled or Parked."

`AGENTS.md` and [claims/README.md](../claims/README.md) change with PLN-025: step 5 (the claim commit also holds the state word that `quality:register` writes), step 7 ("delete your claim" goes; "set the state" becomes "write Done only with its evidence"), and the sentence that a claim push can go directly to `dev`, which also permits the row of the claimed task.

## Open decisions

| Decision | Question | Recommendation | State |
| --- | --- | --- | --- |
| PE-D1 | After PE-C1, who resolves check identity before two branches merge? | The integration owner and both check owners compare subjects and evidence on current main; take a fresh number only at integration. | Open. The existing numbering rule is unchanged. The signal `human-check-title-twice` (PE-T4) answers a part of it |
| PE-D2 | Does the owner want a scripted preflight or coordinated gate scheduling after PE-C2? | First measure the missing prerequisite and contention; approve a small interface separately. Do not treat a rerun under lower load as evidence that a failure was harmless. | Open. No new runner or fixture is approved |
| OD-PE-1 | Do you approve PLN-025: `quality:register` writes Not started, In progress and Built; a person writes only Done, Cancelled and Parked; "Built" becomes a word of the rules? | Yes. It removes the class of fault that the audit found most frequently. | Decided: yes, as recommended (R-NEW-driftchecks) |
| OD-PE-2 | Is the derived word written into the row of the plan, or into one generated board of all tasks, with the State cell of a plan only for Done? | Into the row. A reader of a plan sees the state there, and PLN-006 stays true. The cost is that a merge changes one word in a plan file. | Decided: into the row, as recommended (R-NEW-driftchecks) |
| OD-PE-3 | Does the merge delete each claim of the merged branch, with `continues: yes` to keep one? | Yes. One branch with one landing is the usual case; the claim that a session forgets to delete is the fault to remove. | Decided: yes, as recommended (R-NEW-driftchecks) |
| OD-PE-4 | Do you approve PLN-026 (no gate reads origin, the clock or GitHub)? | Yes. It is the reason that the checks of claim age, branch names and the release record are reports. | Decided: yes, as recommended (R-NEW-driftchecks) |
| OD-PE-5 | The human-check entries that are in the file two times with two numbers (HT-243 and HT-253 and their families): can the later copy be deleted, although the list says "do not delete an entry"? | Yes, by this ruling, with each reference moved to the lower number. | Decided: yes, as recommended (R-NEW-driftchecks) |
| OD-PE-6 | The entries with no state line, and the entries under "Passed" that say Open: who sets them? | The script writes Open for each entry with no line and changes no other state. The operator gets the list and sets Passed where the operator did the check. | Decided: as recommended (R-NEW-driftchecks) |
| OD-PE-7 | A claim whose branch was never pushed: does something delete it automatically? | Not at first: the report shows it at the start of each session. After two weeks of the report, the conductor deletes a claim that is older than 7 days and has no branch on origin. Never delete a claim only because its branch has no new commit. | Decided: as recommended (R-NEW-driftchecks) |
| OD-PE-8 | The release record: remove the "Newest version" that a person keeps, or keep it and accept that it is late? | Remove it; the cell gives the command and the feed. No gate. | Decided: remove it, as recommended (R-NEW-driftchecks) |
| OD-PE-9 | Must a branch that changes code have a claim that names it, or the trailer `Claim: none (<reason>)`? | Yes, as an error, after the warning shows less than one false alarm in a week. It makes PLN-025 complete. | Decided: yes, as recommended (R-NEW-driftchecks) |
| OD-PE-10 | `hosted-mode.md` is Approved and in `proposals/`; `agent-threads.md` is "Direction decided" and sessions build from it as a plan. Move them? | Move `hosted-mode.md` at a time with few open branches that change it. For `agent-threads.md`, decide its state first; the gate cannot. | Decided: as recommended (R-NEW-driftchecks). The state of `agent-threads.md` stays a question for the operator |
| OD-PE-11 | Version and date lines that a person keeps: remove them? | No change and no check. PLN-005 and PLN-018 use the version for review rounds; a check against the dates of commits fails on a correction of spelling. | Decided: no change, as recommended (R-NEW-driftchecks) |
