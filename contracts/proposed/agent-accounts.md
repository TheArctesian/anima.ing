# The accounts of agent programs on the hub: storage and the runner

| Item | Value |
| --- | --- |
| Document | The K2 and K12 parts of the accounts of agent programs (THR-341 to THR-350 of [agent-threads.md](../../docs/proposals/agent-threads.md) Section 4.31) |
| Version | 1.2 |
| Date | 2026-12-31 |
| Status | Approved under CON-001 (R-NEW-agentaccounts). The task that builds a part moves it into `database.md` or `hub-runner.md` in the same commit. |
| The other part | K1: [agent-accounts-k1.graphql](agent-accounts-k1.graphql) |

## 1. K2: the tables

TH255 moved this section into [database.md](../database.md) (migration 1113).

## 2. K12: an API key in a run (TH257)

| Message | Change |
| --- | --- |
| `start` | `signIn` gets `form`: `login_file` or `api_key`. |
| `refresh` | A run with `form` `api_key` sends none, and the hub refuses one. |

TH255 made protocol 3, and TH256 added the kind `check` and the cause `sign_in_refused` ([hub-runner.md](../hub-runner.md) Sections 5.4,
7.6 and 7.7). The hub and the runner come from one version, so no mixed pair runs.

**An API key in a run.** The recipe of the program in the catalogue says how the program takes a key: the name of one environment
variable of the program, or a login file that the child writes as it does today (mode `0600`, in the home of the run). A program
with neither takes no key on the hub. The key is never an argument, and no other process of the runner gets it. The agent of the
run can read its own key, as it can read the login file today. The form of a key says so, and advises a key with a spending limit.

## 3. The state of an account, its test and the audit

TH256 moved these sections into [hub-runner.md](../hub-runner.md) Section 7.7.
