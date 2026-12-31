# The accounts of agent programs on the hub: storage and the runner

| Item | Value |
| --- | --- |
| Document | The K2 and K12 parts of the accounts of agent programs (THR-341 to THR-350 of [agent-threads.md](../../docs/proposals/agent-threads.md) Section 4.31) |
| Version | 1.1 |
| Date | 2026-12-31 |
| Status | Approved under CON-001 (R-NEW-agentaccounts). The task that builds a part moves it into `database.md` or `hub-runner.md` in the same commit. |
| The other part | K1: [agent-accounts-k1.graphql](agent-accounts-k1.graphql) |

## 1. K2: the tables

TH255 moved this section into [database.md](../database.md) (migration 1113).

## 2. K12: the runner (protocol 3)

| Message | Change |
| --- | --- |
| `start` | `signIn` gets `form`: `login_file` or `api_key`. `kind` gets `check` (Section 3). |
| `refresh` | A run with `form` `api_key` sends none, and the hub refuses one. |
| `ended` | New cause `sign_in_refused`, with the outcome `failed`: the program said that the vendor refused the sign-in or the key. |

TH255 made protocol 3: `account` in `signIn`, `forgetSignIn` and `login` ([hub-runner.md](../hub-runner.md)). The hub and the runner
come from one version, so no mixed pair runs.

**An API key in a run.** The recipe of the program in the catalogue says how the program takes a key: the name of one environment
variable of the program, or a login file that the child writes as it does today (mode `0600`, in the home of the run). A program
with neither takes no key on the hub. The key is never an argument, and no other process of the runner gets it. The agent of the
run can read its own key, as it can read the login file today. The form of a key says so, and advises a key with a spending limit.

## 3. A test (`kind: check`)

A test is a run with a fixed prompt ("Reply with OK."), the access `ask`, no workspace, no git token, no tool server and a limit of
90 seconds. Each request of the program is refused. It takes a slot; it makes no thread, and its text goes nowhere. Only a person or
a write token starts it. The hub never starts one by itself, because it uses the account.

## 4. How a result changes the state

| What the hub sees | State |
| --- | --- |
| A turn of a run, a session or a test completed | WORKING, `last_worked_at` |
| `ended` with `sign_in_refused` | NEEDS_SIGN_IN with REFUSED, `last_failed_at` |
| The computer of a copy reports `signed_out`, is deleted, or its token is revoked | The value is deleted: NEEDS_SIGN_IN with COMPUTER_SIGNED_OUT. Today the whole row goes; the account now stays, so its bots keep it. |
| A new sign-in, copy or key | NOT_USED |
| Each other end: a stop, a time-out, a limit, a fault of the network or of the project | No change |

The hub writes a result only when the run held the current revision of the account, or an older one with no new value from the person
after it. So a late failure of an old key does not mark a new key. The change to NEEDS_SIGN_IN and its one notification are in the
transaction that ends the run. A second failure in the same state sends nothing.

## 5. The audit

TH255 writes `agent.account.add`, `.sign_in`, `.rename`, `.default` and `.remove`. TH256 adds `.test` and `.refused`. Each names the program, the account
identifier, the kind and the revision. None names a value or a path. The existing `agent.sign_in.*` entries stay readable.
