# quality

Repository checks that Clippy and ESLint do not cover. Run with bun from `quality/`.

| Command | Spec | Checks |
|---|---|---|
| `bun run limits` | CQ-010, REPO-005 | Code lines per file (300) and measured files per folder (12) |
| `bun run baseline -- --base <ref>` | CQ-011 | `baseline.json` has no new path, new signal or larger value than at `<ref>` (default `origin/dev`) |
| `bun run clones -- --base <ref>` | FAS-014 | No lane holds more clone pairs among the files that the branch changed than at its merge base with `<ref>`; `--counts` prints the pairs of the whole tree for each lane, `--update` lowers `clones.json` |
| `bun run names` | CQ-030 | Banned words in file, folder and type names |
| `bun run imports` | REPO-004 | No hub domain uses another domain's `store`; no domain cycle |
| `bun run documents` | PLN-014, PLN-016, PLN-017, PLN-019 to PLN-023 | Document links resolve; each plan is in the register, each work item in its index and each mockup in its index (PLN-019); each plan gives its kind and state in its header and the register agrees (PLN-020; `bun run register` writes it); a number of the rulings log names one ruling (PLN-021); a claim is complete and one claim holds a task (PLN-022; `claim-not-complete`, `task-claimed-twice`); a mockup in state Built names the commit it was compared at in its record, and no layout file of its screens has a later commit; the table of the index is the one the records give (PLN-019; `mockup-not-compared`, `mockup-commit-not-found`, `mockup-without-screens`, `screen-changed-after-mockup`, `mockup-table-stale`, `mockup-table-not-generated`, `mockup-record-without-mockup`); the operator queue agrees with the documents and a task for an agent links to a document whose state permits a build (PLN-023, PLN-007; `queue-out-of-date`, `queue-without-list`, `agent-task-without-link`, `agent-task-in-unapproved-document`); the queue lists each human check whose state is Open: the state line of the entry wins, then its row in the table "Open", and an entry with neither is Open; the states are Open, Passed, Failed, Deferred and Closed (closed by the operator with no run, not Passed); the section that holds an entry does not decide its state; the table "Open" has no row of a Passed, Deferred or Closed entry, and a state line and its row agree (PLN-014; `human-check-row-not-open`, `human-check-state-differs`); the register has its generated list and each plan has evidence (`register-without-list`, `plan-without-evidence`); a known duplicate still has two owners (`known-duplicate-has-one-owner`); one document defines each requirement identifier (`duplicate-identifiers.txt` is the shrink-only list of the known ones) |

## Local gates

`bun run gates` (from the repository root) is the gate entry point. The gates run on the machine that makes the change; the workflow `gates` runs the same list on GitHub (see "The gates on GitHub").
It runs twenty-four gates as separate processes, in this order, and stops at the first failure (exit code of that gate, 1 if killed by a signal):

1. `cargo fmt --check`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo nextest run --workspace` (through `bin/with-postgres.ts`)
4. `cargo test --workspace --doc`
5. `cargo test --workspace --test pinning`
6. `bun deploy/bin/version-gates.ts` (through `bin/with-postgres.ts`): the version gates of U9 (ROL-034, ROL-037, ROL-069, ROL-070, FND-016). They build the newest `hub-` tag from its source and this tree, and run both on one database; the fast tier leaves them to the job `versions` of the workflow
7. `bun quality/bin/go-format.ts` (`gofmt -l` on each Go file; any output fails)
8. `go -C link vet ./...`
9. `go -C link tool staticcheck ./...`
10. `go -C link tool revive -config revive.toml -set_exit_status ./...`
11. `go -C link test -race ./...`
12. `go -C link build -o /dev/null ./...`
13. `bun install --frozen-lockfile`
14. `bun run lint`
15. `bun run check`
16. `bun run test`
17. `bun run --cwd apps/client build`
18. `bun run --cwd apps/client test:browsers --project=webkit`: the browser tests of the client in WebKit, on the build of gate 17 (R-969). WebKit must be installed one time: `bun run --cwd apps/client playwright install webkit`. The fast tier leaves them to the job `browsers` of the workflow
19. `bun deploy/bin/docker-patches-check.ts` (each bun patch file of `patchedDependencies` is copied into the hub image before the first `bun install` of its stage)
20. `bun run quality:limits`
21. `bun run quality:names`
22. `bun run quality:imports`
23. `bun run quality:documents`
24. `bun run quality:baseline -- --base <BASE_REF>`

Gates 7 to 12 are for the Go module `link/`. Go must be on `PATH` (`brew install go`). `staticcheck` and
`revive` are `tool` lines in `link/go.mod` and run with `go tool`, so they are not installed system-wide.
`link/revive.toml` holds the function limits (60 lines, 4 parameters, complexity 15, nesting 4). revive counts
every line of a function, blanks and comments included, so it is a little stricter than "code lines". Complexity
is cognitive complexity, the same measure that Clippy uses for Rust. The names gate reads `type Name` and
`type ( ... )` groups. The limits
and names gates also measure `.go` files.

`BASE_REF` is read from the environment and defaults to `origin/dev` (fetch it with `git fetch origin` before a local run).
The standalone baseline command accepts the same environment variable; `--base` takes precedence.
CI pins the target dev commit for a branch or train. A push to dev compares with its previous tip.
A release qualification can supply an explicit base with `base_ref`. No historical phase branch is required.
A missing executable is a failure, never a skip (CQ-024). The gate list and runner live in `src/gates/gates.ts`.

### Remote gate runs

Follow the SSH guidance in [AGENTS.md](../AGENTS.md). Run the following in a shell
**on the remote host**, after entering the task worktree and checking that no gate
run is active there. Use a fresh directory for each run and retain the printed path.

```sh
job_dir=$(mktemp -d "${TMPDIR:-/tmp}/anima-gates.XXXXXX")
pwd > "$job_dir/worktree"
git rev-parse HEAD > "$job_dir/commit"
nohup sh -c '
  bun run gates:fast
  gate_status=$?
  printf "%s\n" "$gate_status" > "$1/exit-status"
  exit "$gate_status"
' sh "$job_dir" < /dev/null > "$job_dir/output.log" 2>&1 &
printf "%s\n" "$!" > "$job_dir/pid"
printf "%s\n" "$job_dir"
```

After reconnecting, inspect `exit-status` and `output.log` in that directory. If no
exit status exists, inspect the saved PID and its command, start time and working
directory before deciding whether it still belongs to this run; a PID can be reused.
A missing exit status is not a pass. If the process ended without recording one,
record the run as interrupted and preserve its log before starting a new run.
Do not start a second copy while the first is active. For interactive work, use an
available persistent remote terminal such as tmux and reconnect to that session.

Detaching the local SSH client does not detach its remote command. This procedure
mitigates lost work; it does not establish or repair the cause of a disconnect.

### The fast tier: `bun run gates:fast`

`bun quality/bin/gates.ts --fast` runs a part of the list, chosen by the paths that are different from the
merge base with `origin/dev` (`FAST_BASE` names a different ref): committed, staged, not staged and new files.
The rule is `choose` in `src/gates/tier.ts`; `tests/gates/tier.test.ts` tests it.

| Changed paths | Gates |
| --- | --- |
| Nothing | None |
| Only `docs/`, `*.md` files of the root, `.gitattributes`, `LICENSE` | `documents` |
| A crate | `fmt`; `clippy` and `rust-test` with `-p` for each touched crate; `pinning` when the desktop shell is touched; the five quality gates |
| `link/` | The six Go gates; the five quality gates |
| A bun package | `install`; `lint`, `check` and `test` with `--filter` for each touched package; `build` when the client is touched; the five quality gates |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.config/`, `.cargo/` | The whole Rust group |
| `package.json`, `bun.lock`, the lint and TypeScript settings of the root, `design/` | The whole bun group |
| `contracts/` | The whole Rust group and the whole bun group |
| `.github/` | The tests of `@anima/deploy`, which read the workflow files |
| A path that no rule knows | The full list |

On a busy machine (R-268). When the load average of one minute is above the number of processor
cores (`FAST_BUSY_LOAD` sets a different limit), the fast tier of a code change is smaller, and its first
lines and its last line say so: that run is not a gate, the run on GitHub is (R-254).

| What the change names | Not busy | Busy |
| --- | --- | --- |
| A crate | `fmt`, `clippy`, `rust-test` for the crate | The same |
| Each Rust package | The whole Rust group, except `versions` | `fmt` and `clippy`; no `rust-test`, `doctest`, `pinning` |
| A bun package | `lint`, `check`, `test` of the package | `lint`, `check`; the changed test files of the package, or its tests when no test file changed |
| Each bun package | The whole bun group | `install`, `lint`, `check`; no `test`, no `build` |
| `.github/` | The tests of `@anima/deploy` | The test files whose name has "workflow" |
| `link/`, and the five quality gates | Run | Run |

A change of a path that only a Mac tests leaves nothing out (`macOnly` in `src/gates/tier.ts`): the desktop
shell, the Keychain stores and the units of the daemon, `link/statedir`, and the tests of `check-mach-o.sh`
and `trial-bundle.sh`. `bun run gates:fast -- --whole` runs each test of the tier. Measured on 2026-11-20:
the tests of `@anima/deploy` took 124 seconds at a load of 8 to 13 and 864 seconds at a load of 24 to 35.

Measured on 2026-11-19 on the Mac of the operator, at a load of 8 to 12 (the full list takes about 13
minutes on the same Mac when it is quiet: Rust tests 7, bun tests 3.5, Go tests 2):

| Change | Time of `bun run gates:fast` |
| --- | --- |
| One document | Less than 1 s |
| One line in the daemon crate, in a new worktree | 33 s |
| One more line in the same crate | 14 s |
| One line in the bun package `@anima/dns` | 4 s |
| One line in `link/` | 142 s (the Go tests with the race detector are 2 minutes of it) |

What it does not do: it does not test a package that depends on a touched one, and it runs the doctests
only with the whole Rust group. The full list does that. `--group rust,go,bun,browsers,quality` and
`--gate name,name` run a part of the list by name; the jobs of the workflow use them.
`--keep-going` is for a proof run only, such as the Windows job started by hand: each gate runs after a
failure, Clippy goes on past a crate that fails (`--keep-going`), the Rust tests go on past a failing test
(`--no-fail-fast`), and the last line names each gate that failed. The run still fails. It is never the
gate of a merge.

### The gates on GitHub

`.github/workflows/gates.yml` runs the full list on `ubuntu-24.04` machines of GitHub for each pushed branch
with the exclusions in its push trigger (R-254, WIN3). For `dev`, a train and a run started by hand, it also runs
the tests that only a Mac runs (below). No pull request starts it. The job `base` reads the commit of `dev`; then six
jobs run at the same time, each on the branch as merged with that commit (`gates-merge.sh`): `rust-lint`
(`fmt`, `clippy`), `rust-test` (`rust-test`, `doctest`, `pinning`), `versions` (the version gates of U9;
the programs of the previous release come from the cache that the workflow `rust-cache` writes under `main`,
or are built from the source of its tag), `go`, `bun` (the bun gates and the quality gates), and `browsers` (the browser tests of the client in WebKit; it builds the client itself). The job `passed` passes when each passed. A run for `dev`, and a run that a workflow calls
with `ref`, tests the commit as it is. `deploy/test/gates-workflow.test.ts` checks that the jobs
together run each gate one time, that the file holds no secret and no token that can write, that each
action is pinned to a commit, and that no pull request starts it. A different workflow that needs the
gates of a commit calls this one (`workflow_call`, inputs `ref` and `base_ref`).
The separate `windows-trial.yml` workflow qualifies the exact revision on `platform/windows-desktop`
(WIN3). It runs Clippy for `x86_64-pc-windows-gnu` on Linux with mingw-w64, native MSVC gates and
the installer smoke check, then makes the unsigned trial available. For a manual proof run, use
`gh workflow run windows-trial.yml --ref platform/windows-desktop`.

A Linux machine does not run these: the tests of `check-mach-o.sh`, which skip off macOS; the Keychain store
of the daemon and its LaunchAgent; the access-control tests of `link/statedir`; the macOS parts of the desktop
shell, with the trust hook that `pinning` proves. The job `macos` runs them on `macos-15`
(`deploy/bin/macos-tests`, the same file as the job `gates-macos` of the release) for a train, a run that
a person starts (`gh workflow run gates.yml --ref <branch>`), and a push to
`dev` that needs each job (`--dev-push`: a tree that no run proved; after a train, `dev` holds the tree that the
train proved, so the train's run is the one that runs it). A run that a different workflow calls does not run
the Mac job. The release runs its own. A run that proved a tree before this job existed did not run it, so the
first train after this change is the first proof. The push of a different branch does not run it (R-438: the release failed on a test that only a Mac
runs and that no run of `dev` had run). So a change of
that code still needs `bun run gates:fast` on a Mac before the push, or a run started by hand.

Measured on the job `gates-macos` of the release, which runs the same file with no cache: 34 minutes
(run 44779969903, 2026-11-20) and 47 minutes (run 45095045255, 2026-11-23). Of the 47, the compile of the
tests took 42.5 minutes: the dependencies took 8 minutes, and the test binaries of the workspace (most of all
`anima-hub`) took the rest; the tests took 3.5 minutes. A cache of the dependencies from the workflow
`rust-cache` would save at most those 8 minutes, and a cache of the crates of the workspace is lost at each
change of `anima-hub`. The job `macos` reads no cache.

Measured on 2026-11-19, the first run in which each job passed (run 44652644005, commit `152773ff`): 31.5
minutes from the start of `base` to the end of `passed`. `go` 2 minutes, `bun` with the quality gates 6
minutes, `rust-lint` 12 minutes, `rust-test` 31 minutes (the Rust tests on 4 processors are the longest
part). An earlier run with a full build cache had `rust-lint` at 2 minutes. Five runs before it failed:
two for the set-up of the machine (a wrapper script that `sh` of Ubuntu broke; PostgreSQL 17 for the tests
of `deploy`), one for three tests of the daemon that run only on Linux and were stale, and two because
`dev` had moved and the branch did not merge with it.

### The merge into `dev`: the merge train (R-252)

B8l records which trains could omit macOS. A train classifies the final merged tree
against its base, including deletions and both paths of a rename. The first rule
allows only documents and client test files. Other changes require macOS. The
rule changes the jobs only after `ANIMA_TARGETED_DEV_TRAIN` is enabled and the
`staging` tree has full qualification. The integration result cannot substitute
for full qualification in the stable release. See the
[cutover procedure](../docs/procedures/releases.md#staged-release-cutover-b8l).

A branch does not merge alone. `quality/bin/train.ts` is the conductor; the workflow `merge-to-dev` runs one
step of it at each start, and `bun quality/bin/train.ts --plan` prints, in any worktree and with no change,
each train with its state and the branches of the next one.

- **The batch.** Each branch on origin whose tip passed its own run of `gates` (a push, tested as merged with
  the `dev` of that moment) and that is not in `dev`. The Windows platform branch is outside this queue.
  The oldest pass comes first, then the name. The batch holds at most 12 branches that
  merge with `dev`. The conductor tries each branch on `dev` with `git merge-tree` before it takes it: a branch
  with a conflict that a hand must solve takes no place, the next branch takes it, and the branch is left out
  with its line (below) until it moves.
- **The train.** The conductor merges the batch in that order on the `dev` of the moment, each branch with
  the steps of `bin/merge.ts` (the generated files written again, the numbers, the merge commit, the document
  gates on the commit). A branch with a conflict, or whose document gates fail, is left out with one line
  that says why: the conflicting files, or the failed check and its first fault. A note on its tip
  (`refs/notes/train-left-out`) keeps that line. A tip with that note does not go into a batch again, as a
  refused tip (below): it stays out until the branch moves or its own gates pass again after the note, so a
  branch that does not merge cannot take the same places of the batch at each step. `--plan` and each later
  step of the conductor print the line until then. The result is pushed as the branch `train/<commit of dev>-<time>`, and the gates are started for
  it one time, on the commit as it is.
- **The landing.** When those gates pass and `dev` is still the commit that the train stands on, `dev` moves
  to the commit of the train in one push that is not forced. The tree that was tested is the tree of `dev`,
  so no run of the gates follows for `dev`.
- **A move of `dev` while the gates of a train run** (R-260; `"carryDocuments": true` in
  `quality/merge-rule.json`, on since 2026-11-20). The run is never stopped. When it passed and `dev` moved,
  the conductor merges the branches of the train that are not in the new `dev` again on it, with the document
  gates on each merge commit, and lands that if each file that is not a document is the one that the gates
  tested (`src/merge/carry.ts`; a document is one by the rule of the fast tier, `src/gates/tier.ts`).
  A later document push can reuse a successful train run when the tested tree differs from the
  parent only in documents. The gate checks recent train commits by SHA and runs every job when
  it cannot recover the tested tree or confirm the diff. So a
  `dev` that moved in documents, or by a merge by hand of a branch that the train also holds, does not stop
  the landing. If a file is different (`dev` moved in other code), or a branch does not merge again, it says
  which and lands nothing: the train is made again on the new `dev` and its gates run one more time.
- **Each branch has a reason.** `bun quality/bin/train.ts --plan` names each branch that is not in `dev`:
  ready, or why it is not taken (its gates still run, ended with a failure, passed for an older commit, did
  not run, it failed alone in a train, or "left out at <time>: <reason>; push a new commit" when a train left
  that tip out), or the documents in which it has a conflict with `dev`. The
  conductor writes the same lines into the summary of its run, apart from branches that never had a run.
- **A runner disconnect (B8s).** If GitHub reports one required job lost its hosted runner on the
  first attempt and the job has no failed step, the conductor lets the other jobs finish. It then
  asks GitHub to rerun that job and its dependents on the same run and commit. The aggregate gate
  must still pass. GitHub's attempt number limits this to one retry. A failed base, an independent
  job failure, a refused retry, or a failure on the retry follows the split rule.
- **A failure.** The next train holds the first half of the failed one, in the same order. A branch that
  fails alone is refused: a note on its tip (`refs/notes/train`) keeps it out until the branch moves or its
  own gates pass again (`gh run rerun`). A branch that the train left out at its merge is kept out the same
  way, by its note in `refs/notes/train-left-out`. The conductor saves that note before it removes the train; if origin
  does not take the note, the train stays and the next step tries again. A cancelled run is no verdict: the
  train is built again.
- **What no longer happens.** A branch does not run again because `dev` moved. With n branches that passed,
  the old workflow needed about n runs after each merge, n squared in all; the train needs one run for the
  batch, and about log2(n) more when one branch of it fails.

A push of a commit to a branch stops the older run of that branch (`concurrency` in `gates.yml`). The pure
rules are `src/merge/train.ts`, the git work is `src/merge/stack.ts`, the notes on origin are
`src/merge/notes.ts` (the checkout fetches no notes, so each note is added on the notes of origin), the end of one merge is
`src/merge/finish.ts` and `src/merge/commit.ts`: the merge commit comes first and the document gates run on
it, because the mockup check counts the layout files of a branch as changed while its merge is not committed.

The documents that each branch adds to. A conflict in a document leaves a branch out of a train, and its
session must merge `dev` into the branch. Five documents merge by union (`.gitattributes`): the rulings, the
human checks, the decisions table, the list of security findings and the table of owners; the documents gate
finds an entry that a union kept two times (`decision-row-twice`, `finding-twice`, `owner-row-twice`). The
mockups have one record for each mockup (`docs/mockup/records/`, PLN-019), and the table of
`docs/mockup/README.md` is generated from them by `bun run register`, so two interface branches conflict only
when both compared the same mockup. The merge settles that (`src/merge/mockups.ts`, from `finish.ts`): it keeps
the lines "Compared" of both sides, the later one last (`git merge-base --is-ancestor`; with no order, the one of
the branch); when the sides differ in another field too, it keeps the later record whole. Then it writes the table
again, and the documents gate on the merge commit passes a layout file that is as one of the latest comparisons saw
it (`src/documents/screens.ts`): a file that both sides changed is as neither saw it, so it needs a new comparison. A
branch that still changes the table of before the records is settled the same way: each row that it changed
after the merge base becomes its record. Two branches that each add a record touch the same lines of the
generated table: the merge takes neither table, merges the parts of the index that a person writes three ways
(`git merge-file`), and `bun run register` writes the table again; a conflict in a part that a person writes
stops the merge. `conflictsForAHand` leaves the index and the records to the merge, and `--plan` forecasts the
same. The run of the gates of a branch, which merges `dev` into the branch (`.github/workflows/gates-merge.sh`),
settles the same conflicts the same way (`bun quality/bin/register.ts --settle`), and the generated files take
the side of the branch before they are written again; any other conflict still fails the run. One hot document is still a single file: `docs/proposals/hosted-mode.md` (each
task of the hosted work changes the version line, the header and the row of its task); it needs one file for
each task. Not built: the document has an owner.

### A merge by hand while other sessions push to `dev`

Claims land on `dev` every few minutes (`docs/claims/`, PLN-022), so a push of a merge made by hand is often
refused because `dev` moved. Merge one branch at a time and push it before the next, and merge again on the new
`dev` when the push is refused. `bun quality/bin/merge.ts --each <branch>...` does that, in a clean worktree that is
on `dev`: for each branch that origin has and `dev` does not hold, it runs `bin/merge.ts <branch> --push`, which
refuses a branch whose gates did not pass on GitHub. When that fails while `dev` moved, it runs it again on the
new `dev`, three times at most (`src/merge/each.ts`); a failure on a `dev` that did not move is the answer for
that branch. Its last lines name each branch and what happened. It never forces a push and never pushes to
`main`. The merge train stays the normal way into `dev`.

What works from where. GitHub takes `merge-to-dev.yml` from the default branch, `main`; the checkout is
`dev`, so the conductor and `merge-to-dev.sh` are those of `dev`. With the old file on `main` the train works,
and the file of `main` is now the file of `dev`. What wakes the conductor: the end of the gates of a pushed
branch, and the conductor itself. Seen on 2026-11-20 for three trains: when the gates of a train end, GitHub
starts nothing, because the token of the workflow started those gates and GitHub sends no event for the end
of such a run; the train of 09:42 UTC waited until a session called the conductor. On the same day the
clock of the file (each 20 minutes) started the workflow not one time. So `merge-to-dev.sh` does not wait
for an event: while a train is on the way it stays, does a step each minute for 10 minutes, and then starts
`merge-to-dev` again, which GitHub permits for the token of a workflow. The script is that of `dev`, so
this needs nothing on `main`. One fault stays possible: the start waits behind the run that made it, and a
later start whose job is skipped can take its place in those seconds; then the next branch whose gates
pass wakes the conductor. A session runs `bun quality/bin/train.ts` in a clean checkout of `dev` only when a train is stuck. GitHub has a merge queue for this work only for a repository of an organization;
this repository belongs to a personal account.

Seen on GitHub on 2026-11-20, after this was in `dev`: the conductor made three trains (the third with nine
branches and three left out for a conflict in a document), and gave up the first two because pushes of ideas
moved `dev`; no train landed yet when this was written. The tests cover the rules and the
merges of a train in a real repository; the calls to GitHub are not covered.

The limit of GitHub (https://docs.github.com/en/actions/reference/limits, read 2026-11-20): an account
runs at most 20 jobs of standard runners at the same time on the plan Free, 40 on Pro, 60 on Team. One run
of `gates` has six jobs at the same time, so 3 runs almost fill the limit of Free and 6 that of Pro; each run
after them waits. A concurrency group keeps one run and one that waits.

### Settings of GitHub

No session of the coding agents makes these; the orchestrating session or the operator does. `OWNER/REPO`
is this repository.

```sh
# 1. Actions can run, and a workflow can ask for a token that writes (merge-to-dev asks for
#    contents: write in its own file; the default stays read).
gh api -X PUT repos/OWNER/REPO/actions/permissions -F enabled=true -f allowed_actions=all
gh api -X PUT repos/OWNER/REPO/actions/permissions/workflow -f default_workflow_permissions=read -F can_approve_pull_request_reviews=false
# 2. A pull request of a fork needs an approval before a workflow runs (it is so today; make sure).
gh api -X PUT repos/OWNER/REPO/actions/permissions/fork-pr-contributor-approval -f approval_policy=all_external_contributors
# 3. Read the rules of dev and main. If a rule of `dev` refuses a push of GitHub Actions, the
#    workflow merge-to-dev cannot push: permit it for `dev` only. Never for `main`.
gh api repos/OWNER/REPO/rulesets
gh api repos/OWNER/REPO/branches/dev/protection
gh api repos/OWNER/REPO/branches/main/protection
# 4. Optional, when dev has a rule: name the check of the gates as required for `dev`.
#    The name of the check is `passed`.
```

The file `merge-to-dev.yml` must be on `main` before it runs: that is a merge of `dev` into `main`, a step
of the operator (R-198).

### Numbers at a merge

`bin/numbers.ts --check` fails when a placeholder of a number (`R-NEW-` and a name; `src/merge/numbers.ts` has the series) is in the repository;
`--assign` gives each its number. `bin/merge.ts <branch>` merges a branch into `dev` with them
(`AGENTS.md`, "Numbers and generated files at a merge"). `merge-rule.json` holds the two rules
of R-254 and R-252; the two are on.

### Rust tests: gates 3 to 5 (R-112)

Together they run every test `cargo test` runs, no more and no fewer.
Gate 3 runs the libtest tests with [cargo-nextest](https://nexte.st): one process per test, all test binaries at once.
`.config/nextest.toml` sets no retries (a test that passes only on a second try fails the gate) and fail-fast.
nextest does not run doctests, so gate 4 runs them; the workspace has none today, and the gate keeps a new one from going unrun.
`anima-app`'s `pinning` target is not libtest (`harness = false`, R-069) and nextest cannot list it, so
`.config/nextest.toml` leaves it out and gate 5 runs it with cargo (it proves the macOS trust hook; elsewhere it prints `skipped`).
Gates 4 and 5 pass `--workspace` so cargo reuses gate 3's build instead of resolving features for one package.
The root `Cargo.toml` sets `[profile.dev.build-override] debug = 0`: left at cargo's default, a build script's or proc
macro's dependency gets the normal debuginfo only when the same crate is a normal dependency of that command's targets,
so gates 4 and 5 (fewer targets) would rebuild sqlx, async-graphql, tauri and the workspace crates (about 70 s cold).
Gate 3 fails with the install command when `cargo-nextest` is not on `PATH`.

### The thread tests on Linux, from a Mac: `bun run gates:linux-threads`

The runner and the holder of the threads find processes in `/proc` on Linux and with `ps` on a Mac, so a
fault can pass on a Mac and fail on GitHub. Before you push a change that starts, stops or finds processes,
run `bun run gates:linux-threads`. It runs the tests of `anima-daemon` and `agent-threads` in Docker
(`rust:<version of rust-toolchain.toml>-bookworm`, as a user who is not root) and gets the Linux build of
cargo-nextest one time. The source is mounted read only. The tests `units::` write into the source, so this run
leaves them out; GitHub runs them. The Docker volumes `anima-linux-target` and `anima-linux-cargo` keep the build
between runs, one build folder for each worktree (`build-<name of the worktree>`): each worktree is mounted at the
same path, and cargo would take the build of a different worktree for a source file that is older than it. Arguments after `--` go to nextest, for example `bun run gates:linux-threads -- threads::`. It is
not a gate: the run on GitHub is.

### Throwaway PostgreSQL (R-009, R-019)

Gate 3 runs through `bin/with-postgres.ts`, and so do the version gates (gate 6) and the deploy tests in gate 16. It starts a throwaway PostgreSQL 17 on a Unix socket in a temporary folder, sets `DATABASE_URL`, runs the tests and deletes the folder. Set `DATABASE_URL` yourself only for a server that no other worktree uses at the same time (R-019). If PostgreSQL 17 is not installed, the gate fails; database tests never skip.

Files come from `git ls-files --cached --others --exclude-standard`, minus the globs in `generated.txt` (CQ-012).

## baseline.json (CQ-011)

```json
{ "crates/hub/src/big.rs": { "file-lines": 340 }, "crates/hub/src/devices": { "folder-files": 14 } }
```

Key: repo-relative file path (`file-lines`) or folder path (`folder-files`). Value: the measured number.
A file or folder over its limit passes only when its entry is at least the measured number.
Entries only shrink. Never add one by hand.

## clones (FAS-014)

Report command until its false rate is measured below 1 merge in 20: no gate list runs it (`gates`, `gates:fast`, `gates:changed`, the GitHub job); run `bun run quality:clones -- --base <ref>` by hand. A replay over merges of `dev` failed 4 of 8, each on pairs of shape or idiom.

A clone pair is two source files (`.rs`, `.ts`, `.js`, `.svelte`, `.go`; no build output, no migration) that share
at least 20 fingerprints and at least 0.30 of the fingerprints of the smaller file. The method is the one of
`dedup.py` of the skill `unix-modularity-standardiser`: comments removed, import lines of scripts removed (a list of imports names what a file uses, not what it does), names to `N`, literals to `L`, grams of 12
tokens, winnowing with a window of 8. The hash is FNV-1a, so the count is the same in each process. The tokenizer is
not Pygments, so the counts differ from that script (a Rust doc line is a string and an attribute is a comment, as
in Pygments; Pygments splits a string into several literal tokens, here it is one).
A pair belongs to the lane of the path that sorts first (`hub`, `client`, `cli`, `machine`, `workspace`, the lanes of
the run "faster and smaller"). The folders of a lane are owned by `src/bench/count/counter.ts`; its `harness` folder is
the `workspace` lane here. A base that does not exist exits 2 and says to run `git fetch origin`.

The gate reads the tree and the tree at `git merge-base HEAD <ref>`. It looks only at the pairs that hold a file that
the branch changed, because a pair of two unchanged files is the same in both trees. A lane that holds more of these
pairs than at the base fails, and the message names each new pair: `<file> copies <other file> (...): give the
behaviour one owner`. A branch that removes or renames a copy passes, and a branch that does not touch a clone passes
whatever `dev` holds, so the gate fails a branch only for what it adds. It takes about 3 s.
`clones.json` holds the count of each lane for the whole tree. It only shrinks: the gate fails when the file is larger
than at `<ref>`, and `bun run clones -- --update` writes it only when no lane went up and one went down (it writes
the first record when the file is absent). Never write the file by hand.

## hub-modules.json (REPO-004, hub-domains contract)

`groups` names the parent-noun folders that only group modules (`fleet`, REPO-E-001, OD-E5): a module inside a group
counts as a top-level module, so `crates/hub/src/fleet/devices/store.rs` is in the domain `devices`, and
`crate::fleet::devices::store` is that domain's store. A group may not share a name with a module.
`leaves` may be imported by all and import no domain. `wiring` (`main`, `lib`, `schema`) may import anything.
`domains` maps each domain to the domains it may import. Any other top-level module under `crates/hub/src` or inside a group is `unlisted-module`.
Signals: `forbidden-edge`, `leaf-imports-domain`, `unlisted-module`, `foreign-store` (even on an allowed edge),
`import-cycle`, `allow-list-cycle`. Changing the list is a contract change.

## The copy of the ACP registry (THR-351 to THR-353)

`bun run quality:agents` reads the public ACP registry and writes `crates/daemon-core/src/agents/acp-registry.json`. A
person starts it, reads the difference and commits it. No gate and no program runs it, and nothing else reads the
registry. The copy holds only words about each program: no command, argument, package or address of a download. One wrong entry (an
unknown kind, an address that is not `https`, an identifier that is there twice) refuses the whole registry and writes
nothing. An entry of the copy does not permit an install (THR-354), and a place that names programs to a person obeys BOT-044.

## Not handled by `imports`

Inline `mod { }` blocks, bare relative `use store::x;`, macro-generated `use`, paths in strings,
glob imports (`use crate::checks::*;` then a bare `store::x`), names re-bound by shadowing or `let`,
and re-exports (`pub use` counts as a use at the re-exporting file only).
Aliases bound by `use` (`use crate::checks as c; c::store::x`) are followed within the same file.

## The build cache

`.cargo/config.toml` gives each cargo command of each worktree the wrapper `quality/bin/rustc-cache.sh`:
sccache when it is on `PATH`, the compiler alone when it is not. It also sets the size of the cache to
40 GiB; the default of 10 GiB was full. The gates add `CARGO_INCREMENTAL=0` (`src/gates/cache.ts`); a
cargo command of a session keeps incremental builds for the crates of the workspace, and sccache then
caches only the dependencies. `RUSTC_WRAPPER=` (empty) runs a command without the cache.

Measured on 2026-11-19 on the Mac of the operator (18 cores), while other sessions built (the load was
12 to 29, so each time is too high and only the comparison counts). The command was
`cargo check -p anima-hub -p anima-daemon -p anima-cli --all-targets`, 624 Rust compile steps, with a
cache of its own so that other sessions did not change the counts.

| Case | Time | What it shows |
| --- | --- | --- |
| New worktree, no cache | 170 s (114 s at a load of 12) | The start of today for a cargo command of a session |
| New worktree, sccache, a cache that a different worktree filled | 122 s to 140 s; 438 steps from the cache, 186 compiled | The dependencies come from the cache; the crates of the workspace and what depends on their path do not |
| The same with `SCCACHE_BASEDIRS` | The same 438 and 186 | That setting does not help Rust; it is not used |
| The same folder again, cache full for that path | 66 s; 624 steps from the cache | What a second run in one worktree gets after `cargo clean` |
| One `CARGO_TARGET_DIR` for two worktrees, one after the other | 127 s, then 1 s | The fastest start, and the reason below not to use it |
| The same, two worktrees at the same time | Each build waited for the lock | Two sessions do not build at the same time |
| The same, a second worktree with a fault in a source file that is older than the build | `cargo check` passed in 0.3 s; with its own `target/` it fails | cargo compares times, not contents: a session can pass with the build of a different branch |
| One changed line in the hub, incremental builds on | 22 s | The work loop of a session |
| One changed line in the hub, sccache with incremental builds off | 71 s | Why a session keeps incremental builds on |

Thus: sccache for each cargo command, incremental builds on outside the gates, one `target/` for each
worktree, and no shared `CARGO_TARGET_DIR`. When two sessions build at the same time, each compiles in its
own `target/`; they share only the cache, which serves the two with no lock that a build waits for. If
the two compile the same dependency in the same minute, each compiles it one time and the second write
replaces the first with the same content.

## Machine requirements

Linux machines that run `bun run gates` need the webkit2gtk-4.1 development headers (and libsoup-3.0, librsvg2, libdbus-1) because gates 1-5 compile the Tauri shell (`apps/desktop/src-tauri`). macOS needs nothing extra.

Every machine needs PostgreSQL 17 (`initdb` and `pg_ctl`) and cargo-nextest:

```sh
cargo install cargo-nextest --locked
```

`~/.cargo/bin` (or `$CARGO_HOME/bin`) must be on `PATH`: the gates look for `cargo-nextest` there.
