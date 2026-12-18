# Size scorecard: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The requirements are FAS-010 to FAS-012 of the [proposal](../../proposals/faster-and-smaller.md).

Version: 1.2. Date: 2026-12-16 (state at 07:11 PST). State: the first output of the counter (section 2), the counter on `origin/dev` at the end of the run (section 4), and what the landed merges of the run changed (section 5). Half was not reached.

## 1. The counter

One command counts the code lines of a commit. It reads the tracked text files from git, so it needs no checkout:

```sh
bun quality/src/bench/main.ts count --ref <ref> [--out <prefix>] [--json] [--files]
```

(The command lands with the harness of task W1. The harness is counted apart and is not in the totals.)

- It uses `countCodeLines` of `quality/src/lexing.ts`. Where the lexer does not know a language, it counts the lines that are not blank.
- It leaves out `docs/`, the lock files (`Cargo.lock`, `bun.lock`, `go.sum`) and the files that `quality/generated.txt` listed at the start of the run (the list is frozen in `quality/src/bench/generated-at-start.txt`).
- Product code and test code are the code extensions (`rs`, `ts`, `js`, `svelte`, `go`, `css`, `py`, `nix`, `sh`, `swift`, `kt`, `sql`, `graphql`, `html` and others). A line is test code when it is in a test path (`tests/`, `fixtures/`, `*_tests.rs`, `*.test.ts`, `_test.go`) or in an inline `#[cfg(test)]` item of a Rust file. "Rest" is every other text file (`json`, `toml`, `yaml`, `md`).
- A lane is the set of paths of the lane in the rules of the run: hub (`crates/hub`, `crates/anima-database`, `crates/anima-gateway`, `crates/guac-protocol`), client (`apps/client`, `apps/desktop`, `design/`), cli (`crates/anima-cli`), machine (`crates/daemon`, `crates/daemon-core`, `crates/anima-os-*`, `link/`), and workspace (every other path).

The reports of the lanes hold other counts (for example hub 185,675 product lines). Those come from ad hoc scripts with other filters. The counter is the only reference.

## 2. First output

Commit `3796d714904b2d7e66b65893105951c953c02fa5` (`origin/dev` at the start of the run, 2026-12-14). The output is in `~/anima-perf-run/runs/counter-baseline.{txt,json}` and the list of files is in `counter-baseline.files.txt`. The count covers 10,245 files.

| Lane | Product lines | Half of product | Test lines | Half of test | Rest lines | Files |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hub | 166,012 | 83,006 | 173,325 | 86,662.5 | 2,433 | 2,638 |
| client | 177,670 | 88,835 | 90,152 | 45,076 | 7,457 | 3,307 |
| cli | 73,518 | 36,759 | 40,113 | 20,056.5 | 702 | 1,288 |
| machine | 108,770 | 54,385 | 64,353 | 32,176.5 | 1,281 | 1,417 |
| workspace | 79,319 | 39,659.5 | 56,975 | 28,487.5 | 32,002 | 1,595 |
| Total (no harness) | 605,289 | 302,644.5 | 424,918 | 212,459 | 43,875 | 10,245 |

Product and test together are 1,030,207 code lines. The "rest" lines are a record and are not a target (FAS-011 names product code and test code).

## 3. The distance to half

The target of FAS-010 and FAS-011 is fewer than half of each total: product code below 302,645 lines and test code below 212,459 lines. At the first output:

| | Lines to remove, at least | Share of the first output |
| --- | ---: | ---: |
| Product code | 302,645 | 50.0 % |
| Test code | 212,460 | 50.0 % |
| Both | 515,105 | 50.0 % |

The distance is the whole of the target, because nothing has been removed yet. The lanes have not yet shown a path to half in the window of the run (the leads say so in `~/anima-perf-run/reports/bets-*.md`; for example the cli lead counts about 26,000 to 33,000 lines for its three bets, estimate, from 113,631 product and test lines). The final report states the true distance.

## 4. After: the counter on `origin/dev` at the end of the run

Command: `bun quality/src/bench/main.ts count --ref origin/dev`, run on 2026-12-16 at 07:11 PST. `origin/dev` is `998e84627`, 484 commits after the baseline `3796d7149`. Other sessions wrote those commits; this run landed 17 merges in them.

| Lane | Product after | Change from baseline | Test after | Change from baseline |
| --- | ---: | ---: | ---: | ---: |
| hub | 169,739 | +3,727 | 177,628 | +4,303 |
| client | 185,065 | +7,395 | 91,116 | +964 |
| cli | 74,897 | +1,379 | 41,182 | +1,069 |
| machine | 112,971 | +4,201 | 66,198 | +1,845 |
| workspace | 80,128 | +809 | 57,265 | +290 |
| Total (no harness) | 622,800 | +17,511 | 433,389 | +8,471 |

Rest lines: 44,434 (baseline 43,875, +559). The harness (4,346 product and 478 test lines) is counted apart. The code of `dev` grew by 26,000 lines while the run removed about 2,200 (section 5). The first output and this one come from the same counter; the files filter is the frozen list of the start of the run.

Rules for this table (the charter and FAS-010 to FAS-012):

- A line that moves to another file, to a file that the counter does not see, or out of the repository is no removal.
- A line that a generator writes is a removal only when the generator and its source are smaller than what they replace, the output is not kept in the repository or is counted, and nobody edits it by hand.
- A fix that adds lines is paid for by a removal in the same lane. The harness is counted apart.
- Each function stays and each behaviour stays under test. The number of tests falls because cases move into a table, not because cases go.

## 5. What the run removed, and the distance to half (Wed 2026-12-16, 07:11 PST)

Counter baseline: product 605,289, test 424,918, rest 43,875 code lines at `3796d7149`. Half is 515,105 lines in all (302,645 product and 212,460 test). Counter now, on `dev`: product 622,800, test 433,389, rest 44,434 (section 4).

Method for "removed by this run": for each merge of a branch `perf/...` in the first-parent history of `dev`, the counter ran on the first parent and on the merge commit, and the totals were subtracted. A merge that brought other sessions' changes into the branch can move a number a little (for example `client-tests-tables-1` shows +50 product lines, which the branch did not write). The seventeen merges are the run's; `perf/rsa-test-key` is not the run's and is left out. The harness is counted apart and does not appear in these totals.

| Landed merge | Product lines | Test lines | Kind |
| --- | ---: | ---: | --- |
| `workspace-remove-theme-crate` | -70 | -78 | removal |
| `client-tests-tables-1` | +50 | -715 | test tables (the product figure is from the merge of `dev` into the branch) |
| `deploy-tests-tables-1` | 0 | -211 | test tables |
| `client-remove-threads-screen` | -1,413 | -372 | removal |
| `link-tests-tables-1` | 0 | -15 | test tables (1 family kept, 3 reverted) |
| `client-remove-unused-files` | -90 | 0 | removal |
| `client-copy-no-stringify` | +10 | +15 | speed |
| `machine-threads-unix-only` | -173 | 0 | removal |
| `machine-managed-transcripts-wake` | +23 | +61 | defect fix |
| `hub-version-one-owner` | -42 | -19 | one owner |
| `hub-devices-page-primed` | +346 | +154 | speed |
| `machine-reading-one-job` | +83 | +230 | speed |
| `documents-*` (4), `workspace-harness` | 0 | 0 | documents; the harness is counted apart |
| **Net of the run** | **-1,276** | **-950** | **-2,226 code lines, 0.22 % of the 1,030,207 at the baseline** |

Lines removed (the negative figures above): 1,788 product and 1,410 test, 3,198 in all. Lines the run added in the same merges (speed branches and fixes): 512 product and 460 test, 972 in all. Other sessions added about 18,800 product and 9,400 test lines in the same time (counter now, minus baseline, minus the net of the run).

Pushed and not landed, with a line effect (`git diff --shortstat` against the merge base; all text lines, tests included): `perf/cli-tests-tables-1` 1,786 inserted and 3,456 deleted (the report counts the cli test code 33,586 to 31,839, -1,747, -5.2 %: 3 families kept, 3 reverted, 2 not decided); `perf/client-standing-devices-list` +691 and -143; `perf/hub-device-recent-beats` +321 and -8; `perf/hub-uptime-hour-edges` +246 and -4; `perf/machine-peer-lines` +265 and -38; `perf/machine-runner-watch` +547 and -24; `perf/machine-kept-hub-connection` +452 and -14; `perf/workspace-clone-gate` +620 and -1. Local only: `perf/client-device-open` +236 and -15 on top of the standing list.

## 6. Conclusion

Half was not reached. On the baseline, 515,105 lines were to go; the run removed a net 2,226 (product 1,276, test 950), so 512,879 lines of the baseline target stay. On `dev` as it is now (it grew), the target is product below 302,645 and test below 212,459: 320,155 product lines and 220,930 test lines, 541,085 in all, still to remove. The campaigns that are pushed and not landed would change that by about 1,700 lines (the cli tests). The reasons are in the notes of the run:

- The tools find no dead code: the sweeps of five lanes and two traces found little beyond the removals in the table.
- The one-owner redesigns that could remove thousands of lines were killed by measurement. In the cli, only 15 % of the tool inputs equal a command input (0.3 to 0.9 k lines, not 9 to 13 k), and a read tool is already its document: 71 of 109 read tools read through the operation of the command, and the spike saved 1.5 % (bar 15 %).
- Test campaigns keep about one family in three, and most families give 4 to 12 %. The client campaign gave about 85 lines net for each family-hour; the link campaign kept 1 family in 4; the cli campaign kept 3 of 8 (5.2 % of the cli test code).
- The large removals are operator decisions: the tracked copy of the schema (6,785 lines, FAS-D5), the folder `spikes/od7` (1,580 lines, FAS-D3), the console of Anima OS (FAS-D12) and hub domains as crates (FAS-D7, which moves code and removes none).
- The merges that add code (speed branches and defect fixes) add 512 product and 460 test lines; the orchestrator accepted a fix that adds lines where it corrects a defect.
- The window of the run was about 36 hours with two build slots on a busy laptop, and a pause of about 12 hours for the usage limit.
