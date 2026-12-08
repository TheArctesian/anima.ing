# Record: The security read of the code of bots (task TH198, 2026-12-08)

| Field | Value |
|---|---|
| Document | TH198 record: the separate security read of the code of bots (THR-285), its findings and their corrections |
| Date | 2026-12-08 |
| Code read | Commit e5ff795a3 of `bots/integration`: TH190 to TH193 as built, TH204 part 1, and the paths of TH205 to TH207 that exist |
| Corrections | Branch `bots/th198-fixes`, commits a34cc44b0, 331341ead and ea50f300a |
| Kind | Record. It adds no requirement (PLN-010). It answers task TH198 of [agent-threads.md](../../proposals/agent-threads.md). Its findings are entries of [security-findings.md](../../security-findings.md). |

How to read this record. A separate reviewer agent read the code. It got the code, Section 4.22 and Sections 6.15 and 6.15.2 of agent-threads.md, and no opinion of the sessions that wrote the code. It could not commit, so a different session records its read here and builds the corrections. The reviewer also wrote proof tests: each fails on the code that it read and passes after the correction. The operator decided two points after the read (R-NEW-codev6i).

## 1. The threat model

What a bot is: a standing start of an agent program with full access, with no person at the machine. A GitHub event brings the text of other people into its prompt. A run on the hub uses a copy of the sign-in of the agent program on the hub (R-NEW-codev6d).

Hostile input:

- The text of GitHub: titles, bodies and comments of issues and pull requests, logins, labels, branch names, names of jobs. Each account on GitHub can write a comment on a public repository. An account with write access can edit the comment of a different account.
- The number of events. A stranger can write many comments, and a fork can start many failed runs.
- The install script of an agent program and the server that serves it, and each child process of that script.
- A token of the hub in the hands of an AI agent: the token of the `anima` command on the computer of the person, and an API key with WRITE.
- A stolen daemon token (Section 6.15.2; R-NEW-codev6h accepts it until W7).

What must never be in a log, an error, an audit entry or an MCP result (LOG-007): a copied sign-in, in plain text or sealed; a token of the hub; the key of the hub; the text of a GitHub comment; a login of GitHub in an audit entry (the audit keeps the numeric account ID only, THR-280). A count of events is safe to log; the text is not.

What must never happen:

- An account that is not on "Who may ask" starts a run, also by an edit of a comment of an account that is on it.
- A flood of events of strangers fills the database or the audit.
- An AI agent adds an account to "Who may ask", or reads or removes the sign-ins of the hub.
- An agent program of a run reads the keys of the hub, its database or the socket of the VPN broker.
- A process of the installer outlives its time limit, or runs a script that is not from the pinned source.
- The text of GitHub closes the fence and writes as the runner.

## 2. Findings

| # | Severity | Finding | Entry | State |
|---|---|---|---|---|
| 1 | Critical | Runs and installs on the hub run as the user of the hub, in the container of the hub | SF-NEW-botrunnerisolation | Open: the runner container lane (R-NEW-codev6i, decision 1) |
| 2 | Medium | An edited comment passes the gate under its first author | SF-NEW-boteditedcomment | Built: commit a34cc44b0 |
| 3 | Medium | Refused events fill `bots.events`, `bots.triggers` and the audit with no limit and no retention | SF-NEW-botrefusedflood | Built: commit a34cc44b0 |
| 4 | Medium | "Person only" is decided by the kind of the token, and the declaration of an AI agent is voluntary | SF-NEW-botaskerscli | Built: commit ea50f300a (R-NEW-codev6i, decision 2); a residual risk stays |
| 5 | Medium | The life of a copied sign-in on the hub | SF-NEW-botsigninlifecycle | Open: the runner container lane; the removal at the deletion of a node is built (commit ea50f300a) |
| 6 | Low | The time limit of the installer leaves its children | (none) | Built: commit 331341ead |
| 7 | Low | The installer pins less than its comment says | (none) | Built: commit 331341ead; the pin of the binary and self-update off stay for TH193 and the runner lane |
| 8 | Low | The lines of the fence are fixed text | (none) | Built: commit a34cc44b0 |
| 9 | Info | Recorded by the reviewer with no action | (none) | No action. The brief gave only its rank. |

### 2.1 Finding 1: runs and installs on the hub run as the hub (Critical)

Where: `crates/hub/src/fleet/bots/runner/install.rs` (the executor of the install), `runner/home.rs` (the home of a run and its sign-in file). The image of the hub runs as the user 10001; `deploy/compose.yaml` mounts the key of the hub, the URL of the database, the keys of the object store, the key of the updater and the socket of the VPN broker into that container.

Effect: an install script, or an agent program with full access that a prompt turns, runs as the user of the hub. It can read each secret of the hub and the database, and use the VPN broker.

Decision: R-NEW-codev6i, decision 1: a runner service of its own, with its own user and volume, no secret, no route to the database and no socket of the broker. A separate lane drafts its contract.

What this branch does: nothing of the hub calls `install` or `write_sign_in` outside the runner module, and `copyAgentSignInToHub` has no resolver. The test `th198_the_hub_process_runs_no_install_and_writes_no_sign_in_for_a_run` (`runner/tests/isolation.rs`) reads the source of the hub and fails when a different module calls them. The proof test of the reviewer, `th198_an_install_script_cannot_read_a_secret_file_of_the_hub_user`, is kept with `#[ignore]` and names the open entry; the runner lane turns it on.

### 2.2 Finding 2: an edited comment passes the gate (Medium)

Where: `events/found.rs` and `events/read.rs`. The REST list of comments names the author of a comment, not the account that last edited it. An account with write access that is not on "Who may ask" can edit the comment of an account on the list, and the gate sees the author on the list.

Correction (commit a34cc44b0): a comment or an issue whose `updated_at` is later than its `created_at` starts nothing (`found::unedited`). This is the simple choice: the GraphQL read of the last editor needs a second read for each comment, and a different read path for the gate. The cost: a person on the list who corrects a typo must write a new comment.

The runner must use the text that the gate saw. A hash of the text in `bots.events` needs a new column, and K2 (`contracts/database.md`) lists the columns of that table, so that is a change of a contract. This branch does not change it. In its place, TH193 reads the item again before the run and applies the same rule `unedited` to it: an item that was edited after the gate starts nothing. The comment of `unedited` says so.

Tests: `th198_an_issue_whose_text_changed_after_it_was_opened_starts_nothing` and `th198_an_event_older_than_the_horizon_starts_nothing` (`events/tests/bounds.rs`); the proof test of the reviewer, `th198_a_comment_that_was_edited_after_it_was_made_starts_nothing`.

### 2.3 Finding 3: a flood of refused events (Medium)

Where: `events/taking.rs`, `events/gate.rs`. Each refused event wrote a row in `bots.events`, a Refused trigger and an audit entry, with no limit and no retention.

Correction (commit a34cc44b0):

- Past 20 refusals of strangers (NOT_ON_LIST or FORK) for one bot in one hour of event time, the event keeps its key only: no trigger and no audit entry (`gate::recorded`). The reader logs the number of such events, never their text. The limit is for each bot, not for each account: a flood from many accounts is the attack, and a limit for each account does not stop it.
- An event older than two days starts nothing (`found::HORIZON`).
- The daily retention job of the hub (`upkeep.rs`) calls `bots::events::forget`: it deletes the keys of used events that wait for no run after three days (the horizon and one day), and Refused triggers after 90 days. A key that is gone cannot start a second run, because an event older than the horizon starts nothing.

Tests: `th198_old_event_keys_and_old_refusals_are_forgotten` (`tests/it/bots/forgetting.rs`), `th198_the_refusals_of_strangers_past_the_cap_are_not_recorded` (`bounds.rs`), and the proof test of the reviewer, `th198_the_refused_events_of_a_stranger_are_bounded` (`tests/it/bots/events.rs`).

### 2.4 Finding 4: "Person only" and the token of the command line (Medium)

Where: `bots/graphql.rs` (`setBotAskers`), `bots/graphql/sign_ins.rs` (`hubAgentSignIns`, `removeHubAgentSignIn`). The roots refused an API key and a request with the declaration `Anima-Actor: agent`, but took the token of the `anima` command. An AI agent with a shell on the computer of the person can use that token with no declaration, and add its own account to "Who may ask".

Decision: R-NEW-codev6i, decision 2.

Correction (commit ea50f300a): the three roots refuse the token of the command line (`TokenKind::CommandLine`) with FORBIDDEN, after the refusal of an API key and before the refusal of an agent (`graphql/person.rs`, `in_app`). The commands `anima code bot askers`, `anima code bot sign-ins` and `anima code bot remove-sign-in` send nothing and print that only the person in the Anima app or a browser can do it (`crates/anima-cli/src/bots/in_app.rs`). The coverage test (CMD-031) names the three roots as exceptions. The home of a run on the hub holds no sign-in of Anima: `write_sign_in` first removes `.config/anima` of the home, with no follow of a link (`runner/home.rs`, `clear_anima_sign_in`).

Tests: `r_codev6i_the_token_of_the_command_line_cannot_use_a_root_of_the_person_in_the_app` (`tests/it/bots/in_app.rs`), `r_codev6i_askers_and_the_sign_ins_of_the_hub_refuse_on_the_command_line` (`anima-cli`, the hub sees no request), `th198_the_home_of_a_run_holds_no_sign_in_of_anima`.

Contract text: the operator approved the change of the K1 descriptions (R-NEW-codev6i, decision 5). The descriptions of the three roots in `contracts/schema.graphql` and its copy `crates/anima-cli/schema.graphql` say "a login or browser token". The signatures do not change. `copyAgentSignInToHub` keeps the command-line token (decision 3); the comment of `graphql/person.rs` says that its resolver must not use `in_app`.

A consequence: no screen of the client calls the three roots yet (TH196, TH197). Until one does, the person sets "Who may ask" and reads or removes a sign-in of the hub only with a request of their own with a login token.

No marker (R-NEW-codev6i, decision 4). The brief asked that the runner set a marker in the environment of an agent that makes `anima` send the declaration. THR-040 forbids each `ANIMA_` variable for an agent, and the operator chose to keep it: a run gets no token of Anima at all. On the hub, `clear_anima_sign_in` removes `.config/anima` from the home of a run. On a node, the daemon builds the environment of each agent from the login shell and leaves out each `ANIMA_` name (`ANIMA_TOKEN`, `ANIMA_TOKEN_STORE` and `ANIMA_HUB` are the names that `anima` reads) and each value of such a name under a different name (`crates/daemon/src/threads/runner/login.rs`, `left_out` and `parse`; hooks in `runner/launcher.rs`). A start of remote Code (`crates/daemon/src/remote_code/`) starts no process itself: the holder and the runner start it with the same environment. Test: `r_codev6i_no_token_of_the_command_line_reaches_an_agent`. The risk that stays, which the operator accepts: an agent on a computer of the person runs as that person, with the home of that person, so it can read the token of the desktop app or of the command line in the key store or in `~/.config/anima`, and use it.

### 2.5 Finding 5: the life of a copied sign-in (Medium)

Where: `bots/sign_ins.rs`, `runner/home.rs`. The plain sign-in file of a run is not removed after the run; a refresh of the token by the agent program is not sealed again; the removal at a sign-out on the node has no caller (the daemon has no sign-out report yet); the deletion or the revocation of the source node keeps the copy.

Correction of a part (commit ea50f300a): when a node is deleted, the copies of the sign-ins that came from it are removed in the same transaction, each with its audit entry (`device_deleted`). Test: `th198_a_copy_of_a_sign_in_goes_with_the_node_that_it_came_from`.

Open for the runner container lane: the revocation of a token of a node, the reseal after a refresh, the removal of the plain file after a run, and the report of a sign-out (TH205 to TH207).

### 2.6 Finding 6: the time limit of the installer leaves its children (Low)

Where: `runner/install.rs`. At the time limit, the installer killed the shell of the script, not its children.

Correction (commit 331341ead): the script runs in a process group of its own (`process_group(0)`), and a guard kills the whole group when the install ends, also early. A child that calls `setsid` leaves the group; the runner container of finding 1 is the bound for that. Test: the proof test of the reviewer, `th198_an_install_that_times_out_leaves_no_process_behind`.

### 2.7 Finding 7: the installer pins less than it says (Low)

Where: `runner/install.rs`. The download had no time limit and followed redirects; no audit entry named the script; the comment of the module said that the binary is pinned.

Correction (commit 331341ead): a time limit of 60 seconds for the download; a redirect is refused (`Failure::Redirected`), so the script comes from the pinned source and its SHA-256 is checked; the audit entry `agent.install` names the source and the SHA-256 of the script (BOT-062); the comment of the module says what is pinned and what is not. A client that follows a redirect makes the second request before the refusal; the script of that request never runs.

Tests: `th198_a_script_behind_a_redirect_is_refused_and_never_runs`, `th198_the_audit_entry_of_an_install_names_its_source_and_its_sha256`.

Open for TH193 and the runner lane: the pin of the hash of the binary that the script installs, and self-update off in the agent program.

### 2.8 Finding 8: the fence has fixed lines (Low)

Where: `events/fence.rs`. The lines that open and close the fence were fixed text, so a comment could write the close line and then text that looks like the runner.

Correction (commit a34cc44b0): each handing has its own mark of 16 random bytes in hex, in the open line and in the close line (`Mark`). `handed` returns the mark with the text, so the runner tells the agent which mark is real. Each line of the GitHub text still starts with `| `. Test: `th198_each_handing_has_its_own_mark_in_both_lines_of_the_fence`.

### 2.9 Finding 9 (Info)

The reviewer recorded it with no action. The brief of the corrections gave only its rank.

## 3. What the reviewer found sound

- `setBotAskers` and the roots of the sign-ins of the hub refuse an API key; an API key with READ scope changes nothing.
- "Who may ask" compares the numeric GitHub account ID only, never a login or a display name.
- One use of each event: the key of an event is taken under `FOR UPDATE` with `ON CONFLICT`, so a second delivery starts no run.
- No login of GitHub in an audit entry; the audit keeps the digits of the account.
- The copy of a sign-in is sealed with XChaCha20-Poly1305, with a random nonce and associated data that binds the sealed copy to its row.
- `pg_dump` of a backup leaves the rows of the sign-ins out (`--exclude-table-data`).
- The revisions of a bot are written under a lock.
- The reads of GitHub have a limit of pages, and "Who may ask" has a limit of accounts.
- No MCP tool changes "Who may ask", starts a run or reads a sign-in (MCP-004).

## 4. Risks that the operator accepts

- A token with WRITE can make, change, confirm and delete a bot (R-NEW-codev6e, R-NEW-codev6f).
- A run of a bot has full access (OD-THR134).
- The sign-in of a subscription of the person is on the hub (R-NEW-codev6d).
- The hub has no limit of the number of runs at the same time.
- A stolen daemon token until W7 (R-NEW-codev6h, decision 4).
- An agent on a computer of the person runs as that person and can read the token of the desktop app or of the command line of that person, and use it (R-NEW-codev6i, decision 4).

## 5. What stays for other tasks

- The runner container and its contract (finding 1; R-NEW-codev6i, decision 1). Until then, no code of the hub installs a program or writes a sign-in for a run.
- TH193: apply `unedited` to the item that it reads before a run (finding 2); tell the agent the mark of the fence (finding 8); the pin of the binary and self-update off (finding 7).
- The revocation, the reseal, the removal of the plain file and the sign-out report of a copied sign-in (finding 5).
