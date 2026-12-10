---
kind: Plan
state: Approved
evidence: R-152 (operator, 2026-11-18) names PE-C1 and PE-C2 as read-only preparation. No parser, claim, gate or acceptance policy changes are approved.
---

# Plan: evidence that a task owner can use

Serves row 4.3 of [priorities.md](../plan/priorities.md). The rules stay in [rules.md](../plan/rules.md); this document owns only the tasks below.

## Tasks

| Task | Work and acceptance | Depends on | State |
| --- | --- | --- | --- |
| PE-C1 | Reconcile the human-check index, detail headings, priority rows and generated queue by subject and owner. Record duplicated numbers, omitted entries and missing Results. A missing Result stays missing. Exclude the new report itself from repeated searches. Give each discrepancy to its check owner; do not renumber another branch or invent a pass. | Current main; [need-human-testing.md](../need-human-testing.md); the check owners | Done: [PE-C1 evidence record](../research/human-checks/evidence-2026-11-23.md), input dev `d6a73c7f0`; no checks changed (R-152) |
| PE-C2 | Prepare one interrupted-task handoff example: immutable branch commit, exact input main commit, changed files, task states, evidence paths, check result on that tree, remaining step and claim owner. Distinguish a past gate duration from current merge proof. List automatable prerequisites of manual checks separately from the operator's actual assertions. Do not add a probe, scheduling lock or gate-cache policy without a separate task and decision. | Current task owners; rules PLN-008, PLN-009 and PLN-022 | Done: [PE-C2 handoff evidence](../research/human-checks/interrupted-task-2026-11-23.md), after PE-C1 `49f87b1af`; no runner or acceptance changes (R-152) |

| PE-DOC-CLEANUP | Audit tracked documentation for stale guidance. Correct proven drift in place. Preserve approved requirements, historical evidence and open checks. Verify ownership and inbound references before consolidation or deletion. | PLN-011, PLN-013, PLN-016, PLN-022, R-198 | Done: scoped cleanup in commits `67c6bfc51`, `2df45f9e4` and `701db9892`. Independent review checked obligations, references and factual accuracy. The documents gate passed. |

### Tasks of the checks against drift

The operator approved these tasks in chat on 2026-12-10. The plan of all the tasks and the ruling are on the branch `docs/planning-evidence-drift-checks`. Size: S is less than half a day.

| Task | Work and acceptance | Depends on | Size | State |
| --- | --- | --- | --- | --- |
| PE-T1 | Correct `humanChecks()` in `quality/src/documents/queue.ts`. It reads an entry under each h2. It accepts the two heading styles (`### HT-n: title` and `## HT-n — title`) and each form of the state line that the file has now (`Result:`, `State:`, `- State:`, `Status:`, `**State.**`). It lists an entry when its state is Open or Failed, or when the entry has no state line. A fixture test has the two styles, an entry after a `## HT-n —` heading, and a Passed entry under "Open". This is the correction of a defect (PLN-013). The commit gives the number of the checks that come back into the queue. | Nothing | S | In progress |
| PE-T2 | Before the conductor builds a train, it runs the documents gate on `dev`. If the gate fails, it builds no train, holds back no branch, and gives the first fault. The test is in `quality/tests/merge/`. | Nothing | S | In progress |

## Open decisions

| Decision | Question | Recommendation | State |
| --- | --- | --- | --- |
| PE-D1 | After PE-C1, who resolves check identity before two branches merge? | The integration owner and both check owners compare subjects and evidence on current main; take a fresh number only at integration. | Open. The existing numbering rule is unchanged |
| PE-D2 | Does the owner want a scripted preflight or coordinated gate scheduling after PE-C2? | First measure the missing prerequisite and contention; approve a small interface separately. Do not treat a rerun under lower load as evidence that a failure was harmless. | Open. No new runner or fixture is approved |
