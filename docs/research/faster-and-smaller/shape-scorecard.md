# Shape scorecard: faster and smaller

Part of the [research folder](README.md). This document is a record. It adds no requirement (PLN-010). The requirements are FAS-013 to FAS-015 of the [proposal](../../proposals/faster-and-smaller.md).

Version: 1.0. Date: 2026-12-14. State: the baseline. The column "after" is empty.

## 1. The baseline at `3796d7149`

Measured on an extracted copy of the commit (`~/anima-perf-run/lanes/workspace/r5-shape.md`). No cargo build ran.

| Check | Result at the baseline | After |
| --- | --- | --- |
| `bun run quality:limits` | ok (exit 0). The gate prints no counts, so the number of files near the limit of 300 lines is not known. | |
| `bun run quality:names` | ok (exit 0) | |
| `bun run quality:imports` | ok (exit 0) | |
| `quality/baseline.json` | `{}` (no entry). It stays empty. | |
| Clone pairs at overlap 0.30 or more (`dedup.py`, `PYTHONHASHSEED=0`, 9,090 code files) | 33,097 | |
| Of these, with 20 shared fingerprints or more | 6,715 (1,466 at overlap 0.5 or more) | |
| Of these, with 50 shared fingerprints or more | 2,005 | |

The clone report divides the overlap by the smaller file, so a pair with few shared fingerprints can be noise. The count at 20 fingerprints or more is the one to compare. The end measurement must use `PYTHONHASHSEED=0` and the same file filter (9,090 files; `docs/` and the files of `quality/generated.txt` left out). The whole report is `~/anima-perf-run/runs/clones-baseline.{txt,json}`; one run took 7 minutes and 16 seconds.

Clone pairs with 20 shared fingerprints or more, by lane of the first file: cli 3,516; client 1,628; hub 1,202; machine 222; workspace 147. Of the 6,715 pairs, 6,653 are inside one lane. The cli holds the largest share, so the bet "one declaration for a command and its tool" is the largest prize for shape and for size.

## 2. The paths of the lanes

For each lane, three features were traced from the entry point, with the owner, the interface and each point of I/O, process or thread. A "guess" is a step where the reader had to open the inside of another unit. The numbers come from reading the code, not from a run. The files hold the steps.

| Lane | Path | Steps | Guesses | Source |
| --- | --- | ---: | ---: | --- |
| hub | Devices list: from the client query to the response | 10 | 3 | `~/anima-perf-run/lanes/hub/paths-before.md`, path 1 |
| hub | Hub start to the first signed-in read | 7 | 2 | path 2 |
| hub | Session open to first frame (RDP and VNC through the gateway) | 7 | 2 | path 3 |
| client | F1 launch of the desktop application to the Devices rows | 15 | 3 | `~/anima-perf-run/lanes/client/paths-before.md`, F1 |
| client | F2 tap on a row to the device detail | 6 | 1 | F2 |
| client | F3 back from the detail to Devices | 4 | 0 | F3 |
| cli | F1 `anima device list` with the token in the key store | 10 | 2 | `~/anima-perf-run/lanes/cli/paths-before.md`, F1 |
| cli | F2 an MCP tool call, `anima_devices_search` | 8 | 1 | F2 |
| cli | F3 start of `anima mcp` | 8 | 1 | F3 |
| machine | P1 sampling and push at rest | 6 | 1 | `~/anima-perf-run/lanes/machine/paths-before.md`, P1 |
| machine | P2 thread summaries to the hub at rest | 8 | 2 | P2 |
| machine | P3 a managed workspace command | 6 | 2 | P3 |
| machine (os) | P1 unlock the console and see the overview | 10 | 2 | `~/anima-perf-run/lanes/os/paths-before.md`, P1 |
| machine (os) | P2 lock-screen telemetry at rest | 6 | 1 | P2 |
| machine (os) | P3 release build of the ISO | 14 | 2 | P3 |
| workspace | F1 a release makes the Linux desktop bundle | 7 | 3 | `~/anima-perf-run/lanes/workspace/paths-before.md`, F1 |
| workspace | F2 a boundary check, `bun run quality:imports` | 6 | 2 | F2 |
| workspace | F3 a private file is written (code written twice in two lanes) | 3 | 2 | F3 |

The area `os` is a part of the machine lane. The files for `link/`, `deploy/` and the hub reads other than the Devices page are not in this table: their reports were not finished when this document was written.

## 3. Steps that need a guess: the candidates

Each guess is a candidate for a change of ownership. The list holds those that the lane reports name as a reason for a bet (the steps are in the files above).

| Lane | Guess (what a reader cannot see from names and folders) | Where |
| --- | --- | --- |
| hub | The page SQL and the extra SQL of `with_reporters` are not visible from the resolver. | hub path 1, steps 7 and 8 |
| hub | Ten statements run before "hub started", and 89 more in the next 230 ms from background jobs. | hub path 2 |
| client | Which requests run at launch is known only by reading six modules. | client F1, step 10 |
| client | The token path crosses five units to reach the key store. | client F1, step 8 |
| client | The copy of recent data is never kept for this fleet. That is visible only inside `recent.ts`. | client F1, step 13 |
| cli | Which of four groups owns the noun `device` is found only by a search. | cli F1, step 4 |
| cli | The filter of a tool and the flags of its command are two declarations of one input. | cli F2, step 5 |
| cli | No table lists the 240 tools. They come from nested enums. | cli F3, step 6 |
| machine | The task that publishes the thread summaries is started by the module for sessions. | machine P2, step 1 |
| machine | Three copies of the token load (`workspaces.rs`, `managed_code.rs`, `handoffs.rs`). | machine P3, step 3 |
| machine (os) | Two sides check the list of read operations (the Python host and the Rust session). | os P1, step 4 |
| machine (os) | The same list of sets is in three places (`feed.py`, `profiles.nix`, `profiles.rs`). | os P3, step 4 |
| workspace | Six places name the carried programs (`rust_programs.rs`, `placement.rs`, `carried.rs`, `trial-bundle.sh`, `tauri.windows-carried.json`, `release.yml`). | workspace F1, step 7 |
| workspace | A private file has two writers, two error types and two test sets (cli and daemon). | workspace F3 |

## 4. After

After a change, the lane walks the same path again. The table of section 2 gets the columns "steps after" and "guesses after" then. A gain that gives a rule gets a check that fails when the rule is broken (FAS-014); its place and its two proofs (one case that passes, one that fails) are written in [bets.md](bets.md).
