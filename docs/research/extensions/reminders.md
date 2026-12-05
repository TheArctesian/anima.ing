# Record: research pass for Reminders and notification channels (XP-10, OD-E19), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-10 Reminders: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.11 (and Section 2.11, ENG-001); work item [XP-10](../../work-items/extensions/XP-10.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.11 and Section 7 (OD-E19) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped the extension decisions because the extensions had no research passes. This record is the pass for Reminders (XP-10) and for the delivery channels of OD-E19. It covers photon.codes, Hermes Agent of Nous Research, OpenClaw, the push services near Anima (ntfy, Apprise, UnifiedPush, Gotify, Bark), and nine message channels. For each channel it records what Anima needs to send a reminder to the operator only (REM-008, REM-009). It also records the licence of each repository that the operator's direction names (R-148: "we can directly copy thier code").

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.

## 2. What was read

Repository files (this worktree): [extensions-plan.md](../../plans/extensions-plan.md) Sections 2.11, 4.11 and 7 (OD-E19) and the E0-7 task row; [rulings.md](../../rulings.md) R-148; [design-spec.md](../../spec/design-spec.md) Section 6.8 (NOT-001 to NOT-007); [XP-10](../../work-items/extensions/XP-10.md); [bots.md](../../proposals/bots.md) and [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md) (context only); the hub files `crates/hub/src/fleet/notifications/model.rs`, `reminder.rs` and `dispatch/sender.rs`.

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Photon home page | https://photon.codes | 2026-12-05 | Product, six channels, plans (free with limits, paid), what each channel needs |
| 2 | Photon docs, overview | https://photon.codes/docs/beta/photon.md | 2026-12-05 | REST API, project key, webhooks or WebSocket for inbound |
| 3 | Photon docs, index | https://photon.codes/docs/beta/llms.txt | 2026-12-05 | Page list. First 100,000 characters only. No page on self-hosting found. |
| 4 | Photon docs, iMessage | https://photon.codes/docs/beta/get-started/imessage.md | 2026-12-05 | Shared line, pairing, the person texts first |
| 5 | Photon docs, WhatsApp | https://photon.codes/docs/beta/messaging/whatsapp.md | 2026-12-05 | Personal WhatsApp not released; WhatsApp Business separate |
| 6 | Photon docs, Telegram | https://photon.codes/docs/beta/get-started/telegram.md | 2026-12-05 | No BotFather token; Photon bot manager |
| 7 | GitHub API, photon-hq repositories | https://api.github.com/orgs/photon-hq/repos | 2026-12-05 | 102 public repositories (two pages), licences, archived and fork marks |
| 8 | GitHub API, photon-hq/spectrum-ts | https://github.com/photon-hq/spectrum-ts | 2026-12-05 | README, licence, `packages/imessage-local` README and `package.json` |
| 9 | GitHub API, photon-hq/imessage-kit | https://github.com/photon-hq/imessage-kit | 2026-12-05 | README (macOS, Full Disk Access, AppleScript), licence, archived |
| 10 | GitHub API, photon-hq/advanced-imessage-kit | https://github.com/photon-hq/advanced-imessage-kit | 2026-12-05 | README (deprecated, server URL), licence |
| 11 | GitHub API, other photon-hq licences | https://github.com/photon-hq | 2026-12-05 | Licences of `advanced-imessage-http-proxy`, `cli`, `api`, `vercel-chat-adapter-imessage`, `webhook`, `dsh-imessage` |
| 12 | GitHub API, NousResearch/hermes-agent | https://github.com/NousResearch/hermes-agent | 2026-12-05 | README, licence, `gateway/`, `plugins/platforms/`, `scripts/whatsapp-bridge/package.json` |
| 13 | GitHub API, NousResearch repositories | https://api.github.com/orgs/NousResearch/repos | 2026-12-05 | No separate gateway repository; `hermes-telegram-business` moved |
| 14 | Hermes docs, Messaging Gateway | https://hermes-agent.nousresearch.com/docs/user-guide/messaging | 2026-12-05 | Platform list, home channel |
| 15 | Hermes docs, WhatsApp | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/whatsapp | 2026-12-05 | Baileys bridge, QR link, risk note |
| 16 | Hermes docs, WhatsApp Cloud | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/whatsapp-cloud | 2026-12-05 | Meta business account, 24-hour window |
| 17 | Hermes docs, Signal | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/signal | 2026-12-05 | signal-cli daemon, linked device |
| 18 | Hermes docs, BlueBubbles | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/bluebubbles | 2026-12-05 | Mac that stays on, Apple ID |
| 19 | Hermes docs, Photon | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/photon | 2026-12-05 | Photon account, shared line, text first |
| 20 | Hermes docs, ntfy | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/ntfy | 2026-12-05 | Two-way or send-only ntfy, any server |
| 21 | Hermes docs, Telegram | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/telegram | 2026-12-05 | BotFather token, allowlist. First 100,000 characters only. |
| 22 | Hermes docs, Matrix | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/matrix | 2026-12-05 | Account on any homeserver, `mautrix` |
| 23 | Hermes docs, Email | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/email | 2026-12-05 | IMAP and SMTP, own mailbox |
| 24 | Hermes docs, SMS | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/sms | 2026-12-05 | Twilio only |
| 25 | Hermes docs, Discord | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/discord | 2026-12-05 | Bot token, intents, `discord.py` |
| 26 | Hermes docs, Slack | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/slack | 2026-12-05 | Slack app, Socket Mode |
| 27 | Hermes docs, Relay | https://hermes-agent.nousresearch.com/docs/user-guide/messaging/relay | 2026-12-05 | Connector service, Nous Portal login |
| 28 | GitHub API, openclaw/openclaw | https://github.com/openclaw/openclaw | 2026-12-05 | README, licence, `package.json` of the channel extensions |
| 29 | OpenClaw lore page, and the GitHub redirects | https://github.com/openclaw/openclaw/blob/main/docs/start/lore.md | 2026-12-05 | Clawdbot, then Moltbot, then OpenClaw (2026-01-30); `clawdbot/clawdbot` and `moltbot/moltbot` resolve to `openclaw/openclaw` |
| 30 | OpenClaw docs, Channels | https://docs.openclaw.ai/channels | 2026-12-05 | 34 channels, plugin kinds |
| 31 | OpenClaw docs, WhatsApp | https://docs.openclaw.ai/channels/whatsapp | 2026-12-05 | Baileys, QR only, separate number |
| 32 | OpenClaw docs, iMessage | https://docs.openclaw.ai/channels/imessage | 2026-12-05 | `imsg`, Mac, SIP for private API, BlueBubbles removed |
| 33 | OpenClaw docs, Signal | https://docs.openclaw.ai/channels/signal | 2026-12-05 | signal-cli or the bbernhard container, de-authentication warning |
| 34 | GitHub API, channel library licences | https://github.com/openclaw/imsg and the others in Section 3.7 | 2026-12-05 | SPDX and title line of 10 libraries and bridges |
| 35 | signal-cli README | https://github.com/AsamK/signal-cli | 2026-12-05 | Unofficial client, Java, phone number, 3-month expiry |
| 36 | GitHub API, ntfy repositories | https://github.com/binwiederhier/ntfy | 2026-12-05 | Licences of server, iOS and Android apps; dual licence in README |
| 37 | ntfy docs, configuration | https://docs.ntfy.sh/config/ | 2026-12-05 | iOS upstream, access control. First 100,000 characters only. |
| 38 | ntfy docs, subscribe API | https://docs.ntfy.sh/subscribe/api/ | 2026-12-05 | JSON stream, SSE, raw, WebSocket, poll |
| 39 | ntfy docs, phone | https://docs.ntfy.sh/subscribe/phone/ | 2026-12-05 | iOS app on the App Store; no native macOS app named |
| 40 | GitHub API, Apprise | https://github.com/caronc/apprise | 2026-12-05 | Licence, README service tables |
| 41 | Apprise docs, Signal | https://appriseit.com/services/signal/ | 2026-12-05 | Sends through a signal-cli-rest-api host |
| 42 | Apprise docs, WhatsApp | https://appriseit.com/services/whatsapp/ | 2026-12-05 | Meta business platform, templates |
| 43 | UnifiedPush home page | https://unifiedpush.org/ | 2026-12-05 | Android and Linux; distributors |
| 44 | GitHub API, Gotify and Bark | https://github.com/gotify/server, https://github.com/Finb/Bark | 2026-12-05 | Licences, READMEs |
| 45 | Telegram Bot FAQ | https://core.telegram.org/bots/faq | 2026-12-05 | BotFather, rate limit |
| 46 | Telegram bot features | https://core.telegram.org/bots/features | 2026-12-05 | Start button; no rule on who writes first |
| 47 | WhatsApp Help Center, "About unofficial WhatsApp apps" | https://faq.whatsapp.com/1217634902127718 | 2026-12-05 | Unofficial apps and bans |
| 48 | Apple Messages for Business FAQ | https://register.apple.com/resources/messages/messaging-documentation/faq | 2026-12-05 | Registered business, provider, customer starts |
| 49 | Discord docs, User resource | https://docs.discord.com/developers/resources/user | 2026-12-05 | Create DM, DMs from a user action |
| 50 | Slack docs, chat.postMessage | https://docs.slack.dev/reference/methods/chat.postMessage | 2026-12-05 | Bot token, `chat:write`, DM by user ID |
| 51 | Matrix Client-Server API | https://spec.matrix.org/latest/client-server-api/ | 2026-12-05 | Send event, access token. First 100,000 characters only. |
| 52 | Apple developer page for Messages | https://developer.apple.com/messages/ | 2026-12-05 | Not read: the page gave HTTP 404. Source 48 was read in its place. |

## 3. Facts

### 3.1 What Anima has now

- NOT-002 names five channel kinds: webhook, ntfy, email (SMTP), Apprise (through its HTTP API) and Mobile (an HTTPS push relay). The hub code has the same five kinds (`ChannelKind` in `crates/hub/src/fleet/notifications/model.rs`).
- REM-008 sends a reminder to an open application and to the ntfy channel of the notifications. A hosted hub runs no ntfy server (R-148).
- The built code of E0-7 (`queue_reminder` in `reminder.rs`) queues one row for each channel of the rule, or for each channel that is on by default. It does not filter by kind. Only an ntfy channel gets the check of a random topic of 16 characters or more.
- The sender gives a reminder the title and the body of the engine, for each kind, and reads no template (`dispatch/sender.rs`).
- Thus an Apprise channel that the operator sets already takes a reminder in the code. Not verified: a live test of a reminder through Apprise (the live check of E0-7 is T5, HT-043).
- An open application gets a firing through the GraphQL subscription `Subscription.reminderFirings`. No application subscribes yet (E0-7 row; XP-10 and OD-E19 own that).

### 3.2 photon.codes (Photon)

- Photon is a hosted messaging service for AI agents, with one API (`api.photon.codes`) for iMessage, WhatsApp, Telegram, SMS, email and voice (source 1).
- The service needs an account. It has a free plan with limits and paid plans (source 1).
- Spectrum (`spectrum-ts`) is the open-source framework. Its README sends a new user to Spectrum Cloud: sign up, then use a project ID and a project secret (source 8).
- A local iMessage path exists: `@spectrum-ts/imessage-local`, which uses `@photon-ai/imessage-kit` on the macOS host of the Messages database (source 8).
- `imessage-kit` sends with AppleScript and reads `~/Library/Messages/chat.db`. It needs macOS and Full Disk Access (source 9). The repository is archived.
- `advanced-imessage-kit` talks to a separate iMessage server (`serverUrl`). Its README says the repository is deprecated and names Photon Spectrum in its place (source 10).
- The public repositories hold SDKs, adapters, a CLI and an API specification. Not verified: that the server of the hosted iMessage lines is closed. No public repository of photon-hq holds it (source 7).

What each Photon channel needs (sources 1, 4, 5, 6):

| Channel | What it needs |
| --- | --- |
| iMessage, shared line | A Photon project, a plan with shared iMessage capacity, and an iPhone or Mac signed in to iMessage. Photon pairs the person's number or Apple Account email with a pool number. The person texts the line first; the agent replies only after that. One-to-one only. |
| iMessage, dedicated line | A paid plan. The line can send first and join groups (source 4). |
| WhatsApp Business | A WhatsApp Business account, through the onboarding flow of Photon. Personal WhatsApp is in internal testing and not released (source 5). |
| Telegram | A Photon project and a Telegram account. The Photon bot manager makes or connects the bot. The docs say no BotFather token is needed (source 6). The home page says that the bot is one that you own (source 1). |
| SMS | A Photon SMS number. Sending to US numbers needs an approved 10DLC campaign (source 1). |
| Email | Your own domain and its DNS records for sending and receiving (source 1). |

### 3.3 Hermes Agent (Nous Research)

- Repository: `NousResearch/hermes-agent`, licence MIT (Section 3.7). The messaging gateway is in the same repository: `gateway/` and `plugins/platforms/` (source 12).
- No separate gateway repository exists in the NousResearch organization (source 13). Hermes Relay is a connector service that holds the platform bot tokens; the gateway dials out to it. Enrollment needs a Nous Portal login (source 27). Not verified: the licence and the source of the connector.
- The README names Telegram, Discord, Slack, WhatsApp, Signal and Email, and a cron scheduler with delivery to any platform (source 12).
- The gateway has a "home channel" for restart notices and alerts, set with `/sethome` or in the configuration (source 14).

| Platform | How Hermes connects | Source |
| --- | --- | --- |
| Telegram | A bot from @BotFather and its token; an allowlist of user IDs; long polling, or a webhook | 21 |
| Discord | A bot application and token from the Developer Portal; Message Content Intent; `discord.py` | 25 |
| Slack | A Slack app in the workspace; a bot token and an app-level token for Socket Mode; `slack-bolt` | 26 |
| WhatsApp (bridge) | A Node.js bridge on Baileys (`@whiskeysockets/baileys` 7.0.0-rc13); link by QR code as a linked device; a separate number is recommended | 15, 12 |
| WhatsApp Cloud API | A Meta Business account and app, a phone number ID, a System User token, a public HTTPS webhook | 16 |
| Signal | A `signal-cli` daemon in HTTP mode, linked as a secondary device; Java 17 or newer | 17 |
| iMessage, BlueBubbles | A BlueBubbles Server on a Mac that stays on, with an Apple ID in Messages | 18 |
| iMessage, Photon | A Photon account and project; a shared line on the free plan; the other person texts first | 19 |
| SMS | Twilio: an account, an SMS number, a public webhook for inbound | 24 |
| Email | IMAP and SMTP; a dedicated mailbox; an app password where the provider uses 2FA | 23 |
| Matrix | A bot account on any homeserver; an access token or a password; `mautrix`; end-to-end encryption optional | 22 |
| ntfy | Two-way or send-only; `ntfy.sh` or a self-hosted server; an optional token | 20 |

The docs list more platforms (Mattermost, LINE, IRC, SimpleX Chat, Home Assistant and others) (source 14). This pass did not read their pages.

### 3.4 OpenClaw

- Repository: `openclaw/openclaw`, licence MIT (Section 3.7). The copyright line names the OpenClaw Foundation.
- Earlier names: Clawdbot, then Moltbot, then OpenClaw on 2026-01-30 (source 29). The GitHub names `clawdbot/clawdbot` and `moltbot/moltbot` resolve to `openclaw/openclaw`.
- One Gateway process holds the channel connections. By default, an unknown sender on a DM channel pairs first, and the operator approves it (`openclaw pairing approve`) (source 28).
- The Channels page lists 34 channels. Most are official plugins that install with one command; some are external plugins (source 30).
- The channel list has no email channel. The repository has an `imap` extension, an "inbound IMAP email trigger plugin" (source 28).
- `agent-tools-as-extensions.md` lists OpenClaw as a later catalogue entry after a security review (OD-AXT17).

| Channel | How OpenClaw connects | Library named in `package.json` or docs | Source |
| --- | --- | --- | --- |
| Telegram | Bot token (Bot API) | `grammy` | 28, 30 |
| Discord | Bot | `discord-api-types`, `ws` | 28, 30 |
| Slack | Socket Mode, HTTP request URLs or relay mode | `@slack/bolt`, `@slack/web-api` | 28, 30 |
| WhatsApp | WhatsApp Web through Baileys; QR login only; the gateway owns the linked session; no Twilio WhatsApp channel | `baileys` | 28, 31 |
| Signal | `signal-cli` over HTTP: a native daemon, or the bbernhard `signal-cli-rest-api` container; no libsignal inside | signal-cli (external program) | 33 |
| iMessage | `imsg rpc` over stdio on the signed-in Messages Mac, or through an SSH wrapper; Full Disk Access and Automation; the private API actions need SIP off | `imsg` (external program) | 32 |
| Matrix | Not described on the Channels page | `matrix-js-sdk`, `@matrix-org/matrix-sdk-crypto-*` | 28 |
| SMS | Twilio SMS and MMS | none named | 28, 30 |

- BlueBubbles support was removed. OpenClaw now uses `imsg` only for iMessage (source 32).
- Signal: registering a number with `signal-cli` "can de-authenticate the main Signal app session" (source 33). The page suggests a dedicated number or a QR link.
- WhatsApp: the page recommends a separate number. It gives no warning about a ban (source 31).

### 3.5 Push services near Anima

| Project | Licence (Section 3.7) | What it is | iPhone path | Subscribe protocols for a client |
| --- | --- | --- | --- | --- |
| ntfy | Apache-2.0 (the README says: dual, Apache 2.0 and GPLv2); iOS app MIT | A pub-sub notification server with topics; users, ACLs and tokens on a self-hosted server (source 37) | The iOS app is on the App Store (source 39). A self-hosted server sends a poll request to an upstream (`upstream-base-url`, for example `ntfy.sh`). The upstream passes it through Firebase to APNs. The phone then fetches the message from the self-hosted server. The request holds the message ID and a hash of the topic URL, not the text. Without an upstream, delivery to iOS can take hours (source 37). | `/<topic>/json` (JSON stream), `/<topic>/sse` (server-sent events), `/<topic>/raw`, `/<topic>/ws` (WebSocket), `/<topic>/json?poll=1` (source 38) |
| Apprise | BSD-2-Clause; Apprise API MIT | A library and an HTTP API that send to many services by URL. Main kinds: chat and push services (Telegram, Discord, Slack, Matrix, Signal API, WhatsApp, ntfy, Gotify, Bark, Pushover), SMS providers (Twilio, Vonage and others), email (`mailto://`), desktop notifications, custom webhooks (source 40) | Through a push service that it names, for example ntfy, Bark or Pushover | None: send only |
| UnifiedPush | Specification repository Apache-2.0 | An open push standard; the user picks the distributor (source 43) | None: the page names Android and Linux only (source 43) | Not read in this pass |
| Gotify | SPDX NOASSERTION; the file title is "MIT License" | A self-hosted server: send by REST API, receive by WebSocket; web UI, CLI and Android app (source 44) | None named: the README lists an Android app only | WebSocket |
| Bark | App and server MIT | An iOS app with a server; it uses APNs; the server can be self-hosted (source 44) | Native (APNs) | None: the app gets APNs pushes |

ntfy has no native macOS app on its phone page; it names the web app (PWA) for a desktop (source 39). REM-008 names "the ntfy app on iPhone and macOS". Not verified: how the ntfy iOS app runs on a Mac.

### 3.6 What each channel needs for a reminder to the operator only

"Apprise today" says whether the existing Apprise channel kind of NOT-002 already reaches the channel (source 40).

| Channel | Official path for a program | What Anima needs (operator only) | Running host or bridge | Unofficial path and its risk | Apprise today |
| --- | --- | --- | --- | --- | --- |
| iMessage | No public API for a personal Apple ID (Not verified). Apple Messages for Business needs a registered business and an approved messaging service provider; the customer starts the conversation (source 48). | Local: a Mac that stays on, signed in to Messages with an Apple ID; Full Disk Access and Automation. Hosted: a Photon account; the operator texts the shared line first. | Local: `imsg` (MIT), BlueBubbles Server (Apache-2.0) or `imessage-kit` (MIT, archived). Hosted: Photon. | AppleScript and `chat.db` are not an Apple API for programs (Not verified). The private API of `imsg` needs SIP off (source 32). Ban risk: Not verified. | No iMessage service found in the README |
| Telegram | Bot API, official (source 45) | A Telegram account, a bot from @BotFather and its token, and the chat ID of the operator | None: HTTPS to Telegram | None needed | Yes: `tgram://bottoken/ChatID` |
| Signal | No official bot API (Not verified). `signal-cli` calls itself unofficial (source 35). | A phone number that can get SMS or a voice call for a new registration, or a link to the operator's account; a running `signal-cli` | `signal-cli` (GPL-3.0; JVM build needs Java 25 or later) or `signal-cli-rest-api` (MIT) on a device of the operator | A new registration can unregister the main app on that number (sources 33, 35). Releases older than about three months can stop working (source 35). Ban risk: Not verified. | Yes, through a `signal-cli-rest-api` host: `signal://hostname/FromPhoneNo/ToPhoneNo` (source 41) |
| WhatsApp | WhatsApp Business Platform (Cloud API): a Meta Business account, an app, a phone number ID, a permanent token. Free-form text only within 24 hours of the user's last message; a template after that (sources 16, 42). | Official: a business account and an approved template for a reminder after 24 hours. Unofficial: a second number, linked by QR. | Official: none. Unofficial: a Node.js process with Baileys (MIT). | WhatsApp says unofficial apps break its terms and accounts can be banned, for a time or for good (source 47). Hermes says that its Baileys bridge has a small risk of account restrictions (source 15). | Yes, official only: `whatsapp://AccessToken@FromPhoneID/ToPhoneNo`, with an optional template |
| Discord | Bot API, official | A bot application and token, and the operator's user ID; or a channel webhook URL | None | None needed. Discord says DMs generally start from a user action; many DMs can block a bot (source 49). | Yes, by channel webhook: `discord://webhook_id/webhook_token` |
| Slack | Web API, official | A workspace, a Slack app with a bot token and the `chat:write` scope, the operator's user ID (source 50) | None | None needed | Yes: `slack://TokenA/TokenB/TokenC/Channel` |
| Matrix | Client-Server API, a published specification (source 51) | An account on a homeserver (self-hosted or public), an access token, a room with the operator | Optional: a homeserver of the operator | None needed | Yes: `matrixs://` |
| Email | SMTP | A mailbox and its SMTP login | None | None needed | Yes (`mailto://`); Anima also has its own email channel kind |
| SMS | An SMS provider API (for example Twilio) | A provider account and a number; US numbers need an approved 10DLC campaign (source 1; Not verified on a carrier page) | None | None needed | Yes: Twilio and other SMS providers |

### 3.7 Licences read

All read with `gh api repos/OWNER/REPO/license` on 2026-12-05. The title line is the first line of the file that is not empty.

| Repository | Role | SPDX | Title line |
| --- | --- | --- | --- |
| photon-hq/spectrum-ts | Photon framework | Apache-2.0 | Apache License |
| photon-hq/imessage-kit (archived) | Local iMessage SDK | MIT | MIT License |
| photon-hq/advanced-imessage-kit (deprecated in README) | iMessage SDK for a server | Apache-2.0 | Apache License |
| photon-hq/advanced-imessage-http-proxy | REST API for iMessage | Apache-2.0 | Apache License |
| photon-hq/cli | Photon CLI | Apache-2.0 | Apache License |
| photon-hq/api | API specification and clients | Apache-2.0 | Apache License |
| photon-hq/vercel-chat-adapter-imessage | Chat SDK adapter | Apache-2.0 | Apache License |
| photon-hq/webhook (archived) | iMessage server to HTTP | MIT | MIT License |
| photon-hq/dsh-imessage | Hosted iMessage transport | Apache-2.0 | Apache License |
| NousResearch/hermes-agent | Hermes Agent and gateway | MIT | MIT License |
| openclaw/openclaw | OpenClaw and channels | MIT | MIT License |
| openclaw/imsg | iMessage CLI of OpenClaw | MIT | MIT License |
| WhiskeySockets/Baileys | WhatsApp Web library | MIT | MIT License |
| AsamK/signal-cli | Signal client | GPL-3.0 | GNU GENERAL PUBLIC LICENSE |
| bbernhard/signal-cli-rest-api | REST wrapper of signal-cli | MIT | MIT License |
| BlueBubblesApp/bluebubbles-server | iMessage server on a Mac | Apache-2.0 | Apache License |
| grammyjs/grammY | Telegram library | MIT | MIT License |
| matrix-org/matrix-js-sdk | Matrix library | Apache-2.0 | Apache License |
| slackapi/bolt-js | Slack library | MIT | The MIT License (MIT) |
| discordjs/discord-api-types | Discord types | MIT | MIT License |
| postalsys/imapflow | IMAP library (OpenClaw `imap`) | NOASSERTION | No title line: the file `LICENSE.txt` starts with a copyright line |
| binwiederhier/ntfy | ntfy server | Apache-2.0 | Apache License (also `LICENSE.GPLv2`: GNU GENERAL PUBLIC LICENSE) |
| binwiederhier/ntfy-ios | ntfy iOS app | MIT | MIT License |
| binwiederhier/ntfy-android | ntfy Android app | Apache-2.0 | Apache License |
| caronc/apprise | Apprise | BSD-2-Clause | BSD 2-Clause License |
| caronc/apprise-api | Apprise HTTP API | MIT | MIT License |
| UnifiedPush/specifications | UnifiedPush specification | Apache-2.0 | Apache License |
| gotify/server | Gotify server | NOASSERTION | MIT License |
| Finb/Bark | Bark iOS app | MIT | MIT License |
| Finb/bark-server | Bark server | MIT | MIT License |

Forks in photon-hq: `photon-hq/hermes-agent` (parent `NousResearch/hermes-agent`), `photon-hq/openclaw` (parent `openclaw/openclaw`) and `photon-hq/nanoclaw`. The GitHub API marks each as a fork.

Languages: Hermes is Python. OpenClaw, Photon Spectrum and Baileys are TypeScript or JavaScript. `imsg` is a command-line program. The Anima hub is Rust. Not verified: the language of `imsg`.

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Photon (photon.codes) | Hosted service, needs an account, free with limits and paid; SDKs Apache-2.0 or MIT | Hosted lines for iMessage, SMS and voice; Meta onboarding for WhatsApp Business; a Photon bot for Telegram | A shared iMessage line needs no Mac, but the operator texts first, and the text passes through Photon. |
| Hermes Agent | MIT | One gateway process with one adapter for each platform; a home channel; cron delivery to a platform | The "home channel" is the same idea as a default reminder channel. Its ntfy adapter has a send-only mode. |
| OpenClaw | MIT | One Gateway; channel plugins; Baileys for WhatsApp, `signal-cli` for Signal, `imsg` on a Mac for iMessage | Pairing of unknown senders by default. It dropped BlueBubbles for one iMessage path. |
| ntfy | Apache-2.0 and GPLv2 (server); MIT (iOS) | Topics; JSON stream, SSE and WebSocket; iOS through an upstream to APNs | A desktop client can read a topic with SSE or WebSocket. A self-hosted server needs an upstream for prompt iPhone delivery. |
| Apprise | BSD-2-Clause; API MIT | One URL for each service | Anima already has this kind (NOT-002). It reaches Telegram, Discord, Slack, Matrix, Signal (REST host), WhatsApp (official) and SMS. |
| UnifiedPush | Apache-2.0 (specification) | A distributor on the device | No iOS path on its page. |
| Gotify | NOASSERTION (file: MIT License) | REST in, WebSocket out | No iOS app named. |
| Bark | MIT | APNs to its own iOS app; self-hostable server | A second iPhone path without the ntfy upstream. Not verified: what a self-hosted Bark server needs for APNs. |

## 5. Risks

- Lock-screen text (REM-009). A message channel shows text on a phone and stores it on a third-party server (Telegram, Discord, Slack, Photon, Meta). The engine already sends "You have a reminder." for Class A or B (E0-7 row).
- Ban or lock of an account. WhatsApp says unofficial apps can get an account banned (source 47). A `signal-cli` registration can unregister the main Signal app on that number (sources 33, 35).
- Upkeep of unofficial clients. `signal-cli` releases older than about three months can stop working (source 35). Baileys in Hermes is a release candidate (7.0.0-rc13) (source 12).
- A Mac that stays on. Each local iMessage path needs one, signed in to Messages, with Full Disk Access. The richer actions of `imsg` need SIP off (source 32).
- Archived or deprecated code. `photon-hq/imessage-kit` and `photon-hq/webhook` are archived. `advanced-imessage-kit` is deprecated in its README.
- First message rules. A Photon shared line, Apple Messages for Business and the WhatsApp Cloud API limit who writes first or what is sent after 24 hours (sources 4, 16, 48).
- The ntfy upstream. Prompt delivery to iPhone from a self-hosted ntfy server depends on `ntfy.sh` (source 37). On a hosted hub Anima runs no ntfy server (R-148), so the operator picks a server.
- Licences differ by repository: MIT, Apache-2.0, BSD-2-Clause, GPL-3.0 and NOASSERTION. R-148 says code is copied only after its licence is read and recorded. This record does not interpret them.
- EXT-000. This record does not know which message accounts, numbers or Macs the operator uses.

## 6. Open decisions

### OD-E19: More ways to deliver a reminder or a notification

- Answers:
  - The channels of the three named projects are in Sections 3.2 to 3.4. Their licences are in Section 3.7: Hermes Agent MIT, OpenClaw MIT, Photon Spectrum Apache-2.0, `imsg` MIT, Baileys MIT, `signal-cli` GPL-3.0, BlueBubbles Server Apache-2.0.
  - Photon is a hosted service that needs an account. Its local iMessage SDK is archived.
  - The code of E0-7 already queues a reminder to each channel kind of NOT-002, Apprise included (Section 3.1). Apprise reaches Telegram, Discord, Slack, Matrix, Signal (through a REST host), WhatsApp (official) and SMS (Section 3.6).
  - Telegram, Discord, Slack, Matrix and email have an official API and need no bridge. Signal, iMessage and personal WhatsApp need a bridge program, a Mac or an unofficial library.
  - A desktop client can subscribe to an ntfy topic by JSON stream, SSE or WebSocket. The ntfy iOS app reaches a self-hosted server promptly only through an upstream (Section 3.5).
- Opens (in an order that a person can decide one at a time):
  1. Does "Reminders deliver only to the devices of the operator" (Section 4.11) permit a message channel whose server is a third party (Telegram, Slack, Photon, Meta)?
  2. REM-008 names only the ntfy channel, but the code queues a reminder to each channel kind. Does a reminder go to an Apprise, webhook or email channel too?
  3. Does the desktop client get a reminder from the GraphQL subscription that exists, or also from the ntfy topic (SSE or WebSocket)?
  4. On iPhone, until Anima iOS push (Phase 5): the ntfy app with which ntfy server and which upstream, or Bark?
  5. Which message accounts does the operator use today (EXT-000)? The next questions apply only to those.
  6. Telegram: is the Apprise channel enough, or does Anima write a native Telegram channel kind?
  7. Matrix, Discord and Slack: the same question as for Telegram.
  8. Signal: does a device of the operator run `signal-cli` or `signal-cli-rest-api`, with which number (a new one, or a link to the operator's account)?
  9. iMessage: a local Mac (`imsg`, BlueBubbles Server) or the hosted Photon line? Does the operator have a Mac that stays on?
  10. iMessage, local: does a message from the operator's own Apple ID to the same Apple ID make a notification on the iPhone? (Not verified.)
  11. WhatsApp: the official Cloud API with a business account and a template, or Baileys with a second number and the risk of source 47?
  12. SMS: which provider, and which number?
  13. For each channel picked: is the code written new in Rust from the idea, run as a separate program of the project, or copied with its licence notice (R-148)?
  14. Do message channels take replies for snooze and acknowledge (REM-007), or do they only send?
- Enough to ask: Yes, for questions 1 to 4 and 6 to 7. The facts are in Sections 3.1, 3.5 and 3.6. Questions 8 to 12 need the answer to question 5 (EXT-000) first.

## 7. Not verified

- That a reminder reaches a phone through an Apprise channel in a live run (the live check of E0-7 is T5, HT-043).
- That the server of the hosted Photon iMessage lines is closed. No public repository holds it; no Photon page says so.
- The licence and the source of the Hermes Relay connector.
- That a Telegram bot cannot send the first message to a user who has not started it. The Telegram pages read do not say it.
- That a Discord bot needs a shared server with the user to open a DM.
- That no public Apple API lets a program send an iMessage from a personal Apple ID. The Apple developer page for Messages gave HTTP 404.
- That AppleScript automation of Messages and reading `chat.db` are outside the terms of Apple.
- Ban risk for an Apple ID with `imsg` or BlueBubbles, and for a Signal number with `signal-cli`.
- That Baileys counts as an "unofficial app" in the sense of the WhatsApp help page. The page names other apps.
- That Signal has no official bot API.
- The 10DLC rule for US SMS numbers on a carrier or provider page (only the Photon home page says it).
- How the ntfy iOS app runs on a Mac, and a native macOS ntfy app.
- What a self-hosted Bark server needs for APNs.
- The subscribe protocols of UnifiedPush.
- The language of `imsg`.
- The setup pages of the Hermes and OpenClaw channels that this pass did not read (Mattermost, LINE, IRC, SimpleX Chat, Matrix on OpenClaw, and others).
