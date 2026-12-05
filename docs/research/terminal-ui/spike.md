# TU1: spike for `anima tui`

| Item | Value |
| --- | --- |
| Task | TU1 of [cli-mcp-plan.md](../../plans/cli-mcp-plan.md), Section 11.8 |
| Version | 1.0 |
| Date | 2026-12-03 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Record. It adds no requirement. No code of the spike is merged. |
| Code | `origin/dev` at `eea3ae897` |
| Machine | Stephens-MacBook-Pro.local, macOS 27.3, arm64, 18 cores; Rust 1.100.0 |

## Decision line

**Ask.** The operator has not named a limit for the growth of the file (OD-TUI7). The growth is
905,224 bytes (3.1%) of the stripped file. Nothing else that was measured stops the work.

Note of 2026-12-04: R-NEW-tuisize named the limit (OD-TUI7): at most 2,000,000 bytes of growth of the stripped
file. The growth above is under it. TU10 measures it again.

## The change that was measured

`ratatui = "0.30"` (resolved to 0.30.2) in the workspace and in `anima-cli`, the feature
`event-stream` of `crossterm` (a feature, not a new crate in the manifest), and a small loop in
`main.rs` that draws a block, a paragraph and a table. The file size is thus a lower bound: the
real screens add code.

## Size and build time

`cargo build --release -p anima-cli -j 8`, each from an empty target folder, with no compiler
cache and no incremental build.

| Number | Before | After | Difference |
| --- | --- | --- | --- |
| File `anima`, as built | 38,335,744 bytes | 39,375,680 bytes | +1,039,936 (2.7%) |
| File `anima`, stripped | 29,625,904 bytes | 30,531,128 bytes | +905,224 (3.1%) |
| Build time, wall | 264.7 s | 299.8 s | +35.1 s |
| Build time, processor (user + system) | 916.0 s | 898.5 s | -17.5 s |
| `cargo tree -p anima-cli --edges normal \| wc -l` | 484 | 581 | +97 |
| Different packages in that tree | 191 | 230 | +39 |

The build times are not a measure of the cost: other work ran on the machine, with a load
average from 27 to 57. The processor time went down, so the difference of the wall time is not
more than the noise.

The 39 packages: `allocator-api2`, `castaway`, `compact_str`, `convert_case`,
`critical-section`, `darling`, `darling_core`, `darling_macro`, `deranged`, `derive_more`,
`derive_more-impl`, `either`, `foldhash`, `ident_case`, `indoc`, `instability`, `itertools`,
`kasuari`, `line-clipping`, `lru`, `num-conv`, `num_threads`, `powerfmt`, `ratatui`,
`ratatui-core`, `ratatui-crossterm`, `ratatui-macros`, `ratatui-widgets`, `rustversion`,
`signal-hook`, `signal-hook-mio`, `static_assertions`, `strum`, `strum_macros`, `time`,
`time-core`, `unicode-segmentation`, `unicode-truncate`, `unicode-width`. `Cargo.lock` also gets
the optional back ends `termwiz` and `termina`; they are not compiled. `deny` and licence checks
were not run.

## Features of `crossterm` after unification

- Before: `windows`.
- After: `windows`, `default`, `bracketed-paste`, `events`, `derive-more`, `event-stream`,
  `underline-color`, `crossterm_0_29`.

`signal-hook` 0.3.18 and `signal-hook-mio` 0.2.5 come in through `crossterm`.

## Event stream on a `current_thread` runtime

The loop selected over `EventStream`, three `tokio` signals and a one-second tick, on the runtime
of `main`. It ran on a pseudo-terminal that a script drove.

| Test | Result |
| --- | --- |
| Keys `j`, `k`, up, `q` | Each key arrived. `q` ended the loop with exit 0. |
| Two window size changes | Each gave a `crossterm` resize event and a `tokio` `SIGWINCH`. |
| `SIGTERM`, `SIGHUP` | The `tokio` signal arrived, and the loop left the alternate screen. |
| `Ctrl-C` in raw mode | It arrived as a key, not as a signal. |

Not tested: the hand-off (TUI-040), where `EventStream` is dropped and the key reader of
`anima ssh` starts in the same process; Linux as the client; a real terminal program; `tmux`.

## `anima ssh` signals after the change

**They still work**, in a build that holds the change:

- The test binary `it` of `anima-cli`: 564 passed, 1 skipped. It has no test that changes the
  size of an `anima ssh` terminal or sends it a signal.
- Thus a script did that, through a hub on loopback to OpenSSH 10.0p2 in a Debian container. The
  remote size was `30 100`, then `43 132` after the change. After `SIGTERM`, `SIGHUP` and `SIGINT`
  from a different process, `anima` ended with exit 0 and the terminal had `icanon` and `echo`
  again.

## The limit of sockets

The hub has **no limit for each token**. It has limits for each connection and each peer
(`crates/hub/src/fleet/access/listen/serve.rs`): 64 open connections for each client address,
upgraded ones included, and 1024 in all. One socket runs at most 32 operations
(`access/connection.rs`).

Measured on a loopback hub with one login token:

| Sockets asked | Signed in | Open after 17 s | Refused |
| --- | --- | --- | --- |
| 3 | 3 | 3 | 0 |
| 30 | 30 | 30 | 0 |
| 300 | 64 | 64 | 236 (connection reset) |

The three sockets of TUI-022 are 3 of the 64 places of the computer, which the screen shares
with each other client on that address. The hub reads the token of each socket again every 15
seconds and writes its time of use. A hub behind a proxy, a link or the gateway was not tested.

## Load of the polling for 50 devices

By TUI-021, in one minute: 1 list of devices, 1 list of sessions, and for the selected device 4
reads of its checks and 4 of its events. That is **10 requests each minute**, and 3 sockets with
4 token checks each (12 each minute). A change of the selection adds 2 requests.

Measured with 50 devices on a loopback hub, 20 requests each (debug build of the hub):

| Request | Answer | Median | Slowest |
| --- | --- | --- | --- |
| Devices (`devices/list.graphql`, 50 devices) | 14,995 bytes | 16.5 ms | 17.2 ms |
| Live sessions (`sessions/list.graphql`, none) | 84 bytes | 0.8 ms | 2.0 ms |
| Events of one device (`events/list.graphql`) | 450 bytes | 0.8 ms | 1.5 ms |
| Checks of one device (none) | 33 bytes | 12.4 ms | 15.2 ms |

That is about 17 KB each minute for one screen. It is a lower bound: the devices had no checks,
almost no events and no sessions. The query of the checks was written for this test, because the
screen has no document yet.
