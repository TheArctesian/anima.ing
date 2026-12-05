# Record: research pass for AI coding sessions (XP-11), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-11 AI coding sessions: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.12; work item [XP-11](../../work-items/extensions/XP-11.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.12 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes.
This record is the research pass for AI coding sessions. It examines the local files of the sources that Section 4.12
names: Claude Code, Codex and the ChatGPT data export. It also examines four open-source usage counters. The plan does
not name Gemini CLI, so this pass did not read it. Section 4.12.1 is withdrawn (R-196, amended by R-389); this pass
does not cover it. The records in `docs/research/agent-threads/` own the facts about how Anima drives the two programs, for example [th10-driving-claude-code-and-codex.md](../agent-threads/th10-driving-claude-code-and-codex.md).

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan Section 4.12, 4.12.0 and work item XP-11 | [extensions-plan.md](../../plans/extensions-plan.md), [XP-11](../../work-items/extensions/XP-11.md) | 2026-12-05 | AIS-001 to AIS-026, the source table, tasks AU-1 to AU-11 |
| 2 | Claude Code, "Explore the .claude directory" | https://code.claude.com/docs/en/claude-directory | 2026-12-05 | Transcript paths, sub-agent paths, retention, `stats-cache.json`, plain text storage |
| 3 | Claude Code, "Settings files and precedence" | https://code.claude.com/docs/en/settings | 2026-12-05 | `CLAUDE_CONFIG_DIR` moves the session history |
| 4 | Claude Code, "Monitoring usage" (first part of the page) | https://code.claude.com/docs/en/monitoring-usage | 2026-12-05 | OpenTelemetry metrics, attributes, opt-in |
| 5 | Claude Code, "Customize your status line" | https://code.claude.com/docs/en/statusline | 2026-12-05 | The JSON input: `rate_limits`, `workspace.repo`, `transcript_path` |
| 6 | Codex, "Advanced configuration" (the old address redirects here) | https://learn.chatgpt.com/docs/config-file/config-advanced | 2026-12-05 | `CODEX_HOME`, `history.jsonl`, OpenTelemetry |
| 7 | Codex repository, licence file and `docs/` (API) | https://github.com/openai/codex | 2026-12-05 | SPDX identifier; the docs folder holds only pointers to No. 6 |
| 8 | OpenAI Help, export of ChatGPT history | https://help.openai.com/en/articles/7260999-how-do-i-export-my-chatgpt-history-and-data | 2026-12-05 | Steps, contents of the archive, excluded workspaces |
| 9 | ccusage repository, licence file and README (API) | https://github.com/ccusage/ccusage | 2026-12-05 | SPDX identifier and title, sources, features, telemetry |
| 10 | ccusage guides for Claude Code, Codex and environment variables (API) | https://github.com/ccusage/ccusage/tree/main/docs/guide | 2026-12-05 | Folders read, Codex token events, forked threads |
| 11 | Claude Code Usage Monitor repository, licence file and README (API) | https://github.com/Maciek-roboblog/Claude-Code-Usage-Monitor | 2026-12-05 | SPDX identifier and title, status line input, provenance labels |
| 12 | Sniffly repository, licence file and README (API) | https://github.com/chiphuyen/sniffly | 2026-12-05 | SPDX identifier and title, privacy, sharing |
| 13 | Tokscale repository, licence file and README (API) | https://github.com/junhoyeo/tokscale | 2026-12-05 | SPDX identifier and title, folders, worktree merge, quota calls, leaderboard |

## 3. Facts

### 3.1 Claude Code (No. 2 to No. 5)

- The transcript of a session is `~/.claude/projects/<project>/<session>.jsonl`. It holds messages, tool calls and tool results. It also holds the system prompt, the tool definitions and the request parameters.
- Sub-agent transcripts are in `projects/<project>/<session>/subagents/`, in the same format. Claude Code removes them with the parent transcript.
- Claude Code can set a transcript aside as `<session>.orphaned-<timestamp>-<suffix>.jsonl` or `<session>.jsonl.superseded-<timestamp>`.
- Claude Code deletes these files when they are older than `cleanupPeriodDays`. The default is 30 days, and the minimum is 1.
- `history.jsonl` holds the typed prompts with the time and the project path. `stats-cache.json` holds aggregated token counts and cost estimate counts for `/usage`. Claude Code keeps both until the user deletes them.
- The files are plain text. The page says that file permissions are their only protection. A value that a tool prints goes into the transcript.
- `CLAUDE_CONFIG_DIR` moves each `~/.claude` path, the session history included. `CLAUDE_CODE_SKIP_PROMPT_HISTORY` stops the transcripts and the prompt history.
- OpenTelemetry is off until `CLAUDE_CODE_ENABLE_TELEMETRY=1`. Metrics include `claude_code.session.count`, `claude_code.token.usage` (input, output, cacheRead, cacheCreation) and a cost estimate metric. Attributes include `session.id`, `model`, `user.account_uuid`, `organization.id` and `user.email`. Prompt text is redacted unless `OTEL_LOG_USER_PROMPTS=1`.
- A status line command gets JSON on standard input. The JSON holds `session_id`, `transcript_path`, `workspace.repo.host`, `workspace.repo.owner` and `workspace.repo.name` (from the `origin` remote), and `workspace.git_worktree`.
- The same JSON holds `rate_limits.five_hour` and `rate_limits.seven_day`, each with `used_percentage` and `resets_at`. It is present only for claude.ai Pro, Max and Ultra subscribers, after the first API response.

### 3.2 Codex (No. 6 and No. 7)

- `CODEX_HOME` holds the local state of Codex. Its default is `~/.codex`.
- Codex writes `~/.codex/history.jsonl`. `[history] persistence = "none"` turns it off, and `history.max_bytes` limits its size.
- OpenTelemetry export is off by default; `[otel]` turns it on. Events include `codex.conversation_starts`, `codex.api_request`, `codex.user_prompt`, `codex.tool_decision` and `codex.tool_result`. `codex.user_prompt` records only the prompt length by default.
- The page read does not describe the rollout files. The record [th10-driving-claude-code-and-codex.md](../agent-threads/th10-driving-claude-code-and-codex.md) saw `~/.codex/sessions/<year>/<month>/<day>/rollout-<time>-<thread id>.jsonl`.
- The ccusage guide (No. 10) states these facts about Codex files. They are Not verified on an OpenAI page:
  - Codex also keeps rollouts in `archived_sessions/`, and some rollouts are `.jsonl.zst` (Zstandard).
  - Codex writes `token_count` events since commit `0269096` (2025-09-06). Older rollouts have no token counts.
  - A forked thread copies the usage of its parent. A counter counts the parent usage two times unless it finds the copied part.
  - The rollouts record no cost.

### 3.3 ChatGPT data export (No. 8)

- The operator starts the export in Settings, Data controls, Export data. A message arrives when it is ready, which can take up to 7 days.
- The link of a settings export expires 24 hours after the message arrives.
- The archive holds a viewer (`index.html`) and the conversations in JSON. The page does not name `conversations.json`. Older exports can hold `chat.html`.
- The export is not available for Business, Enterprise and Healthcare workspaces.

### 3.4 Usage counters (No. 9 to No. 13)

| Tool | Folders it reads | What it counts | What it sends |
| --- | --- | --- | --- |
| ccusage | Claude Code: `~/.config/claude/projects/` and `~/.claude/projects/`, or each folder of `CLAUDE_CONFIG_DIR` (a comma list). Codex: `sessions/` and `archived_sessions/` of each folder of `CODEX_HOME`. It names 20 sources in all. | Input, output, cache creation and cache read tokens by day, week, month and session; 5-hour blocks; models; a cost estimate feature (`--no-cost` hides it). | At most one usage ping each UTC day: version, OS, CPU architecture, first command name and a random installation ID. `--offline` and `DO_NOT_TRACK=1` stop it. |
| Claude Code Usage Monitor | Claude Code folders, `--data-paths` and `CLAUDE_CONFIG_DIR`. As a status line command, it keeps the `rate_limits` of Claude Code. | Tokens by session window, day and month; each number has a label: `official`, `local_estimate`, `experimental` or `unknown`. | The README calls it privacy-first. An optional local store keeps the history after the 30-day cleanup of Claude Code. |
| Sniffly | Claude Code logs (folder Not verified). | Usage statistics, error types, message history. | Nothing by default; no telemetry. A share link is optional and can include the command text. |
| Tokscale | Claude Code: `~/.claude/projects/` and `~/.claude/transcripts/`. Codex: `~/.codex/sessions/` and `~/.codex/archived_sessions/`. | Tokens by model, client, session, machine or workspace. `--merge-worktrees` joins worktrees (`<repo>/.claude/worktrees/<name>`, or a `.git` pointer file) to their repository. | `tokscale submit` sends usage to a public leaderboard. Its quota view reads the sign-in credentials of each program (a file or the macOS Keychain) and calls the quota endpoint of the vendor. |

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| ccusage | `ccusage/ccusage` (moved from `ryoppippi/ccusage`): SPDX `MIT`, title "MIT License". | Local files of each program; more than one root folder for each program. | Read `archived_sessions/` and `.jsonl.zst`. Find the copied usage of a forked Codex thread, so that it counts once (AIS-023). |
| Claude Code Usage Monitor | `Maciek-roboblog/Claude-Code-Usage-Monitor`: SPDX `MIT`, title "MIT License". | Local files, and the status line input of Claude Code. | The status line gives the limit windows of Claude Code. A label on each number tells a measured value from an estimate (compare AIS-021). |
| Sniffly | `chiphuyen/sniffly`: SPDX `MIT`, title "MIT License". | Local files; a dashboard on `localhost`. | A share is opt-in, and text is a separate choice. |
| Tokscale | `junhoyeo/tokscale`: SPDX `MIT`, title "MIT License". | Local files; quota endpoints of the vendors with the sign-in credentials of the programs. | The worktree rule for AIS-002. Its credential read is what CAP-025 and AIS-022 exclude for the daemon. |
| T3 Code | See [t3-code-inventory.md](../agent-threads/t3-code-inventory.md), which owns these facts. | That record names the use of `CLAUDE_CONFIG_DIR` and `CODEX_HOME`. | AIS-022 follows it (THR-149). |

## 5. Risks

- Claude Code deletes transcripts after 30 days by default. A device whose daemon is off for longer loses those sessions for AIS-018.
- The source glob `~/.claude/projects/*/*.jsonl` (Section 4.12) does not reach `<session>/subagents/` (AIS-003). It does match a set-aside `<session>.orphaned-...jsonl`, which can count one session two times (AIS-023).
- The Codex source `~/.codex/sessions/**/rollout-*.jsonl` does not reach `archived_sessions/` or `.jsonl.zst` files (Not verified on an OpenAI page).
- A forked Codex thread copies the usage of its parent (Not verified on an OpenAI page). A simple sum counts that usage two times.
- `CLAUDE_CONFIG_DIR` and `CODEX_HOME` move the folders. A reader with fixed paths sees no sessions.
- The transcripts are plain text and can hold secrets that a tool printed. The daemon reads them (AU-5, AIS-004).
- No page read here says that the transcript format is a stable interface. A change of a program can stop the parse.
- The `rate_limits` of the status line exist only for some subscriptions, only after the first response, and only when a status line command is set.

## 6. Open decisions

No open row of Section 7 names this extension. OD-E2 (the collector is a part of `anima-daemon`) is decided. The row about the account key, the plan and the limit windows is decided by THR-149.

Questions for the launch brief (ENG-012):

- Does the reader of AIS-018 read `<session>/subagents/` for AIS-003? Does it skip the `.orphaned-` and `.superseded-` copies?
- Does it read Codex `archived_sessions/` and `.jsonl.zst` files? How does it count a forked thread one time (AIS-023)?
- Does the daemon read `CLAUDE_CONFIG_DIR` and `CODEX_HOME`, and more than one root for each program?
- Is the status line input of Claude Code a source of the limit windows of AIS-022? It needs a command that the operator installs.
- Is OpenTelemetry export, which both programs have and which is off by default, a source of counts in place of the files?
- What does the page show for days before the oldest transcript that Claude Code kept (30 days by default)?
- Which file of the ChatGPT export holds the conversations, given that the help page does not name `conversations.json`?

## 7. Not verified

- The rule that makes the `<project>` folder name under `~/.claude/projects/`. The page gives the rule for the scratchpad folder and says that `projects/` is keyed by the repository path.
- The Codex rollout path on an OpenAI page; this record has it from TH10 and from two counters.
- The Codex facts from the ccusage guide: `archived_sessions/`, `.jsonl.zst`, the date of `token_count` events, the copied usage of a fork, no cost in the rollouts.
- The folder that Sniffly reads.
- The name of the conversations file in the ChatGPT export.
