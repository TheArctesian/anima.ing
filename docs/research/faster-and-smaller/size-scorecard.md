# Size scorecard: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The requirements are FAS-010 to FAS-012 of the [proposal](../../proposals/faster-and-smaller.md).

Version: 1.0. Date: 2026-12-14. State: the first output of the counter. The columns "after" are empty.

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

## 4. After

| Lane | Product after | Change | Test after | Change |
| --- | ---: | ---: | ---: | ---: |
| hub | | | | |
| client | | | | |
| cli | | | | |
| machine | | | | |
| workspace | | | | |
| Total | | | | |

Rules for this table (the charter and FAS-010 to FAS-012):

- A line that moves to another file, to a file that the counter does not see, or out of the repository is no removal.
- A line that a generator writes is a removal only when the generator and its source are smaller than what they replace, the output is not kept in the repository or is counted, and nobody edits it by hand.
- A fix that adds lines is paid for by a removal in the same lane. The harness is counted apart.
- Each function stays and each behaviour stays under test. The number of tests falls because cases move into a table, not because cases go.
