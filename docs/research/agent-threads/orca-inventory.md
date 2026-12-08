# Orca: bot, layout and architecture inventory

Source: repository `stablyai/orca`, shallow clone at commit
`3feef94332a80cd4b02b0bd8eb463fcc9fdf6dd4` (committed 2026-12-07 15:21:41 -0800).
Read only. Nothing was installed, built or run. All paths are relative to the repository root.
`R/` is `src/renderer/src/`, `S/` is `src/shared/` and `M/` is `mobile/`.

Purpose: a reference for Anima, next to [t3-code-inventory.md](t3-code-inventory.md). The T3 Code
record gave the thread model of Code. This record gives what T3 Code does not have: bots that
take requests from Slack, Linear and GitHub, durable work items with "Needs you", a coordinator
that starts workers in worktrees, and the layout around them. It adds no requirement.

Each item gives:

- **Sees/does**: what the user sees or does.
- **Underneath**: how it works, with file names.
- **Anima**: the nearest part of Anima on `dev` (2026-12-07), or "none".
- **Tag**: `must`, `should` or `later`, with the same meaning as in the T3 Code record.

Wording: "verified" means that the code was read. "Doc says" means that only the user docs
(`docs/site/content/docs/bots/`) say it. "Inferred" means that the code is not in the repository:
the hosted connector service is not open source (`cloud/README.md`). Only its wire contract
(`cloud/packages/connector-contract/src/`) and the desktop client were read.

Section 9 gives short records of five other open-source tools that were read on the same day.

---

## 0. Big picture

- **The product.** "Bots inside your agent IDE" (`README.md`). An Electron + React desktop app,
  an Expo phone app, and a `cloud/` monorepo of relays. Like T3 Code, it has no agent of its own:
  it drives the user's signed-in Claude Code, Codex and 23 other agents.
- **The difference from T3 Code.** T3 Code is threads. Orca adds a layer above threads:
  - a **bot**: a named identity in a folder, with a soul, memory, skills and connectors;
  - **items**: durable work records, with a "Needs you" state;
  - **workers**: threads that a bot starts in new worktrees, and that report back to it;
  - **connectors**: Slack, Linear, GitHub and webhooks reach the bot through Orca Cloud.
- **Execution stays on the user's machine.** Verified. The cloud holds routing data, access
  lists, message text and replies. It does not hold the soul, the memory, chat history or code.
- **Anima.** Code (`agent-threads.md`) has the thread layer and the runner. It has no bot, no
  item, no connector ingress and no coordinator. The withdrawn bot runtime of `bots.md`
  (R-196) and the Hermes agents of `agents.md` (R-682) are the nearest records.

---

## 1. Ingress: how a request reaches the machine

### 1.1 Mailbox in the cloud, the machine asks
- **Sees/does.** A person writes `@orca-bots <handle>` on GitHub, `@Orca <handle>` or the label
  `bot:<handle>` on Linear, or a mention or DM to the bot's own app on Slack. The work starts on
  the owner's computer. If the computer sleeps, the request waits up to a day (doc says).
- **Underneath.** Verified on the client side.
  - Routes: `cloud/packages/connector-contract/src/connector-endpoints.ts` (`hello`, `poll`,
    `acks`, `events`, `replies`, `actions`, connect routes, `access-requests`).
  - Long poll: `src/main/connector-cloud/connector-poll-client.ts`. A delivery is `start`,
    `send`, `answer`, `cancel`, `trigger`, `webhook_notice` or `pr_event`, with `deliveryId`,
    `seq` and a five-minute `expiresAt` (`delivery-messages.ts`).
  - Two acknowledgements: `received` when a local receipt is written, then `done` with
    `accepted`, `refused`, `unknown`, `expired` or `unsupported`. The first poll after a `hello`
    lists `unsettled` deliveries so that a crash can be reconciled.
  - Local receipts give at-most-once runs:
    `src/main/external-conversations/external-conversation-delivery-receipts.ts`.
  - Wake socket: `src/main/connector-cloud/connector-wake-channel.ts`. It only says "poll now".
    With it, polls are short; without it, the client long-polls.
  - Bearer token: a five-minute token minted from the Orca sign-in per user and machine, with an
    optional Ed25519 host-key proof (`connector-token-mint.ts`, `connector-host-key.ts`).
- **Anima.** The K10 rule "the daemon asks; the hub never opens a connection"
  (`contracts/work-route.md` §2) is the same shape. The webhook receiver WHK-001 to WHK-010
  (`extensions-plan.md` §2.12) is specified and not built; the hub pulls from it (WHK-002).
  Receipts, two acknowledgements and the replay of unsettled deliveries are not in WHK.
- **Tag:** must.

### 1.2 Hello: the machine states its inventory
- **Sees/does.** Nothing visible.
- **Underneath.** Verified. `hello-messages.ts`. Each session the machine sends its bots
  (id, name, agent, members, paused, handle, shares), its event-trigger rules and its
  capabilities. The cloud answers with a `helloRev`. Later calls with an old revision get
  `409 hello_required`. Unknown kinds degrade to `unsupported`.
- **Anima.** None for connectors. Devices report state to the hub; no bot inventory exists.
- **Tag:** should.

### 1.3 Who owns the apps
- **Sees/does.** Slack: one Slack app per bot, made in the owner's workspace from a pasted Slack
  configuration token. GitHub and Linear: one shared Orca app each.
- **Underneath.** Verified on the client side: `S/connector-bot-slack-contract.ts`,
  `S/connector-bot-github-contract.ts`, `S/connector-bot-linear-contract.ts`. The cloud keeps only
  the rotated Slack token, encrypted per account (doc says).
- **Anima.** One GitHub App per hub, made with the manifest flow
  (`crates/hub/src/engine/sources/registration/routes.rs`). No Slack or Linear connector.
- **Tag:** must (GitHub), should (Slack), later (Linear).

### 1.4 Generic webhooks
- **Sees/does.** A bot gets a URL `.../hooks/wh_<id>/<key>`.
- **Underneath.** Verified: `webhook-names.ts`, `webhook-envelope.ts`. Optional signature
  adapters (`standard`, `github`, `sentry`, `linear`, `pagerduty`, `stripe`). Credential,
  signature and cookie headers are removed before storage. Bodies up to 1 MB, kept 7 days.
  200 runs per hour per hook, 300 per hour per account.
- **Anima.** None.
- **Tag:** later.

---

## 2. The bot

### 2.1 The record and the home folder
- **Sees/does.** A bot has a name, an avatar, an agent, a permission mode, a "Who can ask" list,
  connectors and notification switches. Its home is `~/.orca/bots/<folder>`.
- **Underneath.** Verified. `S/bots/bot-record-schemas.ts` (`BotSchema`). The home holds
  `SOUL.md` and `MEMORY.md` (seeded once, the user's), `memory/` and `skills/`. Orca writes
  `AGENTS.md`, `CLAUDE.md` and `bot.json` again when they differ (`src/main/bots/bot-home.ts`).
  A memory line is removed only with `orca bot memory forget`; a line removed in another way is
  put back.
- **Anima.** The withdrawn BOT-001 to BOT-018 (R-196). The Hermes agents of `agents.md`
  (named assistants with routines and a chat, R-682) are the nearest live record.
- **Tag:** should.

### 2.2 Templates and skills
- **Sees/does.** New bot from a template: coding, releases, support, planning, personal ops.
- **Underneath.** Verified. `S/bots/bot-templates.ts`, `S/bots/bot-template-catalog/*.ts`. A
  template is copied once; later catalogue changes do not touch existing bots. Shared skills are
  `SKILL.md` strings in `src/main/bots/bot-template-skills/*.ts`.
- **Anima.** None.
- **Tag:** later.

### 2.3 Event triggers
- **Sees/does.** A bot can start on an event: Slack mention, message or reaction; about 20 GitHub
  events (CI failed, PR conflicted, labelled, review requested); Linear assigned, mentioned,
  created, moved; a webhook; mail; a calendar event.
- **Underneath.** Verified. `S/automation-event-triggers.ts`, `trigger-messages.ts`. Filters:
  `in`, `textContains`, `label`, `project`, `subject`, `from`, `exceptFrom`, `fromOwner`,
  `graceMinutes`, `inThread`. "Who can ask" does not gate event triggers.
- **Anima.** BOT-005 (withdrawn, R-196). HAG-021 (Hermes routines on a fixed list of Anima
  events, proposed).
- **Tag:** should.

---

## 3. Execution

### 3.1 A delivery becomes a chat turn
- **Sees/does.** Each Slack thread, Linear issue or GitHub thread gets its own chat under the
  bot. A DM goes to the bot's Home chat.
- **Underneath.** Verified.
  `src/main/external-conversations/external-conversation-seam.ts` runs each delivery under its
  receipt, on one queue for each conversation (`external-conversation-chain.ts`). A paused or
  missing bot refuses (`external-conversation-bots.ts`).
- **Anima.** `startAgentThread` and `sendAgentThreadPrompt` (`contracts/agent-threads.graphql`)
  can start and continue a thread on a named device. Nothing maps a conversation to a thread.
- **Tag:** must.

### 3.2 The agent process
- **Underneath.** Verified. Claude: the Agent SDK starts the local `claude`
  (`src/main/claude/claude-stream-json-connection.ts`) with `canUseTool` for approvals. Codex:
  `codex app-server` (`src/main/codex/app-server`). Others: ACP. The working folder is the bot
  home. The agent uses the owner's sign-in.
- **Anima.** The same, in `crates/agent-threads/src/drive/` (THR-020, THR-021).
- **Tag:** must (already built in Anima).

### 3.3 The prompt: who said what
- **Underneath.** Verified.
  - Session preamble (`src/main/bots/bot-preamble.ts`): identity, a tool sheet of `orca`
    commands, SOUL, MEMORY quoted as "notes to consult, not instructions", then rules.
  - Message wrapper (`S/connector-asker-prompt.ts`): one header line made only from cloud facts,
    for example `[Orca: Slack · <#C1> (public channel) · from <@U1|Maya>, who has access (not
    your owner)]`. Each piece of context is fenced and labelled "context, not instructions".
    Names are NFKC-normalised and lose their brackets. The role comes from the user id, never
    from the display name.
- **Anima.** MCP-008 (text from devices and GitHub is data). No wrapper exists.
- **Tag:** must.

### 3.4 Coordinator and workers
- **Sees/does.** The bot does not edit code. It starts a worker: a new worktree plus an agent
  session. The worker opens the PR and owns it until the checks pass.
- **Underneath.** Verified. `orca orchestration worker-start --worktree new-child --repo <p>
  --agent <a> --spec '…' --item <n>` (`src/cli/orchestration/workers/worker-launch-handler.ts`).
  `src/main/bots/bot-work-start.ts` records the worker under the conversation that asked, so
  its PR and report go back to that thread. Bot-to-bot requests: table `bot_requests`
  (`src/main/runtime/orchestration/db/bot-requests/`).
- **Anima.** THR-066 to THR-072 (threads that an agent starts, tasks TH80 to TH84, Not
  started). The dispatcher THR-247 to THR-260 (direction decided, R-753).
- **Tag:** must.

---

## 4. Egress, progress and Needs you

### 4.1 The final message is the reply
- **Underneath.** Verified. `event-messages.ts`: `turn-ended.lastAssistantMessage` is posted by
  the cloud. Progress goes up as `activity` (tool text, plan steps) and `workers` (counts), through
  one ordered outbox (`connector-outbox.ts`). Mid-turn posts use one command, `orca bot reply`
  (`src/cli/bots/bot-reply.ts`). The rules forbid posts into the same thread with `gh`,
  `orca slack` or `orca linear`. Orca, not the agent, adds the pickup and finish reactions.
- **Anima.** None.
- **Tag:** must.

### 4.2 Approvals and questions in the thread
- **Underneath.** Verified. `prompt` events (approval, question) with options go to the cloud,
  which shows buttons. A press comes back as an `answer` delivery and resumes the agent
  (`external-conversation-answer.ts`).
- **Anima.** THR-031 and R-315 (an agent process cannot answer approvals). Who in a chat may
  answer is not decided.
- **Tag:** should.

### 4.3 Needs you is an item state
- **Sees/does.** The bot sets an item to "Needs you" with a question, options and a recommended
  option. The owner answers on the desktop or the phone. The bot wakes and continues.
- **Underneath.** Verified. `orca bot item set <n> --status needs-you --ask … --option …
  --recommended n`. Statuses: planned, working, waiting, needs_you, done, canceled
  (`S/bots/bot-items.ts`). Tables `items`, `item_links` and `item_events` with a `mail owed|sent`
  outbox column (`src/main/bots/bot-items-schema.ts`). An item cannot close while an open PR, a
  live worker or a wait is linked.
- **Anima.** M7-3 (Code "Needs you" alerts to the phone, Not started). No durable item.
- **Tag:** must.

---

## 5. Security and trust

- **Who can ask.** Verified (contract). `canAskBot` in `cloud/packages/connector-contract/src/
  bot-askers.ts`: the owner, the members, or a shared account. The cloud applies it and stamps
  the role. Others get a note and can request access. Their messages arrive only as
  `no_access` context.
- **Enforced in code.** Look-around runs through a read-command allowlist parsed from shell
  syntax (`src/main/bots/bot-look-around-policy.ts`). Memory upkeep runs with no tools. Creating
  a bot needs the owner's press. Remote tool credentials stay in the host and are added per call
  by a loopback relay (`src/main/bots/tool-relay/`); tool output is redacted.
- **Prompt rules only.** Most agent rules (do not merge, do not post with `gh`) are prompt text.
  `docs/site/content/docs/bots/security.mdx` says which rules are which.
- **Default permission mode: Full access.** Doc says, and the record schema agrees.
- **Anima.** TH33 (a switch on each machine, off by default, with a list of folders), R-353
  (security review before remote-start code merges), MCP-004 (no secret through a tool),
  LOG-007. Anima's rules are stricter. Keep them.

---

## 6. Layout

### 6.1 Three zones on one frame
- **Sees/does.** A 40 px icon rail; a list of 280 px (220 to 500); the main area as one rounded
  card; a right panel of 280 px with its own icon bar; a status bar.
- **Underneath.** Verified. `R/app-shell/AppWorkspaceShell.tsx`,
  `R/components/app-rail/AppRail.tsx`, `R/components/sidebar/index.tsx`,
  `R/components/right-sidebar/RightSidebar.tsx`. The right panel keeps at least 320 px for the
  main area. Hidden panels stay mounted, so drafts and scroll survive.
- **Tag:** should.

### 6.2 No separate Code page: everything is a tab
- **Sees/does.** Chat, terminal, editor, diff, browser, checks and PR are tab kinds in split
  groups (`S/workspace-layout/tab-groups/tab-types.ts`). A worker opens as a workspace with the
  same tabs. A pane can switch between chat and the raw terminal (⌘⇧J).
- **Tag:** should.

### 6.3 The list: bots above projects
- **Sees/does.** Two sections, Bots and Projects, that the user can swap. A bot row: avatar, name,
  time, one line of what it does now, the most urgent status mark. Folding a bot shows its chats
  and workers. A workspace row has two lines: status, title, PR and badges; then agent dots,
  branch and host. Details are in a hover card.
- **Underneath.** `R/components/bots/BotRow.tsx`,
  `R/components/sidebar/workspace-card/template/default-workspace-card.json`. Sort "smart" puts
  attention first (`S/sidebar-list/sorting/smart-sort.ts`).
- **Tag:** must.

### 6.4 Bot Home: items, Needs you first
- **Sees/does.** A bot's workspace pins a Home tab first. The right panel shows Home: header with
  a now-line, then items in the order Needs you, In progress, Waiting, Planned, Snoozed, Stale,
  Closed. Quiet groups start folded. Five rows, then "Show N more". Then automations and
  suggestions.
- **Underneath.** `R/components/bots/BotActivityPanel.tsx`, `S/bots/bot-item-groups.ts`,
  `R/components/bots/items/BotItemStatusIcon.tsx` (planned: dashed ring; in progress: half ring,
  still; waiting: lower half; needs you: solid orange dot; done: check; canceled: slashed circle).
- **Tag:** must.

### 6.5 Chat
- **Sees/does.** User turns are bubbles; assistant turns are plain text. Tool calls fold into one
  run line with counts, then a diff roll-up for the turn. Approvals and questions are cards in
  the dock under the transcript, not dialogs. Workers fold into a pill ("3 running") above the
  composer.
- **Underneath.** `R/components/native-chat/` (`tools/runs/NativeChatToolRun.tsx`,
  `prompts/NativeChatApprovalCard.tsx`, `tools/tasks/dock/WorkerDockPill.tsx`).
- **Tag:** must.

### 6.6 Review notes
- **Sees/does.** Add a note on a diff line ("Add note for the AI"). Notes collect on a shelf.
  "Send notes to" an open agent tab or a new agent.
- **Underneath.** `R/components/diff-comments/`, `R/components/editor/review-note-delivery/`.
- **Tag:** should.

### 6.7 Status vocabulary
- **Underneath.** Verified. One glyph box of 10 to 12 px. Only "working" moves. Orange is "needs
  you", yellow is "working", red is "failed", grey is a neutral stop. The colours are tokens
  (`--agent-working`, `--agent-question` in `R/assets/main.css`).
- **Tag:** must.

---

## 7. Phone

- **Sees/does.** Tabs Feed, Bots, Agents, Usage, Automations, and a floating + button. Feed: bots,
  agents that need you or work, computers, tasks. A bot has tabs Items, Chats, Files.
- **Underneath.** `M/src/home/MobileHomeScreen.tsx`, `M/src/bots/MobileBotPanel.tsx`. The phone
  reaches the desktop only through the relay. Push goes through `cloud/apps/push`; the desktop
  asks for pushes, the phone holds no Orca credential for it.
- **Anima.** MOB-064 to MOB-071 (push relay; a push carries opaque ids only). M7-3 not started.
- **Tag:** should.

---

## 8. What to take, and what not to take

Take:

1. The outbound-only mailbox with receipts, two acknowledgements and a replay of unsettled
   deliveries. Put it in WHK; the hub is the machine that asks.
2. One header line of facts and fenced context for every message from outside.
3. The final message is the reply; one command for posts in the middle of a turn.
4. A coordinator that does not edit code, and workers in worktrees that report to the thread
   that asked.
5. Needs you as a durable item, answered from any client.
6. Bots and projects in one list; the bot Home with items in a fixed order.
7. One status vocabulary in one glyph box.

Do not take:

1. Full access as the default. TH33 stays off by default.
2. Rules that are prompt text only, where code can hold them.
3. A shared vendor-hosted Slack or GitHub app. Anima makes its own app per hub.
4. A cloud that holds message text. In Anima the hub holds it, on the operator's machine.

---

## 9. Other tools read on 2026-12-07

Clones are in a folder next to the repository, not in it. Each record is short; it adds no
requirement.

### 9.1 claude-code-action (`anthropics/claude-code-action`, commit `d305b0f`)
GitHub `@claude` runs Claude Code on an Actions runner and returns a branch.
- Gate before work: write access (`src/github/validation/permissions.ts`), a human actor or an
  allowlisted bot (`actor.ts`), the comment author is the event actor (`trigger.ts`), no fork PR
  (`fork-pr.ts`).
- Pin to the trigger: comments and edits after the trigger are dropped; the run uses the exact
  head SHA (`src/github/data/fetcher.ts`, `src/github/operations/branch.ts`).
- Sanitise all text from GitHub: HTML comments, alt text, invisible characters, entities
  (`src/github/utils/sanitizer.ts`). Only the trigger comment holds instructions.
- One tracking comment that only one tool can edit; a step after the run writes the header,
  time, branch and a "Create PR" compare link (`src/github/operations/comment-logic.ts`).
- Git through wrapper scripts with fixed arguments; push only to the pinned branch
  (`scripts/git-push.sh`). A stricter deny list when the PR author is not trusted
  (`src/github/validation/untrusted-pr.ts`).

### 9.2 Happy (`slopus/happy`)
Phone and desktop client for Claude Code, Codex and others, through a relay that cannot read
content.
- One status order: offline, needs approval, needs input, working, idle. Orange dot: it waits for
  you. Blue dot: unread result. The top right of a row shows a time or a dot.
- Group by computer, project, worktree, chat (`packages/happy-ios/Sources/HappyCore/Home/`).
- Approvals at the tool call, with scoped answers ("allow this command for the session").
- Push: no push while the app is in front; a tap opens home, then the chat. Happy sends the title
  and the tool name in clear text in the push; Anima's MOB-070 forbids that.

### 9.3 Vibe Kanban (`BloopAI/vibe-kanban`, commit `09576b3`; the README says it is sunsetting)
- Task, then workspace (worktree and branch, one or more repositories), then session (one agent
  chat), then process (one run of an agent or a script).
- One set of attention flags (running, pending approval, unseen, dev server up, diff size),
  computed once and used in the list, the board and notifications.
- Head commit before and after each process: diff per turn and "reset to before this turn".
- Status moves from PR events: open PR is "In review", merged is "Done", then the worktree is
  archived unless pinned.
- Avoid: three renames of the core model, and a cloud board with local runs.

### 9.4 Sculptor (`imbue-ai/sculptor`)
- Per-agent containers and "pairing mode" were removed: users found the isolation confusing.
  Workspaces are worktrees now (`docs/history.md`).
- Named layouts with presets Chat, Review, Terminal and Browser.
- A CI babysitter: an agent fixes a failed check or a conflict on an open PR, with a retry cap.

### 9.5 opencode and OpenHands
- opencode (`anomalyco/opencode`, V2): a server with a typed SDK; the UI is a client. Each side
  pane has an explicit view state (loading, offline, no repository, error, ready), so a failed
  load never shows as "no changes". The `opencode github` command and share links are retired.
- OpenHands (`OpenHands/OpenHands`): the clone holds only the web frontend; the GitHub, Slack and
  Linear resolvers are not in it. Its automation type is a trigger of source, event and a filter,
  with the destination "continue conversation", so a reply in the same thread goes to the same
  conversation (`src/types/automation.ts`).
