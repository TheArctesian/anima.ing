# Anima — agent and contributor rules

Anima is a self-hosted device manager: a Tauri client (macOS, Linux; later web, iOS and Android),
a Rust hub (axum, async-graphql, PostgreSQL) and a Guacamole gateway (`guacd`).
The design spec is [docs/spec/design-spec.md](docs/spec/design-spec.md). It is the source of truth;
cite requirement IDs (for example `CHK-011`) in commits and pull requests.

## Start of a session

Do these steps in this order in each session, before you change code. The planning documents are
the one source of truth; [docs/work-plan.md](docs/work-plan.md) is the entry point.

1. **Get `dev`, in a worktree of your own.** Run `git fetch origin`. Do not work in the
   operator's main checkout and do not change its branch: make a worktree,
   `git worktree add ../<name> origin/dev`, and read the documents there. `dev` is the branch of
   the daily work (R-198); see "Development and release branches". If `origin/dev` does not exist,
   tell the operator and stop: do not make it, and do not use `main` in its place. A plan that
   is only on a branch of a task is not a plan (PLN-011).
2. **Find the work.** If the operator named the work, find the plan that owns it in
   [docs/plan/ownership.md](docs/plan/ownership.md) and [docs/plan/register.md](docs/plan/register.md).
   If the operator named no work, open [docs/plan/priorities.md](docs/plan/priorities.md) and take the
   first row, from the top, whose column "Waits for" names an agent. A row that waits for the
   operator is not yours: tell the operator what it waits for, then go to the next row.
3. **Find the task.** A row has work for you only if its "Waits for" says "Agent:" with a link. Open
   that plan or work item. Take the named task if its state is "Not started" and no open decision
   blocks it. Do not take a task that is "In progress" with no claim: its session may be alive; find
   its branch or ask the operator. Do not take a task that is "Testing": it waits for the check of the
   operator on Nightly (PLN-007). Do not build from a proposal, or from a plan whose state is Draft,
   Direction decided or Not checked, unless a ruling names the task (PLN-007). If the plan has no
   task row for the work, add the row first (PLN-013). If the operator gave an idea: first look in
   [docs/plan/ownership.md](docs/plan/ownership.md); if a plan owns the subject, say which
   requirement has it or change that plan; if none does, record the idea and stop
   ([docs/ideas/README.md](docs/ideas/README.md)). "Build" means that the operator asked for code.
4. **Read the claims.** Look at [docs/claims/](docs/claims/README.md) on `origin/dev`. If a claim
   holds the task, a different session builds it. Take the next task or ask the operator.
5. **Claim the task.** Make the claim in a small worktree of its own, so that it never carries
   your other changes: `git worktree add --detach ../claim-<task> origin/dev` (for example
   `../claim-e0-5`). If that folder already exists, a session of this computer has or had this
   claim in progress. Do not use the folder. Look at it and ask the operator. In the worktree,
   write `docs/claims/<task>.md` with the task, the plan, the name of this machine in Anima, your
   coding agent, the branch and the day. If the task is new, add its row to the plan in the same
   commit and run `bun run quality:register`. Run `bun run quality:documents`, commit, and run
   `git push origin HEAD:dev`. If the push is refused, run `git fetch origin` and
   `git reset --hard origin/dev` in the same worktree, and read the claims again. The reset
   removes your claim commit. If the task is free, write the claim file again, commit, and push
   again. When the push has succeeded, or you give the task up, run
   `git worktree remove ../claim-<task>`. Then start or update your branch from `origin/dev`
   (`git switch -c <branch> origin/dev`, or `git merge origin/dev` on a branch that exists), so
   that it holds the claim (PLN-022).
6. **Build** on a branch, in its own worktree, from the task and the requirements that it names.
   Build in the order hub API, `anima` command, MCP tool, client (CMD-030). If you change the
   layout of a screen that has a mockup, change the mockup in the same commit (PLN-019). If the
   gates cannot prove the function, add its entry to
   [docs/need-human-testing.md](docs/need-human-testing.md) (PLN-014).
7. **Finish.** Run `bun run gates`. Merge the work into `dev`, never into `main`. In the commit
   that merges the work: set the state of the task with its commit (PLN-008), delete your claim,
   and run `bun run quality:register` if the state of the plan changed (PLN-020).
8. **If you stop before the end,** delete your claim on `dev` with the same steps as step 5 (a
   small worktree `../claim-<task>`, a commit that deletes the file, a push), and write in the task row what is
   built, unless you will continue on the same machine. Push your branch, so that a different
   session can find the work.

A question that only the operator can answer does not stop the session. Write it as a row in the
open decisions of the plan, run `bun run quality:register` so that it is in
[docs/operator-queue.md](docs/operator-queue.md) (PLN-023), tell the operator, and take a different task.

## Development and release branches

- **`dev`** is the integration branch (R-198). Start short-lived work branches from `origin/dev`.
  Keep claims, plans and rulings on `dev`. The merge train tests the final merged batch and moves
  `dev` to the tested result when its required gates pass (R-252).
- **`staging`** is the nightly qualification branch (B8l). The staging workflow pins a `dev`
  commit and runs the full Linux and macOS gates. Only that workflow advances `staging` after
  qualification. It supplies the opt-in desktop nightly, internal TestFlight and Anima OS preview (B8n).
  The desktop nightly has separate updater keys, feeds and storage. A failed qualification leaves the
  last qualified staging tree in place.
- **`main`** serves the signed stable release. A push that changes an application can publish
  production updates (R-182, R-198). Scheduled promotion (Sunday and Wednesday) is enabled since 2026-12-03; it selects a
  fully qualified staging tree. Each promotion uses current `main` as its first parent and the
  pinned candidate as its second parent. The tested tree must match the result, and the first-parent
  count gives the version (R-201). A manual move of `main` requires explicit release approval.

The operator commissions the stages in the [cutover procedure](docs/procedures/releases.md#staged-release-cutover-b8l).
Staging promotion is enabled: the releases from 0.8.30 are promotions of `staging`
([release record](docs/procedures/releases.md#release-record)). Use the merge train for development work.
Staging holds full release qualification. An integration pass on `dev` proves only its selected
checks. The baseline gate still compares with `BASE_REF`, which defaults to `origin/dev`.

## Before you change code

- Read the spec sections for the area you touch. Section 12 (code quality) and
  Section 13 (repository structure) apply to every change.
- Match the neighbouring code. If the local pattern is wrong, change it everywhere in a
  separate change.
- Never read secret files (`.env*`, Docker secrets, key files). Never put credentials,
  tokens or session content in logs (`LOG-007`).
- **Commands on the operator's machines.** You may run `anima ssh DEVICE -- COMMAND` on a device of the operator's
  hub, and you need not ask first (R-936). Send a long script on standard input, for example to `sh -s`. Put no
  secret in a command: the audit log keeps its text. Ask before a command that deletes data.
- Do not change the Hostinger VPS, Headscale or any cloud account without the operator's
  confirmation in chat (`VPS-005`).

## Code quality: CUPID

Every change moves code toward the five CUPID properties. Every review finding names the
property it serves. Limits point at places to look; never change code only to satisfy a number.

- **Composable** — small public surface; pure core, I/O at the edge; no single-use
  interfaces, traits or factories.
- **Unix philosophy** — each unit has one purpose you can state without "and". Do not
  split code that always changes together.
- **Predictable** — names tell the truth; core logic takes time, randomness and config
  as parameters; typed errors (`thiserror` per Rust domain, no `anyhow` in domains);
  logs and metrics only at I/O boundaries; never swallow an error.
- **Idiomatic** — rustfmt + Clippy `pedantic` (deny warnings); typescript-eslint `strict`
  + `stylistic`, eslint-plugin-svelte, Svelte 5 runes; one GraphQL client per domain. Go (`link/` only):
  gofmt, `go vet`, staticcheck and revive; one error type or sentinel for each package, checked with
  `errors.Is` or `errors.As`.
- **Domain-based** — folders and types are operator nouns (`devices/`, `checks/`,
  `sessions/`, `DeviceId`, `Fingerprint`). Banned in names: `Manager`, `Service`,
  `Helper`, `Handler`, `Processor`, `Factory`, `Util`, `data`, `info`, `item`, `misc`,
  `common`, and the folders `utils/ helpers/ common/ components/ services/ models/`.

### Limits (code lines, blanks and comments excluded)

These limits apply to code. They do not apply to the planning documents in `docs/` (PLN-015).

| File | Function | Params | Complexity | Nesting | Files per folder |
|---|---|---|---|---|---|
| 300 | 60 | 4 | 15 | 4 | 12 |

`quality/baseline.json` is shrink-only: an entry may decrease, never increase, and is never
added by hand. Generated files are listed in `quality/generated.txt`. Suppress a lint only
with a reason: `#[expect(clippy::rule, reason = "...")]` or
`// eslint-disable-next-line rule -- reason`.

### Where code goes

- Hub domain folder: `<domain>.rs` (public face), `model.rs`, a pure-logic file named for
  the concept, `store.rs` (the only SQL for that domain's tables), `graphql.rs`, `tests.rs`.
- A domain never imports another domain's `store`. No import cycles.
- `main.rs` and `schema.rs` wire; they hold no business rules.
- Client: routes compose components; logic lives in `.ts` beside the component;
  shared code lives in `$lib/<domain>/`.
- Tauri shell (`apps/desktop/src-tauri`) holds only OS work: windows, key store, web views.
- Command line (`crates/anima-cli`): one folder for each operator noun, with its GraphQL
  documents, its commands and its MCP tools. Only `hub/` talks to the network.
- Link (`link/`, Go): one package for each operator noun. Only `tunnel/` imports the Tailcat library.
  `cmd/anima-link/main.go` wires; it holds no rules.
- Design values come from tokens (`design/tokens/`); motion uses the helpers in
  `$lib/motion/` (spec Sections 5.5 and 5.7).

### Anima client design

For client UI changes and visual reviews, use the [Anima design skill](design/skills/anima-design/SKILL.md).
Read the [design system programme](docs/plans/ui-site-language-plan.md#design-system-programme) for task dependencies and approval evidence.
Check the affected states with the synthetic hub and compare rendered results with the approved references.
Record unavailable checks and unexpected differences. Keep accepted visual references intact until review.

### Fixing a failed limit

Measure, read the whole unit and its callers, find the seam (domain concept, pure vs I/O,
UI section, pipeline stage), move code without rewriting it, name the new unit for the
domain, run the gates, then lower the baseline.

### Review checklist

- **C** Is every export used outside its module? Usable from the signature alone? I/O at the edge?
- **U** One sentence, no "and", for each new or changed unit?
- **P** Names truthful? Core deterministic? Errors typed, logs at boundaries?
- **I** Reads like the language's standard style and its neighbours?
- **D** Names from the domain? Would a newcomer find it?
- Did a baselined file grow, or a suppression appear without a reason?
- Does a new or changed hub function have its `anima` command and its MCP tool (CMD-030)?

## Command line first

The plan is [docs/plans/cli-mcp-plan.md](docs/plans/cli-mcp-plan.md). Build each new function in this order
(CMD-030, operator, 2026-11-12):

1. The hub API (and its contract).
2. The `anima` command (`crates/anima-cli/`).
3. The MCP tool (`anima mcp`, same crate), unless Section 7 of the plan excludes it: a tool must
   not take or return a secret, make a trust decision or open a session. This limits the tools, not you:
   see "Commands on the operator's machines".
4. The graphical client.

A function is not complete until steps 2 and 3 are done or the plan gives the reason that they do
not apply. Do not merge a change that adds a function only to the graphical client. The coverage
test (CMD-031) fails when a root field of `contracts/schema.graphql` has no command.

## Plans and progress

[docs/work-plan.md](docs/work-plan.md) is the entry point to all planning documents. Start there. Its
parts are in `docs/plan/`: the priority order (`priorities.md`), the register of all plans with their
state (`register.md`) and the rules (`rules.md`, PLN-001 to PLN-024, operator, 2026-11-15 to 2026-11-29).

- Plan first (PLN-013). Before you change code, find the plan that owns the work, read it, and build
  from it. If the plan does not include the work, change the plan first. If no plan owns the work,
  write a short proposal with its register row first. If the build must be different from the plan,
  change the plan in the same commit. A correction of a defect that adds no function needs no plan.
- The path is idea, proposal, plan, contract, tasks, check (PLN-018). An idea is a folder in
  [docs/ideas/](docs/ideas/README.md); do not build from it. A proposal is in `docs/proposals/`; an approved one moves to `docs/plans/<name>-plan.md`.
- A session claims its task (PLN-022). One file in [docs/claims/](docs/claims/README.md) for each task that
  a session builds now. Read them before you take a task; delete yours in the merge.
- A mockup agrees with the application (PLN-019). If you change the layout of a screen that
  [docs/mockup/README.md](docs/mockup/README.md) lists, change its mockup in the same commit, and write the
  comparison in the record of the mockup (`docs/mockup/records/<name>.md`), not in the table.
- Do not build from a document that is not in Section 9 of the work plan.
- Do not make a new plan, proposal or task breakdown unless the same commit adds its row to
  Section 9 and names the row of Section 4 that it serves. If no row applies, ask the operator.
- If a plan already owns the concern, change that plan. Do not write a second one.
- Write each plan in STE (design spec Section 0), with a title, a version, a date and a status.
- Change the state of a task in the commit that does the work. "Done" must name a commit, an
  acceptance record or a ruling.
- The state of a plan is in the header of the plan (`kind:`, `state:`, `evidence:`). Change it there, then
  run `bun run quality:register`: it writes the register. Do not change the register table by hand (PLN-020).
- A report, a log or a procedure must not add a requirement.
- Do not use GitHub issues, labels or project boards as a store (PLN-012, R-119). A work item or a defect
  is a document in [docs/work-items/](docs/work-items/README.md). Deferred work is a line in
  [docs/deferred.md](docs/deferred.md). An open decision is a row in its plan.
- One entry, one job, one owner (PLN-016). Each planning document is reachable from the work plan, has
  one job, and points to the owner of a fact; it does not copy the fact. One document defines each
  requirement identifier. `bun run quality:documents` checks this (PLN-017).
- Name a note of the business vault by its title, as plain text, never by a link, a path of the vault or the name of
  its repository (PLN-024). This repository is public and the vault is private (R-434). `bun run quality:documents`
  refuses a path of the vault.

## Numbers and generated files at a merge

- Do not take the next number of a ruling, a human check, a finding, a defect or a work plan decision.
  Write a placeholder: `R-NEW-`, `HT-NEW-`, `SF-NEW-`, `DEF-NEW-` or `OD-W-NEW-`, and directly after it
  a name of your own in lower-case letters and digits (for a ruling about a socket: `R-NEW-` and
  `socket`, with no space). Use the same placeholder in each file that names the thing, also in a
  file name. Do not write a whole placeholder as an example in a document: the merge would number it. The merge into `dev` gives each
  placeholder the next free number (PLN-021). The documents gate refuses a placeholder on `dev` and on `main`.
- Do not write a placeholder in a Svelte or CSS file of a screen that [docs/mockup/README.md](docs/mockup/README.md)
  lists. The merge would number it in the merge commit, after the commit at which the mockup was compared,
  and the mockup check (PLN-019) would fail on the merge. Name the plan row (for example "W3 of
  projects-and-builds-plan.md") or a number that exists. The documents gate refuses such a placeholder on
  each branch (`number-placeholder-in-screen`), so `bun run gates:fast` finds it before the push.
- Do not write a placeholder in a file of `.github/workflows/`. The merge would number it, and the token of
  `merge-to-dev` may not push a version of a workflow file that GitHub does not have: the push of the batch
  fails, and the train stops for each branch. Name the plan row or a number that exists. The documents gate
  refuses such a placeholder on each branch (`number-placeholder-in-workflow`).
- When the train leaves a branch out, it says why in one line, also in `bun quality/bin/train.ts --plan`,
  until the branch moves.
- `docs/plan/register.md`, `docs/operator-queue.md` and the table of `docs/mockup/README.md` are generated. Never
  solve a conflict in them by hand: run `bun run quality:register`, which writes them again from the documents
  (PLN-020) and from the records of the mockups (PLN-019).
- The comparison of a mockup is in its own record, `docs/mockup/records/<name>.md`, one file for each mockup.
  Two branches conflict there only when both compared the same mockup; the merge script then keeps the
  comparison at the later commit and the document gates check it on the merge commit. A branch that changed
  the table of before the records needs only a merge: each row that it changed becomes its record.
- The workflow `merge-to-dev` runs `bun quality/bin/merge.ts <branch> --push`; a session that merges by
  hand runs `bun quality/bin/merge.ts <branch>` in a clean worktree on `dev`. It refuses a branch whose
  gates did not pass on GitHub (`quality/merge-rule.json`). It merges
  the branch, writes the generated files again, assigns the numbers, makes the merge commit and
  runs the document gates on that commit; if they fail, it removes the commit. The mockup check (PLN-019)
  reads commits, so it is wrong on a merge that is not committed: when you merge by hand, commit the merge
  first, then run `bun run quality:documents`. It pushes only with `--push`, and only to `dev`. Claims land on `dev` every few minutes, so merge by hand one branch at a time
  and merge again when the push is refused: `bun quality/bin/merge.ts --each <branch>...` does that ([quality/README.md](quality/README.md),
  "A merge by hand while other sessions push to `dev`"). A conflict in a different file stops it:
  merge `origin/dev` into the branch and solve it there.

## Tests

Follow the `test-audit` rules: test behaviour, not structure. If moving code breaks a test,
fix the test. Rust integration tests live in one crate per binary (`tests/it/main.rs`).

## Human testing

[docs/need-human-testing.md](docs/need-human-testing.md) lists each check that only a person can do. It is the
one list of such checks (PLN-014): a task that waits for a check is not done until its entry says Passed.

- When you build a function that the gates cannot prove, add an entry in the same commit. This
  applies to work that needs a real account (GitHub, Apple), a real device, a real network, a
  window of the operating system, or a time longer than a test can run.
- An entry gives: what was built and where, what the tests did not cover, the steps, and the
  expected result of each step. Write steps that the operator can do with no help.
- Do not write "done" or "verified" for such a function in a plan, a report or a message. Say
  that it is built and give the entry (`HT-nnn`). PLN-009 applies.
- Only the operator sets an entry to Passed or Failed. If the operator tells you the result,
  write it in the entry with the date.
- When you correct a Failed entry, set it to Open again. Do not delete an entry.
- A task whose work is in `staging` (Nightly) and that waits only for its check is Testing, not In
  progress (PLN-007). When you see such a task, set it to Testing with the commit of `staging`.

## Gates

For long-running builds and tests over SSH, detach the job on the remote host, close its stdin,
redirect stdout and stderr, and retain its job identity, log and final exit status. Reconnect and
inspect that job before retrying, so an interrupted connection does not start duplicate work.
Use a persistent terminal for interactive work when available. Backgrounding local SSH or adding
`&` alone is insufficient. See [Remote gate runs](quality/README.md#remote-gate-runs).
This keeps work alive through a disconnect; it does not fix the cause of the disconnect.

Run `bun run gates:fast` while you work and before you push. The GitHub `gates` workflow tests
work branches as merged with the current `dev` (R-254). After a branch passes, `merge-to-dev`
can take it into a batch. `bun quality/bin/train.ts --plan` lists ready branches and the reasons
others wait. Leave the `train/` refs to the conductor. It keeps branch proof when `dev` moves
and verifies the actual batch against the base it will land on. Use a new push to resolve a
conflict or correct a failure.

The train records a proposed macOS skip for each batch. Until the operator enables targeted
checks after full staging qualification, the native train runs the full suite. The first
allowlist covers documents and client tests. A batch with other paths retains the native Mac
job. For work compiled or tested only on macOS, run `bun run gates:fast` on a Mac before pushing
or run the native gates by hand with `gh workflow run gates.yml --ref <branch>` (R-438).

A commit that changes only `docs/claims/` or `docs/ideas/`, or a claim with its new task row,
needs only `bun run quality:documents` and may go straight to `dev` (`git push origin HEAD:dev`).
The train can carry a move in documents when the other files match the tested tree (R-260).
Put all other changes on a work branch. `bun run gates` runs the full local list. Run one full
gate at a time on one computer.

`rust-toolchain.toml` pins the Rust version for every machine; rustup installs it on the first cargo run. `deploy/hub/Dockerfile` must name the same version (a test compares them). Change both in one commit.

```sh
bun run gates
BASE_REF=my-branch bun run gates   # baseline gate compares against this ref (default: origin/dev)
bun run gates:fast                 # while you work: only what your changed paths need
```

`bun run gates:fast` compares your tree with `origin/dev` (`FAST_BASE` names a different ref). Documents
only: the documents gate. Code: format, Clippy and the tests of the crates and the bun packages that you
touched, the six Go gates when `link/` changed, the quick deploy tests that read the Rust workspace when a crate
changed (`deploy-maps`: the release maps and the toolchain pins), then the five quality gates. A path that no rule knows
runs the full list. It does not test the packages that depend on yours and it runs no doctest: the run
on GitHub does. Its first line says what it chose and why. On a busy machine (a load above the number of
processor cores; `FAST_BUSY_LOAD` sets a different limit) it leaves out the tests of whole packages and
runs only the tests that your change names, and says so in its first and its last line: that run is not a
gate, the run on GitHub is (R-268). It leaves nothing out for a change that only a Mac tests.
`bun run gates:fast -- --whole` runs each test of the tier.

`bun run gates:changed` runs only the checks of the paths that your branch changed against `origin/dev`
(`FAST_BASE` names a different ref). Use it when the operator or a ruling says to leave the full gates to
GitHub, or when many sessions share one computer. It runs the documents gate first, always. Then, for each
crate and bun package that holds a changed file: format, lint, the check of types and its tests (and the
build of the client when the client changed). The crates and packages that use a changed one get their lint
and the check of types, not their tests. The quality gates run last. It never runs the full list: a change of
a file that each package reads (`Cargo.lock`, `package.json`, `contracts/`) gets the lints of each package and
the tests of only the packages whose own files changed, and a path that no rule knows gets only the quality
gates. Its first lines say what it chose and what it left to GitHub. Its run is not the gate: push the branch,
and the run of the workflow `gates` on GitHub is.

The workflow `.github/workflows/gates.yml` runs the full list on Linux machines of GitHub, in six
jobs at the same time. The job `passed` passes when each required job passes. For `dev`, a train and
a run that a person starts, it also runs the tests that only a Mac runs when required (job
`macos`, on `macos-15`). Full staging qualification always requires that job.
It holds no secret. The Windows workflow runs on `platform/windows-desktop` and can also be run by
hand. The conductor excludes that branch from `dev` admission. See [Windows builds and releases](docs/procedures/releases.md#windows-builds-and-releases-win2-win3).
A push of a branch is tested as merged with the `dev` of that moment; if the two do not merge,
the run fails: merge `origin/dev` into your branch and solve the conflict there. If `dev` moves after
your run, nothing runs again for your branch: the train tests it with the `dev` that it lands on.
The push of a branch runs only the jobs that its changes against `dev` need (`bun quality/bin/gates.ts --jobs`,
`quality/src/gates/jobs.ts`): only the quality gates for a branch of documents, no Rust job when no changed
path is read by a Rust build or test, no Go job without `link/`, no browser tests when neither the client nor its
tests read a changed path. When each changed Rust path is a test of a crate
(its `tests/` folder, or a module `tests` or `<x>_tests` that its parent declares under a test `cfg`;
`quality/src/gates/test-only.ts`), the Rust jobs lint and test only those crates. A train runs the
full Linux jobs. Full staging qualification runs the Linux jobs and native macOS.
A push to `dev` (`bun quality/bin/gates.ts --dev-push`) runs only the quality gates when a run on `dev` or on a
train already passed for its tree, or when it changed only documents on such a tree; each other push to `dev`
runs each job, so `dev` never holds a tree that no run proved. A push to `dev` does not stop the run of `dev` before it: it waits, and then
runs only the quality gates when only documents changed on the tree that run proved. The jobs read the compiled Rust dependencies from the caches that the workflow `rust-cache` writes
under `main`, the one branch whose caches each branch can read; they write no cache.

The gates run in this order and stop at the first failure: `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo nextest run --workspace` (with a throwaway PostgreSQL 17, R-009),
`cargo test --workspace --doc`, `cargo test --workspace --test pinning`, the version gates of U9
(`bun deploy/bin/version-gates.ts`, with a throwaway PostgreSQL 17; `gates:fast` leaves them to GitHub), the six Go gates of `link/`
(`gofmt`, `go vet`, `staticcheck`, `revive`, `go test -race`, `go build`), `bun install --frozen-lockfile`,
`bun run lint`, `bun run check`, `bun run test`, `bun run --cwd apps/client build`,
the browser tests of the client in WebKit (`bun run --cwd apps/client test:browsers --project=webkit`; `gates:fast`
leaves them to GitHub, so run them yourself when you change a screen),
`bun run quality:limits`, `bun run quality:names`, `bun run quality:imports`, `bun run quality:documents`,
`bun run quality:baseline -- --base $BASE_REF`. See [quality/README.md](quality/README.md).
Each cargo command of each worktree shares compiled Rust through sccache (`brew install sccache`, or
`cargo install sccache --locked`): `.cargo/config.toml` names the wrapper `quality/bin/rustc-cache.sh`, which
uses sccache when it is on `PATH` and the compiler alone when it is not. A new worktree takes its
dependencies from the cache; the crates of the workspace are compiled in each worktree. The gates set
`CARGO_INCREMENTAL=0` and print `rust cache: sccache` first; without sccache they print `rust cache: off`.
Each worktree keeps its own `target/`. Never share one `CARGO_TARGET_DIR` between worktrees: cargo locks
it, so two builds at the same time wait on each other, and it takes the build of a different worktree for a
source file that is older than that build, so a worktree with a fault can pass (measured:
[quality/README.md](quality/README.md), "The build cache"). Two sessions that build at the same time with
sccache do not wait on each other: each compiles in its own `target/` and both read and write the cache.
Set `RUSTC_WRAPPER=` (empty) to run without the cache. `sccache --show-stats` shows the hit rate.
Cargo never removes an old build, so a `target/` grows to tens of GB. After your branch lands in `dev`, run
`bun run worktrees:sweep`: for each linked worktree whose branch tip is in `origin/dev`, with no process in its
folder and no uncommitted change, it removes only `target/` and says how much it freed. It never removes a
worktree, a branch or the `target/` of a branch that is not in `dev`. `bun run worktrees:sweep -- --plan` only lists.
cargo-nextest must be on `PATH` (`cargo install cargo-nextest --locked`; put `~/.cargo/bin` on `PATH`).
Go must be on `PATH` (`brew install go`); `link/go.mod` sets the lowest Go version and pins the two lint tools, so
nothing else is installed for the Go gates.
Leave `DATABASE_URL` unset so each run gets its own PostgreSQL server: sqlx names test databases
by test path, so two worktrees that share one server destroy each other's databases (R-019).
