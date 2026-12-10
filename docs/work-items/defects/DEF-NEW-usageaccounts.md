# DEF-NEW-usageaccounts: "By account" shows one account, not the accounts of the operator

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-usageaccounts |
| Kind | Defect |
| Owner | [extensions-plan.md](../../plans/extensions-plan.md) AIS-022 and the tasks AU-8, AU-9, AU-10 |
| Serves | Row 4.12.0 of the work plan (usage counts first) |
| Version | 1.0 |
| Date | 2026-12-09 |
| Origin | The operator, 2026-12-09: "about 4 accounts, and By account shows one (Codex pro, account b5e06f32)". Found by reading the code on the branch `client/agent-usage-modal`. No credential file was read and nothing was run. |

## What was seen

The part "By account" of the Agent usage dialog shows one account, a Codex account of the plan Pro. The operator has about four accounts of the AI programs.

## Cause, from the code

The page and the hub are not the cause. The hub keeps one account for each device and program, and the page shows each account that the hub gives. The accounts are lost at the computer, in three places.

1. **Claude Code never gives an identifier.** `crates/agent-threads/src/drive/account.rs` says that Claude Code gives only its limits, in `rate_limit_event`: no `id`. `crates/daemon/src/push/accounts.rs`, function `outgoing`, sends an account only when `facts.id` is set and the program is not signed out. A Claude Code account has no identifier, so no Claude Code account is ever sent, and the page cannot show one.
2. **One account for each program on each computer.** The runner keeps "the newest account of each program" in memory (`crates/daemon/src/threads/runner/accounts.rs`, `Accounts::note`, which merges by program). `outgoing` skips a second account of the same program (`sent.iter().any(|done| done.source == ...)`), and the table `agent_usage.accounts` has the key `(device_id, source)` (`crates/hub/src/fleet/agent_usage/accounts/store.rs`). A program is signed in to one account at a time on one computer, so a second account of the same program shows only on a second computer whose daemon reports it.
3. **The facts come from the runner of threads, not from the files of the program.** The runner knows an account only after a program of its own reported it (Codex: `account/read` and the limit notices; Claude Code: its limits). A computer on which no thread ran since the runner started, or a computer with no runner, sends no account. The daemon asks the runner on its socket each 15 minutes and sends no account when the runner does not answer within 10 seconds (`crates/daemon/src/runtime/agent_usage/runner.rs`).

So the likely state of the operator: one computer runs Codex through the runner and reports it (the account b5e06f32); Claude Code has no identifier; the other computers have no runner that reported an account.

## Effect

The limits and the plan of Claude Code accounts, and of each account of a computer that has no running runner, are not on the page, the command `anima agents usage` or the tool `anima_agents_usage`. The Limits panel of Code shows the same list.

## To do

Not built: it needs work in the daemon and the runner, outside the client.

- [ ] Decide how a Claude Code account gets a key without reading a credential file (AIS-022, CAP-025): from a field that its own events give (if one exists), or by a key made from the folder of its configuration. The operator must decide, because the key leaves the computer.
- [ ] Decide whether the table keeps more than one account for each device and program (a program with two profiles), and change `(device_id, source)` if so.
- [ ] Let the daemon report an account when no thread ran: ask the program for its account with its own call, as the runner does for the models (TH104), so a computer with no thread still reports.
- [ ] A test in `crates/daemon/src/push/usage/account_tests.rs` for each case above.
