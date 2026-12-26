# Problem agents: the trigger, the bot with no repository and the report

Status: accepted by R-NEW-problemtexts (operator, 2026-12-26, CON-001), version 1 (task PB2). The hub does not serve it before task PB3, which needs a security read first.
Plan: [problem-agents-plan.md](../../docs/plans/problem-agents-plan.md), PRB-001 to PRB-019.
The K1 definitions are in [problem-agents-k1.graphql](problem-agents-k1.graphql). This text holds the rules that they cannot hold, and the
changes of K2, K3 and K12. Task PB3 moves each part to its contract with the code, and deletes both files.

## 1. What this version is

The hub sends a notification of a problem, for example a check that is Down or a disk that is almost full. It waits 3 minutes, makes the brief, and starts a run **on the runner of the hub** (K12). The run holds no credential of
a device (K12 Section 3), and it starts only while the firewall keeps it away from the devices. It ends with a report.

- **Only the runner of K12.** On a hub of the one-click install, the place "the hub" is the node of the same computer (K12 Section 10, R-782): a run there has
  the login of the operator. So a bot with `problems` never runs on a node before PB8. When the hub has no runner, `makeBot`, `changeBot`,
  `confirmBotTerms` and `runBot` give UNAVAILABLE: "This hub cannot run problem agents yet." The start checks it again.
- **Only behind the firewall.** The run starts only while `egress` is `restricted`. With `unknown`, where other bots run (K12 Section 2.4), it waits with
  RUNNER_NOT_READY.
- **The run has the internet.** The program needs its vendor, and the runner does not limit the other addresses. Text of a broken device can make the
  agent send the brief to a different address. The brief is redacted (RED-001), and the run holds the sign-in of the program. The warning of Section 2 says so.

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
- `makeBot`, `changeBot`, `pauseBot`, `stopBot` and `deleteBot` stay Write. `confirmBotTerms`, `resumeBot` and `runBot` of a bot with `problems` take a login
  or browser token only (`person::in_app`, R-771). They refuse an API key, a request that declares an AI agent, and the token of the command
  line, because an agent at the computer of the person can run `anima`. So an agent can prepare or stop such a bot, and cannot turn it on.
- The confirmation keeps the IDs of the devices that the selection gives at that time. A device that joins a group later is in `notConfirmed`, and the bot does
  not watch it. A device that leaves the selection is not watched from that moment.
- The form must say before the confirmation: "The facts about these devices go to <vendor of the program>. Text from a broken device can make the
  agent send them to someone else." It lists the devices.
- `botExport` of such a bot gives the kinds and `dailyRuns`, and never a device or a group. Its format is `anima.bot/2`, so a hub that reads only version 1 refuses the file. An import leaves the devices empty.

## 3. The trigger

### 3.1 The start and the end of a problem

1. The code that decides a notification of Section 3.4 also opens a row of `problem_starts`, and also when no channel gets it.
   Still Down opens nothing. A device or a check in maintenance opens nothing, for each kind (PRB-003). The write has its own savepoint and `on conflict do
   nothing`: a fault of it never drops a heartbeat or a notification (PRB-008).
2. Section 3.4 says what ends each kind. A pause or a deletion of the check and a deletion of the device also end it. Unknown and maintenance do not.
3. A round of `bots`, not the heartbeat, gives each new row to a bot, at most 5 seconds later. A bot can take it when it watches the device, is not
   paused and its terms are confirmed. When more than one can, the oldest takes it, and the others write nothing (PRB-006). A row that no bot takes is done:
   a bot that is confirmed later does not take it.
4. A paused bot that would take the problem counts one skipped trigger (THR-279).

### 3.2 The wait and the start of the run

- Each problem has its own `ready_at`: its start and 3 minutes (R-967). When the device has `expectedOfflineUntil` later than that, it is that time.
- A bot has at most one waiting trigger of this kind. A problem that the bot takes joins it, with each reason of the wait. With none, it makes one
  with WAITING and PROBLEM_WAIT.
- The round looks at a waiting trigger when a `ready_at` passes, when a run of the bot ends, and when a gate opens. It does the checks below in this order in one
  transaction, with the row of the bot locked. The first that applies decides.

| Check | Result |
| --- | --- |
| The bot is paused | SKIPPED, PAUSED |
| No problem is open on a device that the bot watches now, outside maintenance | SKIPPED, PROBLEM_ENDED |
| No such problem has passed its `ready_at` | WAITING, PROBLEM_WAIT |
| Each such problem had a run in the last 24 hours, of any bot, for the same thing (Section 3.4) | SKIPPED, SAME_PROBLEM, with the thread of the newest run |
| The bot started `dailyRuns` runs of this kind in the last 24 hours | REFUSED, DAILY_LIMIT |
| A run of the bot is active | WAITING, ACTIVE_RUN |
| A gate of THR-264, THR-276 or THR-283 is closed | WAITING with its reason |
| None | STARTED |

- "Such problem" in the rows after PROBLEM_WAIT is one that has passed its `ready_at`. A problem that has not goes to a new trigger with
  PROBLEM_WAIT when the first one starts, is skipped or is refused. So no run starts for a problem of less than 3 minutes.
- The 24 hours of THR-265 count for each problem. A problem that waited for 24 hours leaves the trigger; when none is left: SKIPPED, WAITED_TOO_LONG.
- For SAME_PROBLEM, each run that the runner accepted counts, also one that failed, was stopped or was lost. A run by hand does not count.
- The round that starts the waiting triggers of the other bots must not take a trigger of this kind.
- All times are in the store. After a restart the hub continues, and a time that passed while it was off counts at once.
- With DAILY_LIMIT the hub sends one PROBLEM_REPORT: "No agent started: the limit of today is reached.", one time in 24 hours for each bot.
- Quiet hours delay no run and no PROBLEM_REPORT (PRB-040).

### 3.3 What the plan says differently

PRB-006 says that a problem that comes back "goes to the thread of the first run as a new entry". The entries of a thread are a sequence
that only its runner writes (K12 Section 7.3), and the run is gone. So the trigger names that thread, and the hub writes nothing into it.

PRB-002 names three kinds. This text has eight, at the word of the operator (2026-12-26, "Add more triggers"). R-NEW-problemtexts changes PRB-002.
The temperature of PRB-002 is not one of them: the hub reads the temperature of a GPU only, and NOT-009 has a rule for a
temperature only when the readings of HWH-006 exist. It joins with that rule.

PRB-003 also names the modes Muted and Retired. The hub does not have them yet. They join these rules with MW-005.

### 3.4 The kinds

| Kind | It starts with | It ends when | The same thing (24 hours) | Exists today |
| --- | --- | --- | --- | --- |
| CHECK_DOWN | The notification Down | The check is Up or Degraded | The check | Yes |
| CERTIFICATE_EXPIRY | The certificate of a check passes a threshold of NOT-006 | The check sees a new end date | The check | Yes |
| DOMAIN_EXPIRY | The same, for the domain | The same | The check | Yes |
| APPLICATION_FAILED | An install or update job failed | A later job of the application on this device succeeds, the application is removed, or 24 hours pass | The device and the application | Yes |
| DEVICE_OFFLINE | Device offline of NOT-010: 5 minutes with no batch | Batches come again | The device | No: PB9 |
| DISK_ALERT | A rule of NOT-009 fires: 90 percent of a mount for 5 minutes, by default | The rule clears: 85 percent | The device and the mount | No: PB10 |
| MEMORY_ALERT | The same: 85 percent | 80 percent | The device | No: PB10 |
| CPU_ALERT | The same: 80 percent | 75 percent | The device | No: PB10 |

- The 3 minutes come after the notification (PRB-004). So an agent looks at an offline device after about 8 minutes of silence, and at a full disk after about 8 minutes above the
  value.
- While a device is offline, NOT-010 holds the Down notifications of its checks, so these open no problem of their own. A check of that device can go Down before
  the 5 minutes end. When a run already looked at that open problem in the last 24 hours, DEVICE_OFFLINE of the device is the same thing.
- A certificate or a domain that passes its next threshold while its problem is open sends its notification as today, and starts nothing.
- A certificate that Anima keeps for a route has no check and its warning names no device (`notifications::warn_expiring`), so it starts nothing.
- `ApplicationFailed` holds the name of the machine only. PB3 adds the ID of the device to it.
- A Write API key can start a failed install, and so cause a run on a device that the bot watches. `dailyRuns` limits it.
- NOT-009 and NOT-010 are approved (R-499) and have no contract text. PB9 and PB10 write their own texts for the notifications, the rules and the
  tables, each with its own ruling. NOT-009 gives no alert when a device sends less than 80 percent of the points, so a device with no disk reading gives no DISK_ALERT.

## 4. The prompt

The hub composes the prompt in this order (THR-263, THR-269):

1. The instructions of the bot.
2. Fixed text of the hub: what started the run, that the run cannot reach a device, and the form of Section 5.
3. The brief of each device with a problem of the run, at most 5 devices, in one fence with one random mark. Each other device has one line in the fence.
   Each row has a label that is unique in the prompt: `P1` a problem (its kind, its check, mount or application, the value or the days or the reason code, never a line of a log), `K1` the disk, `M1` a metric, `O1` another problem, `D1` a device that depends on
   it, `C1` a change, `E1` an event.

`problem_brief::for_agent` cannot make this: it takes one brief and gives no labels. PB3 adds a function that gives the rows of some briefs and one that puts
all rows in one fence. The hub removes rows from the end of the longest section until the text in the fence is below the 65,536 characters of
`text-fence` and the prompt below 128 KiB. Only then does it give the labels, so each label is of a row that the agent got. It says in the gaps what it
removed, and never cuts the instructions. It stores the labels and rows with the trigger before the start.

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
- A cause with no fact that has a row gives `causeIsGuess`.
- A block that the hub refuses, or no block, gives `reportState: MISSING`. The hub does not ask the agent again (PRB-018).
- The client and the command show a text of a report as plain text: no Markdown, no link and no picture.

The report is the word of an agent that read text of a broken device. It can be wrong, or an attacker can shape it. No code may use a report
to start or to approve an action.

### 5.1 The end of a run

One transaction frees the bot, writes the report and puts the second message in the queue. The settle after a restart of the hub uses the same transaction, so no
run stays WORKING.

| End | Report | Second message |
| --- | --- | --- |
| Succeeded, with a block that the hub accepts | READY | Yes |
| Succeeded with no such block, failed, lost, or out of time | MISSING | Yes |
| A person or a key stopped it (`stopBot`) | MISSING | No |
| The runner refused the start | None: it was no run. The trigger waits again | No |

The hub must keep who ended the run: today its end holds only "refused" and "succeeded".

## 6. The second message

`PROBLEM_REPORT` goes one time to each channel that the notifications of its problems use at the end of the run: the channels of the check, the
channels of the rule for an alert, and the channels that are on by default for the other kinds. When there is none, it goes to the channels that are on by default, because the three first
rules of NOT-009 have no channel. The hub words it (`has_own_words`): the default template
of Down would announce a second Down. A run by hand sends none.

| State | Text |
| --- | --- |
| READY, `sure` or `probable` | "<device>: <summary>", then "This is probable, not sure." for `probable`, or "This is a guess." for `causeIsGuess` |
| READY, `not_known` | "<device>: the agent did not find the cause." |
| MISSING | "<device>: the agent gave no report." |
| The daily limit | The sentence of Section 3.2 |

`<device>` is the device of the first problem, and "and 3 more" when there are others. A push follows MOB-070: outside its sealed part it holds only the
version, the kind, the opaque ID of the thread (of the device, when no run started), a tag and fixed words.

## 7. K2, range 1100–1119 of `fleet/bots`

The next free migration of the range:

- `bots.bots`: `project_id` and `repository_id` can be null, and are null exactly when `problem_kinds` is not empty. New: `problem_kinds text[] not null
  default '{}'` of (`check_down`, `certificate_expiry`, `domain_expiry`, `application_failed`; PB9 and PB10 add theirs), `problem_groups text[] not null default '{}'`, `problem_daily_runs int null` (1 to 100, set exactly with a kind). A check
  holds the rule of Section 2. `bots_trigger` also permits a kind.
- `problem_devices` (`bot_id` fk cascade, `device_id` fk `devices.devices` cascade, `selected boolean`, `confirmed boolean`, pk of both): the devices selected by
  ID, and those of the last confirmation.
- `problem_starts` (`id uuid pk`, `kind`, `subject text null` (1 to 4096 characters: the mount or the application), `check_id null` and `device_id null` fk set null, `started_at`, `ended_at null`, `given_at null`, set when the round is done with
  it). At most one open row for each kind, device, check and subject (a unique index with `nulls not distinct`). The deletion of a check or device sets `ended_at` in the same transaction. The hub deletes an ended row after 30
  days when no `trigger_problems` names it.
- `triggers`: `kind` also takes `problem`. New: `look_at uuid null` (only for `manual`) and `brief_rows jsonb null` (label, section and text of each row).
- `trigger_problems` (`trigger_id` fk cascade, `problem_id` fk `problem_starts`, `ready_at`, pk of both). The end of a problem is read from `problem_starts`.
- `reports` (`trigger_id` pk fk cascade, `at`, `sure null`, `body jsonb null`): both null for MISSING.
- `brief_rows` and `reports` hold text of devices and of an agent, so the diagnosis file and each log leave them out (LOG-007).

`notifications.outbox` and `notifications.deliveries` also take the kind `problem_report`.

## 8. K3

- `notifications` owns no table of `bots`. It gives a port, `Problems` (opened, ended), that the wiring fills with `bots::problems`, and does not import `bots`.
  `checks` and `devices` call the same port for a pause and a deletion, and `jobs` for the end of an application problem.
- `bots` gets the edges `checks`, `devices`, `metrics` and `events` for the facts of the brief, read only; `maintenance` for "in maintenance now";
  `notifications` to queue PROBLEM_REPORT; and the crate `problem-brief`. PB3 must check that the graph of K3 has no cycle with the port.
- The brief reads the audit log of one device from the store, so it does not have the limit of 15 pages that `anima problem brief` has.

## 9. K12

No message and no member changes. The hub starts a problem run only with `egress` `restricted` (Section 1). `workspace` and `git` are absent for a bot with no repository, and the run gets an empty workspace
(Section 5.4). `limits.seconds` is 900 for a problem run. Section 5.4 gets this sentence: "Both are absent also for a bot with `problems`."

## 10. The audit log

| Action | `change` holds | `change` never holds |
| --- | --- | --- |
| `bot.make`, `bot.change` | also the kinds, the device IDs, the groups and `dailyRuns` | the instructions |
| `bot.trigger` | also the IDs of the checks and devices, at most 50, and the count | a name, a message of a check |
| `bot.report` (new, by the hub) | the thread, the state, `sure`, the count of facts with a row | any text of the report |

## 11. Older applications

`Bot.projectId` and `Bot.repositoryId` can be null. A released `anima` or application expects a value. Its list of bots fails when the hub has one
bot with `problems`, and works again when that bot is deleted. PB3 must first make each reader accept null, and also the new values of
`BotTriggerKind`, `BotReason` and `NotificationKind`. That release must be out before a hub lets a person make such a bot. `anima` must say "Update anima" for it.

## 12. Commands (CMD-030)

| Function | `anima` | MCP |
| --- | --- | --- |
| Make or change | `anima code bot make --problem check-down,certificate-expiry --watch-device <DEVICE>... --watch-group <NAME>... --daily-runs 10` (`--device` is the place of a run today) | `anima_bot_make`, `anima_bot_change` |
| Turn on | None: `anima code bot confirm` says to open the application (Section 2) | None |
| Try it now | None: `anima code bot run` says to open the application | None, as today |
| The runs and reports | `anima problem runs [DEVICE]` | `anima_problem_runs` |

## 13. Tests that PB3 must have

- The clock is a parameter: a problem of 2 minutes 59 seconds starts nothing; two problems in 3 minutes start one run; a restart in the wait loses nothing.
- Each kind starts, ends and repeats as Section 3.4 says, also a certificate that is renewed in the wait and an update that succeeds in the wait.
- 100 checks go Down at once: one run starts.
- A check that goes Down and Up for 24 hours starts one run.
- The report parser gets hostile blocks: two blocks, 1 MiB, an unknown row, a control character, a secret, a link, a Markdown picture.
- A brief with a report block in a check message: the hub uses only the block of the final message.
- A problem that joins 5 seconds before the active run ends does not start a run before its own 3 minutes.
- A check is deleted, or paused, in the wait; the device leaves the group; the bot is paused; maintenance starts: no run starts.
- The hub stops in each step of the end of a run: one report and one message.
- A one-click hub refuses the bot. `egress` `unknown` starts nothing.
- An API key, a declared agent and the token of the command line cannot confirm, resume or run. No audit entry, log line or error holds a text of a report.
