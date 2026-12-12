# Record: The security read of the import of bots (task TH224, 2026-12-11)

| Field | Value |
|---|---|
| Document | TH224 record: the separate security read of the import of bots from other apps (THR-292, task TH222, R-800) and of the import side of the triggers Issue opened and PR opened (THR-294, task TH225, R-804), its findings and their corrections |
| Date | 2026-12-11 |
| Code read | Commit 0181eeb82 of `dev` (TH222 and TH225 merged) |
| Corrections | Branch `bots/th224-import-security-read`, commits 976cb01ad and 6e3f44c38 (finding 2, R-NEW-importfolders) |
| Kind | Record. It adds no requirement (PLN-010). It is the security read of task TH224 of [agent-threads.md](../../proposals/agent-threads.md), Section 6.17. Its findings are entries of [security-findings.md](../../security-findings.md). The human checks of TH224 (HT-373 to HT-376) stay with the operator. |

How to read this record. A separate reviewer agent read the code that the import uses, wrote a proof for each finding (a test that failed on the code that it read, or a probe that it ran and then removed), and built the corrections that are narrow. A finding that needs a decision of the operator is not corrected here.

## 1. The threat model

What the import is: `botImportPreview` reads the files of another app and gives drafts; it makes no bot and stores no file. The files come from the caller (`files`), or the hub reads them from a repository that its GitHub App reads (`repositoryId`, or `link` of the form `https://github.com/<owner>/<repo>/blob|tree/<ref>/<path>`). `botExport` writes one bot as an Anima bot file. The command is `anima code bot import` and `export`; the MCP tool `anima_bot_import_preview` takes only a repository or a link (MCP-006). The client reads a chosen folder in the review of an import.

Hostile input:

- The text of each file: a definition that another person wrote, or a file of a repository that any account with push access to a branch changed. Any shape, up to 256 KiB for each file and 900 KiB in all.
- The link: any text up to 2,048 characters.
- A token of the hub of the lowest tier: an API key of read scope, also in the hands of an AI agent through MCP.
- The folder that the person chooses in the client: it can hold files of secrets next to the definitions.

What must never be in an answer, an error, a log line or an audit entry (THR-292, LOG-007): a value of `env`, `headers`, `mcpServers` or a secret of GitHub, or any other value of a field that stays behind.

What must never happen:

- The hub fetches an address that is not the API of GitHub, or reads a repository that its App does not read.
- One request stops the hub (memory or time).
- A token reads through the import what it cannot read by itself.
- An imported bot runs a trigger before the person confirms its terms (THR-273), or an event of an account that is not on "Who may ask" (THR-268) starts a run.
- A file whose name says that it may hold a secret leaves the computer of the person.

## 2. Findings

| # | Severity | Finding | Entry | State |
|---|---|---|---|---|
| 1 | High | A list of many empty jobs or schedules copies the soul into each one before the limit of drafts holds: about 22 GB for one request | SF-NEW-importfanout | Built: commit 976cb01ad |
| 2 | Medium | An API key reads the Markdown of any repository of the hub through the import, which `codeFile` refuses to it | SF-NEW-importkeyread | Built: commit 6e3f44c38 (R-NEW-importfolders, OD-THR161 option C) |
| 3 | Medium | The client sends files that may hold a secret (`auth.json`, `credentials/`, `sessions/`, a name with `token`) to the hub | SF-NEW-importclientsecret | Built: commit 976cb01ad |
| 4 | Low | The names that stay behind are deduplicated in quadratic time and have no limit | SF-NEW-importleftoutcost | Built: commit 976cb01ad |
| 5 | Low | "Stays behind" can show a value: a key in the form of a UUID, and a token where a schedule goes | SF-NEW-importleftoutvalue | Built: commit 976cb01ad |
| 6 | Info | The time of an Anima bot file goes into a cron line as it is | (none) | Built: commit 976cb01ad |
| 7 | Info | The fields under an allowed field stay behind with no name | (none) | Recorded. No action. |
| 8 | Info | Checked, and held | (none) | No action. |

### 2.1 Finding 1: the fan-out of the jobs of a profile (High)

Where: `crates/hub/src/fleet/bots/import/readers/profile.rs` (`read`) and `readers/orca.rs` (`list`, `bot`). The reader of a Hermes profile or an OpenClaw workspace made one `Found` for each job of `cron/jobs.json`, with the soul (`SOUL.md`) copied into its instructions, and collected all of them. The limit of 200 drafts (`MOST_DRAFTS`) and the limit of 20,000 characters held only after that, in `finish`. The reader of an Orca package did the same for each schedule and each suggested event.

Proof: a probe (removed) ran the reader with a soul of 256 KiB and 2,000 jobs `{}`: the peak memory of the process rose from 21 MB to 550 MB; with 2,000 Orca schedules it rose to 1,069 MB. A file of 85,000 jobs `{}` is 255,001 bytes, under the limit of 256 KiB, so one request with two files holds about 22 GB. The test `th224_a_list_of_many_jobs_gives_at_most_the_drafts_of_one_import` (`import/tests/hostile.rs`) failed on the code read: 1,000 outcomes in place of 201.

Who can cause it: any token of read scope, also an API key, with `files`; or with `repositoryId` or `link`, any account that can push a `cron/jobs.json` to a repository that the hub reads, and a token that asks for it. Effect: the hub process runs out of memory and stops.

Correction: a reader takes at most 200 jobs, schedules or suggested events of one file (`MOST_DRAFTS`, now visible to the readers), and gives one skip "more jobs than one import gives" for a profile with more.

### 2.2 Finding 2: an API key reads code through the import (Medium)

Where: `crates/hub/src/fleet/bots/graphql/import.rs` (`bot_import_preview`, `remote`), `import/fetch.rs`. K1 says that `botImportPreview` takes any token of read scope. With `link`, the hub reads the one file that the link names, at any ref, in any repository that its App reads, and a reader of an agent file copies the body of a `.md` file into the instructions of the draft, up to 20,000 characters. `codeFile` refuses an API key: "a file of a repository's code can hold a secret the hub does not look for" (PRJ-033, K-E1 Section 13.5, `API_KEY_REFUSED_ROOTS`).

Proof: a probe test (removed) made an API key of read scope, scripted a private file `docs/runbook.md` in the fake GitHub of the tests, and asked for it twice with that key. `codeFile` answered FORBIDDEN; `botImportPreview` with `source: CLAUDE_CODE_AGENT` and `link: https://github.com/OCTO/widgets/blob/main/docs/runbook.md` gave a draft whose instructions held the whole text of the file. Steps to repeat it on a real hub: make an API key of read scope; send `query { botImportPreview(input: { source: CLAUDE_CODE_AGENT, link: "https://github.com/<owner>/<private repo>/blob/main/README.md" }) { drafts { instructions } } }` with it; the answer holds the text of the README.

The MCP tool cuts the instructions to 500 characters, but an API key can send the query itself. Also `.toml` (three string keys), a workflow (its prompt) and an Anima file come across, but not other files.

Decision: the read left it open, because K1 and THR-292 said "any token of read scope". The operator chose option C of OD-THR161, "Agent folders only" (R-NEW-importfolders, 2026-12-11).

Correction (commit 6e3f44c38): with `repositoryId` or `link`, an API key reads only the agent folder of the named source (`.claude/agents`, `.codex/agents`, `.github/workflows`, `.grok/agents`, `.github/agents`, `.opencode/agents`, at the root or under a folder) and a file of the source directly in it; for Hermes, OpenClaw and Orca, a folder (the hub reads only their fixed files there) or one of the fixed files; and no Anima bot file, which has no fixed place. Else FORBIDDEN with a fixed sentence, before the repository is looked up or anything is fetched (`Source::key_may_read` in `import/model.rs`, called in `graphql/import.rs`). A login, browser or command-line token reads each path as before, as `codeFile` lets it: the narrow reading of the decision. K1, its copy in `crates/anima-cli/schema.graphql`, the generated client types and the description of the MCP tool say so. Tests: `r_importfolders_an_api_key_reads_only_the_agent_folder_of_its_source` (a read key gets FORBIDDEN and no text for `docs/runbook.md` with five sources and for a repository read of ANIMA, the fake GitHub hears no request for the file, a link inside `.claude/agents` works, and a login token still reads `docs/runbook.md`) and `r_importfolders_an_api_key_reads_only_the_folder_of_an_agent_or_a_workflow` and `r_importfolders_an_api_key_reads_only_the_fixed_files_of_a_profile_or_a_package` (the rule of each source, in `import/tests/link.rs`).

What stays: an agent folder of any branch can hold any text that an account with push access puts there, and a key reads it as instructions.

### 2.3 Finding 3: the client sends files of secrets (Medium)

Where: `apps/client/src/lib/code/bots/import/sources.ts` (`pickFiles`). The rule of the client left out only `.env*`, `*.pem` and `*.key`. The hub and the `anima` command also leave out `auth*.json`, a name with `token` or `credential`, and each file under `credentials/`, `sessions/` or `vault/` (`names::may_hold_a_secret`, `source_files::may_hold_a_secret`). For Hermes, OpenClaw and Orca, the client sends each `.json` and `.md` file at each depth of the chosen folder, and Hermes keeps its keys in `auth.json` beside `SOUL.md`.

Proof: the test `TH224: a file that the hub never reads for a secret in its name never leaves this computer either` (`import.test.ts`) failed on the code read: `profile/auth.json`, `profile/credentials/openai.json`, `profile/Sessions/2026-12-11.json` and four other files were in the request.

Effect: the hub skips them by name, so no value reaches an answer, but the secret leaves the computer of the person in the body of a request. Who can cause it: the person, by choosing the folder of a profile as the review asks.

Correction: the client uses the same rule as the hub and the command.

### 2.4 Finding 4: the cost of the names that stay behind (Low)

Where: `import.rs` (`finish`) and `readers/workflow.rs` (`secret_names`). Each name was checked against each earlier name (`Vec::contains`), and the list had no limit. One Anima file of 256 KiB with 24,743 keys took 0.3 seconds in a release build (1.7 seconds in a debug build) on the thread of the request and gave 24,743 names; a workflow with 17,801 distinct `secrets.X` took 1.5 seconds in a debug build.

Proof: the test `th224_the_fields_that_stay_behind_are_capped` failed on the code read: 5,000 names in place of 101.

Correction: a set keeps the deduplication linear, and a draft names at most 100 fields, then "more fields".

### 2.5 Finding 5: a value in "Stays behind" (Low)

Where: `import/names.rs` (`field`) and `import/timing.rs` (`left_out`). `field` hid a run of 20 or more letters and digits, but a key with separators passed: `a23e4567-e89b-12d3-a456-426614174000` (a UUID, the form of many API keys) was shown. `left_out` showed a schedule that does not fit as `schedule <text>` when the text held only letters, digits and `*/,-:=;`, so a hex token or a key that a file wrote where its schedule goes was shown.

Proof: the test `th224_a_value_where_a_name_or_a_schedule_goes_is_not_shown` failed on the code read. Who can cause it: the author of the file, by mistake; the value goes back to the same person who sent it, so the effect is small.

Correction: a field name with more than 8 digits is "a field with an unusual name"; a schedule with a run of more than 12 letters and digits is named only as `schedule`. The longest word of a cron line or an RRULE (`BYMONTHDAY`) is shorter.

### 2.6 Finding 6: the time of an Anima bot file (Info)

Where: `readers/anima.rs` (`scheduled`). The reader split `time` at `:` and put both parts into a cron line. A time `* *:0` with no days gave the line `0 * * * *`, a run each hour. The review shows the schedule, so the person sees it. Test: `th224_the_time_of_an_anima_file_is_a_clock`. Correction: the hour and the minute are one or two digits each.

### 2.7 Finding 7: the fields under an allowed field (Info)

The readers name each other key of the top level and of a job, but not the other keys under an allowed key: the keys of `payload` and of `schedule` of a Hermes job beside `message`, `text`, `expr`, `cron` and `tz`, the keys of an Orca schedule beside `name`, `prompt`, `rrule`, `cron`, `timezone` and `results`, and the keys of a step of a workflow. No value of them comes across; only the list "Stays behind" is shorter than the file. No action.

### 2.8 Finding 8: checked, and held (Info)

- The link: only the prefix `https://github.com/`, then four or more segments of a closed set of characters; no `%`, `?`, `#`, `\`, userinfo or `..` in the owner, the repository, the ref or the path. The hub never fetches the link: it finds the repository by name among those that its App reads, and the provider builds the path to `api.github.com` again. A link to a repository that the hub does not know is NOT_FOUND. A folder link reads only the files that the source reads, at most 40, never a link in the repository, and never a file whose name may hold a secret (`fetch.rs`). The test `a_parsed_link_never_leaves_github` covers the parser.
- No SSRF: the import makes no request of its own; each read is a request of the GitHub App, counted against the budget of the request.
- YAML: an alias is one node and is never expanded; the depth stops at 32 and the events at 50,000. Probes with 256 KiB of anchors, aliases, flow keys, complex keys, brackets, quotes, folded text and long plain keys each took less than 0.15 seconds in a debug build. TOML and JSON have the depth limits of their parsers.
- No value in an error: each refusal is fixed words; `SourceFile` and `BotImportFile` print no text; the import writes no log line, event or audit entry (`th222_no_answer_log_event_or_audit_entry_holds_a_value_that_stays_behind`).
- `botExport` gives only the name, the program, the instructions, the schedule and the events of one bot, which `bot(id)` already gives to the same tokens: never the askers, the terms, the place or the repository. An export imported again gives the same five fields and no more (`thr_292_an_exported_bot_imports_as_the_same_definition`).
- The events of an import, also ISSUE_OPENED and PULL_REQUEST_OPENED: an import gives no askers and no terms, so `makeBot` makes a bot whose events are refused (NOT_ON_LIST) and whose triggers wait (TERMS_NOT_CONFIRMED) until the person confirms the terms and sets "Who may ask" (`events/gate.rs`, `verdict` and `waits_for`). A pull request from a fork starts nothing. A schedule needs only the terms; an API key of write scope can confirm them (R-768), so an agent can arm a scheduled bot whose instructions came from a file of a repository. That is the decision of R-768, not a defect of the import.
- The client shows names, instructions and reasons as text: no `{@html}` and no link in the review of an import.
- The MCP tool takes no file text, only `repositoryId` or `link`, and cuts the instructions to 500 characters.

## 3. Risks that stay

- After R-NEW-importfolders, an API key reads any text that is put in an agent folder of a branch: the folder is the bound, not the content.
- The instructions of an imported bot are text of another person. The person reviews them before the bot is made, and a trigger waits for the terms; nothing in the hub checks what the instructions ask the agent to do.
- A literal secret written in a prompt or an instruction (not in `${{ secrets.X }}`) comes across: the hub cannot tell it from text.
