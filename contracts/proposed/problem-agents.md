# Problem agents: the trigger, the bot with no repository and the report

Status: **draft**, version 1, 2026-12-26 (task PB2). No ruling accepts it (CON-001). Do not build from it.
Plan: [problem-agents-plan.md](../../docs/plans/problem-agents-plan.md), PRB-001 to PRB-019.
The K1 definitions are in [problem-agents-k1.graphql](problem-agents-k1.graphql). This text holds the rules that they cannot hold, and the
changes of K2, K3 and K12. Task PB3 moves each part to its contract with the code, and deletes both files.

## 1. What this version is

A check goes Down. The hub waits 3 minutes, makes the brief, and starts a run **on the hub**. The run has no login and
no way into a device (K12 Section 3). It ends with a report. It changes nothing.

Not in this text, because each part needs its own text and ruling:

| Part | Requirement | Task |
| --- | --- | --- |
| A run on a machine, with the login of the operator | PRB-012, PRB-031 to PRB-034 | PB8 |
| The Stop button, "Ask first for risky changes", "Do not touch" for a command | PRB-035 to PRB-039 | PB6 |
| The list of changes, the repair and the watch after it | PRB-017, PRB-020 to PRB-026, PRB-030 | PB7, PB8 |
| The look list | PRB-011, PRB-013 | PB5 |

A bot of this version can therefore not become a bot that repairs by an update of the hub. PB6 and PB8 must add a new field that a
person sets, and each change of a bot clears its confirmation (THR-273).

## 2. The bot with no repository

- A bot has a repository or it has `problems`, and never both. With `problems`, these are null, empty, false or 0: project, repository,
  place, `anyDevice`, `localModel`, schedule, events, workers. A different value is VALIDATION on its field.
  The reason: a run with a repository holds a token that can push (OD-THR158), and the brief holds text that an attacker can write.
- `changeBot` cannot change a bot of one sort into the other: VALIDATION on `problems`.
- `makeBot` and `changeBot` stay Write. `confirmBotTerms` of a bot with `problems` is Person only: FORBIDDEN for an API key
  and for a request that declares an AI agent. So an agent can prepare such a bot, and only a person can turn it on.
- The form and the command must say before the confirmation: "The facts about your devices go to <vendor of the program>."
- `botExport` of such a bot gives the kinds and `dailyRuns`, and never a device or a group. An older hub refuses that file.

## 3. The trigger

### 3.1 The start

1. The decision that writes the notification Down (`notifications::decision`) also writes the start of the problem, in the same
   transaction, and also when the check has no channel. Still Down writes nothing. So a check in maintenance starts nothing (PRB-003).
2. A bot takes the problem when it watches the device, is not paused and its terms are confirmed. When more than one bot can take it, the
   oldest bot takes it, and the others write nothing (PRB-006).
3. The first problem makes a trigger with the outcome WAITING and the reason PROBLEM_WAIT. Each problem that the same bot takes before the end of the 3
   minutes goes into the same trigger. A later problem does not make the wait longer.
4. A paused bot counts one skipped trigger for each problem, as THR-279 says. A bot with terms that are not confirmed writes a
   trigger with TERMS_NOT_CONFIRMED only if it has no waiting trigger.

### 3.2 The end of the wait

The hub does these checks in this order, in one transaction. The first that applies decides:

| Check | Result |
| --- | --- |
| No problem of the trigger is open, or each open one is in maintenance now | SKIPPED, PROBLEM_ENDED |
| Each open problem had a run in the last 24 hours, of any bot, for the same check | SKIPPED, SAME_PROBLEM, with the thread of that run |
| The bot started `dailyRuns` problem runs in the last 24 hours | REFUSED, DAILY_LIMIT |
| A run of the bot is active | WAITING, ACTIVE_RUN. New problems join this trigger. The checks run again when the run ends |
| A gate of THR-264, THR-276 or THR-283 is closed | WAITING with its reason, as for each bot. The checks run again when the gate opens |
| None | STARTED |

- A trigger waits at most 24 hours (THR-265). A bot has at most one waiting trigger of this kind.
- A problem with an older run stays in the list of a trigger that starts for a different problem.
- After a restart, the hub continues each wait from its stored time. A wait that ended while the hub was off ends at once.
- With DAILY_LIMIT the hub sends one PROBLEM_REPORT: "No agent started: the limit of today is reached." It sends this one time in 24 hours for each bot.
- Quiet hours delay no run and no PROBLEM_REPORT of this trigger (PRB-040).

### 3.3 What the plan says differently

PRB-006 says that a problem that comes back "goes to the thread of the first run as a new entry". The entries of a thread are a sequence
that only its runner writes (K12 Section 7.3), and the run is gone. So the trigger names that thread, and the hub writes nothing into it.

PRB-002 names three kinds. This version has one. NOT-010 is approved and not built. A threshold alert is only in
test builds, and only for the processor and the memory. A full disk starts a run only when a check of the operator goes Down for it.

## 4. The prompt

The hub composes the prompt in this order (THR-263, THR-269):

1. The instructions of the bot.
2. Fixed text of the hub: what started the run, that the run cannot reach a device, and the form of Section 5.
3. The brief of each device with an open problem (`problem_brief::for_agent`), in one fence with one random mark. At most 5 devices; the
   others have one line each. Each row has a label that is unique in the prompt: `P1` a problem, `K1` the disk, `M1` a metric, `O1` another
   problem, `D1` a device that depends on it, `C1` a change, `E1` an event.

The prompt has at most 128 KiB. The hub removes rows from the end of the longest section until it fits, and says so in the gaps. It never cuts the instructions.

## 5. The report

The final message of the run must hold one block that starts with a line ` ```anima-report ` and ends with a line ` ``` `. The hub
uses the last such block. Text outside it stays in the thread only.

```json
{
  "sure": "probable",
  "summary": "Old backups fill the disk.",
  "cause": "The disk /data is 99 % full, and it grew each night at the time of the backup.",
  "facts": [ { "text": "The disk is 99 % full.", "row": "K1" }, { "text": "The backup keeps too many copies." } ],
  "nextSteps": [ "Delete the backups that are older than 90 days." ],
  "notDone": [ "I could not see which folder is large." ]
}
```

- `sure` is `sure`, `probable` or `not_known`. `sure` and `summary` are required. `cause` is required unless `sure` is `not_known`, and is then absent.
- The hub reads at most 32 KiB of the block, refuses an unknown member, and refuses a list or a text over its limit in K1.
- Then it does this to each text, in this order: remove control characters, make one line, redact (RED-001).
- A `row` that the prompt did not hold gives a fact with no row. `sure` with no fact that has a row becomes `probable`.
- A block that the hub refuses, or no block, gives `reportState: MISSING`. The hub does not ask the agent again (PRB-018).
- The client and the command show a text of a report as plain text: no Markdown, no link and no picture.

The report is the word of an agent that read text of a broken device. It can be wrong, or an attacker can shape it. No code may use a report
to start or to approve an action.

## 6. The second message

`PROBLEM_REPORT` goes one time to each channel of the checks of the trigger, after the report is READY or MISSING.

| State | Text |
| --- | --- |
| READY, `sure` or `probable` | "<device>: <summary>" and, for `probable`, "This is probable, not sure." |
| READY, `not_known` | "<device>: the agent did not find the cause." |
| MISSING | "<device>: the agent gave no report." |

The placeholders of the templates are those of the kind DOWN, with `message` as the summary. A push follows MOB-070: outside its sealed part it holds
only the version, the kind, the opaque ID of the trigger, a tag and fixed words. A report that comes after the person stopped the run sends nothing.

## 7. K2, range 1100–1119 of `fleet/bots`

The next free migration of the range:

- `bots.bots`: `project_id` and `repository_id` can be null, and are null exactly when `problem_kinds` is not empty. New: `problem_kinds text[] not null
  default '{}'` of (`check_down`), `problem_groups text[] not null default '{}'`, `problem_daily_runs int null` (1 to 100, set exactly with a kind). A check
  holds the rule of Section 2. `bots_trigger` also permits a kind.
- `problem_devices` (`bot_id` fk cascade, `device_id` fk `devices.devices` cascade, pk of both).
- `problem_starts` (`id uuid pk`, `check_id` fk `checks.checks` cascade, `device_id` fk cascade, `started_at`, `ended_at null`). At most one open row for each check.
  The decision writes it. The hub deletes an ended row after 30 days when no trigger names it.
- `triggers`: `kind` also takes `problem`. New: `wait_until timestamptz null`.
- `trigger_problems` (`trigger_id` fk cascade, `kind`, `check_id null` and `device_id null` fk set null, `started_at`, `ended_at null`; index `(check_id, started_at desc)`).
- `reports` (`trigger_id` pk fk cascade, `at`, `sure null`, `body jsonb null`): both null for MISSING. It holds text of an agent and of devices, so the diagnosis
  file and each log leave it out (LOG-007).

`notifications.outbox` and `notifications.deliveries` also take the kind `problem_report`.

## 8. K3

- `notifications` gives a port, `Starts`, that the wiring fills with `bots::problems`. `notifications` does not import `bots`.
- `bots` gets the edges `checks`, `devices`, `metrics` and `events` for the facts of the brief, read only, and the crate `problem-brief`.
  The brief reads the audit log of one device from the store, so it does not have the limit of 15 pages that `anima problem brief` has.
- `confirmBotTerms` asks `person_only` when the bot has `problems`.

## 9. K12

No message and no member changes. `workspace` and `git` are absent for a bot with no repository, and the run gets an empty workspace
(Section 5.4). `limits.seconds` is 900 for a problem run. Section 5.4 gets this sentence: "Both are absent also for a bot with `problems`."

## 10. The audit log

| Action | `change` holds | `change` never holds |
| --- | --- | --- |
| `bot.make`, `bot.change` | also the kinds, the device IDs, the groups and `dailyRuns` | the instructions |
| `bot.trigger` | also the IDs of the checks and devices, at most 50, and the count | a name, a message of a check |
| `bot.report` (new, by the hub) | the thread, the state, `sure`, the count of facts with a row | any text of the report |

## 11. Older applications

`Bot.projectId` and `Bot.repositoryId` can be null. A released `anima` or application expects a value. Its list of bots fails when the hub has one
bot with `problems`, and works again when that bot is deleted. PB3 must first make each reader accept null, and that
release must be out before a hub lets a person make such a bot. `anima` must say "Update anima" for it.

## 12. Commands (CMD-030)

| Function | `anima` | MCP |
| --- | --- | --- |
| Make or change | `anima code bot make --problem check-down --watch-device <DEVICE>... --watch-group <NAME>... --daily-runs 10` (`--device` is the place of a run today) | `anima_bot_make`, `anima_bot_change` |
| Turn on | `anima code bot confirm` | None: a person does it |
| Try it now | `anima code bot run <BOT> --look-at <DEVICE>` | None, as today: no MCP tool starts a bot |
| The runs and reports | `anima problem runs [DEVICE]` | `anima_problem_runs` |

## 13. Tests that PB3 must have

- The clock is a parameter: a problem of 2 minutes 59 seconds starts nothing; two problems in 3 minutes start one run; a restart in the wait loses nothing.
- 100 checks go Down at once: one run starts.
- A check that goes Down and Up for 24 hours starts one run.
- The report parser gets hostile blocks: two blocks, 1 MiB, an unknown row, a control character, a secret, a link, a Markdown picture.
- A brief with a report block in a check message: the hub uses only the block of the final message.
- An API key and a declared agent cannot confirm. No audit entry, log line or error holds a text of a report.
