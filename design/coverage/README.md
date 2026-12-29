# Anima.ing coverage

The [programme](../../docs/plans/ui-site-language-plan.md) defines the migration and its completion rules.
[Tasks](tasks.json) gives the ordered phase dependencies and acceptance conditions.
The current device uses the isolated worktree `wt-ds-program`. Use one owner for this worktree.
A recovery tick checks the active goal, agents, checkpoint and existing work before starting another job.
Never run a second worker against the same task. Check active worktrees before resuming inherited work.

## Refresh

Fetch `origin/dev` and run `bun run --cwd design coverage`. The local scanner reads committed regular
files directly from Git objects. It uses the fetched revision even when this worktree has edits.
The scanner neither installs nor runs the incoming application. A SQLite writer lease in Git's common directory serializes scans across worktrees.
A competing process exits immediately and the operating system releases the lease if a worker dies. A failed scan leaves the previous dashboard intact.

To compare two explicit commits run `bun run --cwd design coverage --base=<older-sha> --ref=<newer-sha>`.
Omitting the base compares against [the pinned checkpoint](checkpoint.json). Scans never update this
checkpoint. Review all removals and dependency impacts before explicitly advancing it. Refresh against the current dev after inspecting a branch. The optional `--strict`
check fails for pending coverage or dynamic cases. Passing this diagnostic alone never authorizes a merge.

Open `design/.coverage/current/index.html`. The sibling files are machine-readable.

| File | Purpose |
| --- | --- |
| inventory.json | Source SHA, surface fingerprints, provisional phase, case declarations and evidence measures |
| graph.json | Resolved relative and $lib imports, CSS imports and literal dynamic imports |
| drift.json | Additions, removals, direct changes and affected consumers since the pinned checkpoint |
| backlog.json | Unverified measures for each candidate plus known states lacking a scenario |

For iOS packages in `apps/desktop/<plugin>/ios/`, the inventory reads Swift Testing declarations
under `Tests/`, including nested packages. It records the suite and method and flags parameterized
tests for runtime enumeration. Conditional compilation and device availability still require checking
the actual test run. Discovery alone grants no visual or regression credit.

For standalone windows in `apps/client/src/<name>/`, the scanner links each Svelte component
to its host `index.html`, sibling `main.ts`, `main.js` or `main.mjs` and `apps/client/vite.<name>.config.ts`
when present. It follows the startup module’s imports, including styles. Review windows using other
entry names separately.

Ignored snapshots are local working files. Keep dated milestones, evidence links and exceptions in this
directory. Protect the source, never collect session secrets, and use synthetic data for visual tests.

## Limits and decisions

Phase assignment is provisional. A path is a candidate and may contain many gated states. Static imports
miss runtime dispatch and some aliases. Shared tokens and global assets invalidate
client fingerprints together. Non-client platform dependencies use a conservative group fingerprint.
Evidence transfers only with matching fingerprints and explicit, named revalidation at the new commit.
Use the full scenario fingerprint in each binding’s blob field, including harness and fixture dependencies.
Renames produce both a removal and an addition. Review both before transferring any evidence.
Generated and dynamic gallery cases need an actual run and case enumeration. No platform is excluded by default.

Add a record conforming to `Review` in [register.ts](../src/coverage/register.ts) to [reviews.json](reviews.json)
only after checking reachability and required states. Link each case to the scenario ID, expected result,
configuration and evidence. Keep failures and revisions. A review requires the named reviewer and both images.
An exclusion must have a reason, owner, evidence and revisit condition. Exclusions are held for manual audit
and never automatically subtract from the denominator. No script writes review decisions or golden images.

## Enumerate the WebKit gallery

Use only a reviewed checkout with committed sources. Build the client and run
`bun run --cwd design coverage:gallery`. This executes the local Playwright configuration.
The printed folder contains cases.json for that revision. Each row carries the Playwright ID,
title path, declared status, source location and any unambiguous declaration and screen links.
Review the missing declarations, unbound cases and skipped IDs separately. A listing gives no
execution or approval credit. Use the static scanner alone on incoming, unreviewed sources.

## Scheduled handoff

Run `bun design/bin/window.ts status` from the programme worktree to see active work and recent outcomes.
Use `bun design/bin/window.ts claim recovery` for a recovery tick. Other schedules use drift, nightly, daily
or weekly. An atomic claim covers all linked worktrees. Continue only when claimed. Record any other due
work with the active owner to avoid losing it. Complete a claim with `bun design/bin/window.ts finish TOKEN "outcome and commit"`.
On interruption check the active thread, processes, agents and worktree before recording a verified interruption.
Never expire an active claim on elapsed time alone. The next tick may resume unfinished work.
The native scheduler stores the local thread and schedule IDs. Keep those identifiers off shared branches.

## Evidence integrity

The scanner uses the committed local HEAD ledger and refuses edits to scanner or ledger files.
Inventory records both the source SHA and the ledger revision. Refresh the listing on the exact
reviewed source checkout before scanning. Bind gallery cases with the Playwright keys and
fingerprints from inventory.json under bindings. A static screen name alone cannot earn credit.
Absent or invalid listings and skipped or unmapped cases go to backlog.json. A change to a
declaration, fixture, harness or linked screen requires a new comparison.

The [artifact tests](../tests/coverage/artifacts.test.ts) show the manifest format.
Store each approved synthetic artifact and its JSON manifest by the lowercase SHA-256 digest
of its bytes under design/coverage/artifacts. Reference the manifest digests from the review.
Keep private data out of evidence. A before and after pair needs distinct capture revisions,
an explicit reviewer decision and verifiable PNGs. Regression evidence needs a successful exit
code and a retrievable log. Revalidation needs a separate manifest explaining the transfer.

For dynamic browser specs, also run `bun run --cwd design coverage:browser` on that checkout.
Each configured engine is listed separately. The scanner exposes engine-specific bindings
and keeps skipped cases pending. Reproduce the combined snapshot with
`bun run --cwd design coverage --ref=HEAD`. Keep the default scan for incoming dev revisions.

## Preserve prior reviews

The scanner reads [review history](review-history.json) in index order, then [active reviews](reviews.json).
Each history entry names the SHA-256 of the exact JSON file bytes in `history/<digest>.json`.
Keep every file below the 32 MiB Git read limit. When rotating records, move only a contiguous
prefix of older entries, retain the latest entry for each surface in the active file and append
the new digest to the index. Compare the complete ordered record sequence and the scan before
and after rotation. Editing a historical decision requires a new record. Never change an archive.
