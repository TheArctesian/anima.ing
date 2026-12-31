# The accounts of agent programs on the hub: storage and the runner

| Item | Value |
| --- | --- |
| Document | The K2 and K12 parts of the accounts of agent programs (THR-341 to THR-350 of [agent-threads.md](../../docs/proposals/agent-threads.md) Section 4.31) |
| Version | 1.0 |
| Date | 2026-12-31 |
| Status | Approved under CON-001 (R-NEW-agentaccounts). The task that builds a part moves it into `database.md` or `hub-runner.md` in the same commit. |
| The other part | K1: [agent-accounts-k1.graphql](agent-accounts-k1.graphql) |

## 1. K2: the tables (schema `bots`, the next free numbers of the range 1100 to 1119)

`bots.agent_accounts` holds what a read may give: `id uuid pk`, `program text` of `^[a-z][a-z0-9_-]{0,63}$` (the hub checks it
against its catalogue; the database has no list, so a new program needs no migration), `label` of 1 to 40 characters, `kind`,
`device_id uuid null` (set exactly for `computer_copy`), `is_default`, `state`, `failure`, `last_worked_at`, `last_failed_at`,
`tested_at`, `added_at`, `signed_in_at`. Unique: (`program`, `label`), and one default for each program.

`bots.agent_account_values` holds the sealed value: `account_id uuid pk fk -> bots.agent_accounts on delete cascade`, `copy bigint`
from the sequence `bots.hub_sign_in_copies` (K12 Section 8.1), `key_id`, `nonce`, `ciphertext`. It is sealed with the `Vault` of the
hub, with the context `bots.agent_account_values:<account id>:<program>:<kind>`, so a value that is moved to a different account,
program or kind does not open. No backup holds its rows: it joins `NEVER_BACKED_UP` in `crates/anima-database` and in
`deploy/backup/pg-access.sh`. The rows of `agent_accounts` are in the backup. So after a restore each account keeps its label and
its bots, and shows NEEDS_SIGN_IN with VALUE_MISSING.

`bots.bots` gets `account_id uuid null`, with no foreign key. A deleted account leaves its identifier in the bot, so the bot is
BROKEN and does not fall to the default.

### The rows that exist

The migration only adds (ROL-034). It does not touch `bots.hub_sign_ins`, because its primary key is the program and the hub
before this release writes with it. At each start, before the first run, the hub moves each row of `bots.hub_sign_ins` in one
transaction: it opens the value, seals it with the new context, makes the account (label "Account 1", the kind from `device_id`,
default when the program has none) and deletes the old row. A row that does not open stays, and the log names the program only.

Existing bots have no `account_id`, so they use the default, which is the account of today. Nothing changes for them.

After a way back to the hub before this release, that hub finds no sign-in, and its bots are Broken until the person signs in
again. No sign-in is lost to a different account. A backup that the older script makes at that time would hold the sealed values,
because it does not know the new table: the release notes of the way back say so.

## 2. K12: the runner (protocol 3)

| Message | Change |
| --- | --- |
| `start` | `signIn` gets `account` (UUID) and `form`: `login_file` or `api_key`. `kind` gets `check` (Section 3). |
| `forgetSignIn` | `account` replaces `program`. It stops each run of that account that holds the revision `copy` or an older one. Today it names the program, and it would stop the runs of a different account whose value is older. |
| `refresh` | No change of its members. The hub finds the account from the run. A run with `form` `api_key` sends none, and the hub refuses one. |
| `login` | `account` (UUID): the one that the hub will write. One sign-in for each program at a time, as today. |
| `ended` | New cause `sign_in_refused`, with the outcome `failed`: the program said that the vendor refused the sign-in or the key. |

The change of `forgetSignIn` changes a meaning, so the protocol becomes 3 (K12 Section 11). The hub and the runner come from one
version, so no mixed pair runs.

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

`agent.account.add`, `.sign_in`, `.rename`, `.default`, `.remove`, `.test` and `.refused`. Each names the program, the account
identifier, the kind and the revision. None names a value or a path. The existing `agent.sign_in.*` entries stay readable.
